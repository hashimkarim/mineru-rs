//! Reads formulas on a graphics card with half the precision: the port of
//! `onnx_mfr.py` and `onnx_gpu_decoder.py`. Cards of NVIDIA also write the
//! text; with others the processor does.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use half::f16;
use ort::memory::Allocator;
use ort::session::IoBinding;
use ort::value::{DynValue, Tensor as OrtTensor, TensorRef};

use super::decoder::{self, LIMIT, Row, TENSORS, key};
use super::{BATCH, SIDE};
use crate::card::{self, Card};
use crate::session::{Input, Session, owned};
use crate::{Result, Tensor};

/// How many tokens the model writes at a time, the last ones on trial.
const WIDTH: usize = 3;
/// How many places of a picture the text looks at.
const PLACES: usize = 144;
/// The 16 parts of the model's attention, each with 32 numbers.
const PARTS: usize = 16;
const SIZE: usize = 32;

pub struct Model {
    encoder: Session,
    writer: Writer,
}

enum Writer {
    Card(Box<Mutex<Decoder>>),
    /// On the processor, with the number of tokens that are proposed.
    Processor(Session, usize),
}

/// Finite numbers with half the precision.
fn checked(tensor: Tensor<f16>) -> Result<Tensor<f16>> {
    if tensor.data.iter().all(|v| v.is_finite()) {
        Ok(tensor)
    } else {
        Err("the graphics card gives numbers that are too large".into())
    }
}

impl Model {
    pub fn open(archive: &Path, card: &'static Card) -> Result<Self> {
        let encoder = Session::packed(archive, "encoder.fp16.onnx")?.on_card();
        encoder.load()?;
        let writer = match card.vendor {
            gpus::vendor::NVIDIA => Writer::Card(Box::new(Mutex::new(Decoder::open(archive, card)?))),
            gpus::vendor::AMD => Writer::Processor(Session::packed(archive, "decoder.draft.k4.onnx")?, 4),
            _ => Writer::Processor(Session::packed(archive, "decoder.draft.onnx")?, 2),
        };
        Ok(Self { encoder, writer })
    }

    /// The tokens of a batch of pictures.
    pub fn read(&self, pictures: &[Vec<f32>]) -> Result<Vec<Vec<i64>>> {
        let pixels = pictures.iter().flatten().map(|v| f16::from_f32(*v)).collect();
        let pictures = Tensor::new(&[pictures.len(), 1, SIDE, SIDE], pixels);
        let count = pictures.shape[0];
        let mut seen = self.encoder.run(&[("encoder/image", Input::F16(&pictures))])?;
        let seen: Vec<Tensor<f16>> = (0..TENSORS).map(|i| checked(seen.f16(i))).collect::<Result<_>>()?;
        match &self.writer {
            Writer::Card(decoder) => decoder.lock().unwrap_or_else(PoisonError::into_inner).write(&seen, count),
            Writer::Processor(session, ahead) => {
                let wide =
                    |t: Tensor<f16>| Tensor { shape: t.shape, data: t.data.iter().map(|v| v.to_f32()).collect() };
                decoder::decode(session, seen.into_iter().map(wide).collect(), count, *ahead)
            }
        }
    }
}

/// The model that writes, with its memory on the card.
struct Decoder {
    /// What it remembers of the text; it is changed in place. The session is
    /// the last field, as it has to outlive the memory it gave.
    past: Vec<DynValue>,
    allocator: Allocator,
    session: Session,
}

impl Decoder {
    fn open(archive: &Path, card: &'static Card) -> Result<Self> {
        let session = Session::packed(archive, "decoder.draft.fp16.onnx")?.on_card();
        let allocator = session.with(|session| card::allocator(session, card))?;
        let empty = Tensor::zeros(&[BATCH, PARTS, LIMIT, SIZE]);
        let past = (0..TENSORS).map(|_| put(&allocator, &empty)).collect::<Result<_>>()?;
        Ok(Self { session, allocator, past })
    }

    fn write(&mut self, seen: &[Tensor<f16>], count: usize) -> Result<Vec<Vec<i64>>> {
        let Self { session, allocator, past } = self;
        let seen: Vec<DynValue> =
            seen.iter().map(|tensor| put(allocator, &by_place(tensor)?)).collect::<Result<_>>()?;
        session.with(|session| {
            let mut binding = session.create_binding()?;
            for (i, (seen, past)) in seen.iter().zip(past).enumerate() {
                let key = key(i);
                binding.bind_input(format!("encoder/cross_{key}_mem"), seen)?;
                binding.bind_input(format!("past_{key}"), past)?;
                for step in 0..WIDTH - 1 {
                    binding.bind_output(format!("decoder/present_{key}.p{step}"), &mut *past)?;
                }
                binding.bind_output(format!("decoder/present_{key}"), &mut *past)?;
            }
            let proposals = session.outputs().last().ok_or("a model without outputs")?.name().to_string();
            let here = Allocator::default();
            let mut ids = OrtTensor::<i64>::new(&here, [BATCH, WIDTH])?;
            let mut ahead = OrtTensor::<i32>::new(&here, [BATCH, WIDTH, WIDTH - 1])?;
            binding.bind_output("ids", &mut ids)?;
            binding.bind_output(proposals, &mut ahead)?;

            let mut rows: Vec<Row> = (0..count).map(|_| Row::new(WIDTH - 1)).collect();
            // each starts with 0; the places without a formula stay at 1
            let mut tokens = vec![1; BATCH * WIDTH];
            (0..count).for_each(|row| tokens[row * WIDTH] = 0);
            while rows.iter().any(|row| !row.is_done) {
                bind_step(&mut binding, &rows, &tokens)?;
                binding.synchronize_inputs()?;
                session.run_binding(&binding)?;
                binding.synchronize_outputs()?;
                let (_, right) = ids.extract_tensor();
                let (_, ahead) = ahead.extract_tensor();
                for (at, row) in rows.iter_mut().enumerate().filter(|(_, row)| !row.is_done) {
                    let taken = row.accept(&right[at * WIDTH..(at + 1) * WIDTH]);
                    if !row.is_done {
                        let start = (at * WIDTH + taken - 1) * (WIDTH - 1);
                        let ahead = ahead[start..start + WIDTH - 1].iter().map(|id| i64::from(*id));
                        row.ahead = ahead.collect();
                        tokens[at * WIDTH] = row.ids[row.ids.len() - 1];
                        tokens[at * WIDTH + 1..(at + 1) * WIDTH].copy_from_slice(&row.ahead);
                    }
                }
            }
            Ok(rows.into_iter().map(|row| row.ids).collect())
        })
    }
}

/// The inputs for the next tokens.
fn bind_step(binding: &mut IoBinding, rows: &[Row], tokens: &[i64]) -> Result<()> {
    let at = |row: usize, step: usize| {
        let start = rows.get(row).map_or(0, |row| row.ids.len() - 1);
        (start + step).min(LIMIT - 1)
    };
    let places = (0..BATCH).flat_map(|row| (0..WIDTH).map(move |step| at(row, step) as i64 + 2)).collect();
    binding.bind_input("token", &owned(Tensor::new(&[BATCH, WIDTH], tokens.to_vec()))?)?;
    binding.bind_input("pos", &owned(Tensor::new(&[BATCH, WIDTH], places))?)?;
    for step in 0..WIDTH {
        let lengths: Vec<i32> = (0..BATCH).map(|row| at(row, step) as i32).collect();
        let total = lengths.iter().max().map_or(1, |most| most + 1);
        binding.bind_input(format!("lens{step}"), &owned(Tensor::new(&[BATCH], lengths))?)?;
        binding.bind_input(format!("total{step}"), &owned(Tensor::new(&[1], vec![total]))?)?;
    }
    Ok(())
}

/// Puts the parts of each place next to each other, and fills the batch.
fn by_place(seen: &Tensor<f16>) -> Result<Tensor<f16>> {
    let [count, PARTS, PLACES, SIZE] = seen.shape[..] else {
        return Err("the formula model gives tensors of another shape".into());
    };
    let mut out = Tensor::zeros(&[BATCH, PLACES, PARTS * SIZE]);
    for row in 0..count {
        for (part, places) in seen.at(row).as_chunks::<{ PLACES * SIZE }>().0.iter().enumerate() {
            for (place, numbers) in places.as_chunks::<SIZE>().0.iter().enumerate() {
                let start = ((row * PLACES + place) * PARTS + part) * SIZE;
                out.data[start..start + SIZE].copy_from_slice(numbers);
            }
        }
    }
    Ok(out)
}

/// Copies a tensor to the card.
fn put(allocator: &Allocator, tensor: &Tensor<f16>) -> Result<DynValue> {
    let from = TensorRef::from_array_view((tensor.shape.clone(), &tensor.data[..]))?;
    let mut to = OrtTensor::<f16>::new(allocator, tensor.shape.clone())?;
    card::copy(&*from, &mut to)?;
    Ok(to.into_dyn())
}
