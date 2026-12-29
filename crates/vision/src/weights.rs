//! Unpacks the weights of the formula model. The file has them with half the
//! precision and a small correction, and the graph starts with the arithmetic
//! that joins the two. ONNX Runtime can do that when it loads the model, but
//! needs seconds and several times the memory of the weights for it. Here the
//! nodes that only depend on packed weights are worked out one weight after
//! the other and taken out of the graph.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::proto::{Field, field, fields, number};
use crate::{Result, Tensor};

/// Element types of ONNX.
mod kind {
    pub const F32: u64 = 1;
    pub const U8: u64 = 2;
    pub const I32: u64 = 6;
    pub const I64: u64 = 7;
    pub const F16: u64 = 10;
}

/// A model without the arithmetic, and the weights that came out of it.
pub struct Unpacked {
    pub model: Vec<u8>,
    pub weights: Vec<(String, Tensor<f32>)>,
}

/// Where the values of a tensor are.
enum Place<'a> {
    Here(&'a [u8]),
    /// In the file next to the archive.
    File {
        start: u64,
        len: usize,
    },
}

struct Stored<'a> {
    name: &'a str,
    kind: u64,
    shape: Vec<usize>,
    place: Place<'a>,
}

impl<'a> Stored<'a> {
    fn read(tensor: &'a [u8]) -> Result<Self> {
        let mut out = Stored { name: "", kind: 0, shape: Vec::new(), place: Place::Here(&[]) };
        let (mut start, mut len, mut is_apart) = (0, 0, false);
        for f in fields(tensor)? {
            match f.number {
                1 => out.shape.extend(f.numbers()?.into_iter().map(|d| d as usize)),
                2 => out.kind = f.number()?,
                8 => out.name = f.text()?,
                9 => out.place = Place::Here(f.bytes()?),
                13 => match &fields(f.bytes()?)?[..] {
                    [key, value] if key.text()? == "offset" => start = value.text()?.parse()?,
                    [key, value] if key.text()? == "length" => len = value.text()?.parse()?,
                    _ => {}
                },
                14 => is_apart = f.number()? == 1,
                _ => {}
            }
        }
        if is_apart {
            out.place = Place::File { start, len };
        }
        Ok(out)
    }

    fn is_packed(&self) -> bool {
        matches!(self.kind, kind::F16 | kind::U8)
    }

    fn bytes(&self, file: &mut File) -> Result<Cow<'a, [u8]>> {
        Ok(match self.place {
            Place::Here(bytes) => bytes.into(),
            Place::File { start, len } => {
                let mut read = vec![0; len];
                file.seek(SeekFrom::Start(start))?;
                file.read_exact(&mut read)?;
                read.into()
            }
        })
    }

    fn load(&self, file: &mut File) -> Result<Array> {
        let bytes = self.bytes(file)?;
        let values = match self.kind {
            kind::F32 => Values::Float(bytes.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect()),
            kind::F16 => Values::Float(bytes.as_chunks().0.iter().map(|b| widen(u16::from_le_bytes(*b))).collect()),
            kind::U8 => Values::Whole(bytes.iter().map(|b| i64::from(*b)).collect()),
            kind::I32 => Values::Whole(bytes.as_chunks().0.iter().map(|b| i64::from(i32::from_le_bytes(*b))).collect()),
            kind::I64 => Values::Whole(bytes.as_chunks().0.iter().map(|b| i64::from_le_bytes(*b)).collect()),
            kind => return Err(format!("{} has the element type {kind}", self.name).into()),
        };
        let out = Array { shape: self.shape.clone(), values };
        if out.values.len() != self.shape.iter().product::<usize>() {
            return Err(format!("{} does not have as many values as its shape says", self.name).into());
        }
        Ok(out)
    }
}

/// A number with half the precision.
fn widen(half: u16) -> f32 {
    let (exponent, fraction) = (half >> 10 & 31, half & 1023);
    let size = match exponent {
        0 => f32::from(fraction) * 2f32.powi(-24),
        31 => f32::from_bits(0x7f80_0000 | u32::from(fraction) << 13),
        _ => f32::from_bits((u32::from(exponent) + 112) << 23 | u32::from(fraction) << 13),
    };
    if half >> 15 == 1 { -size } else { size }
}

#[derive(Clone)]
enum Values {
    Float(Vec<f32>),
    Whole(Vec<i64>),
}

impl Values {
    fn len(&self) -> usize {
        match self {
            Values::Float(v) => v.len(),
            Values::Whole(v) => v.len(),
        }
    }
}

#[derive(Clone)]
struct Array {
    shape: Vec<usize>,
    values: Values,
}

impl Array {
    fn float(self) -> Result<(Vec<usize>, Vec<f32>)> {
        match self.values {
            Values::Float(values) => Ok((self.shape, values)),
            Values::Whole(_) => Err("a weight is not a fraction".into()),
        }
    }

    fn whole(self) -> Result<Vec<i64>> {
        match self.values {
            Values::Whole(values) => Ok(values),
            Values::Float(_) => Err("a place in a list is a fraction".into()),
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    /// Packed numbers are read in the type that they are turned into.
    Cast,
    Gather {
        axis: usize,
    },
    Reshape,
    Mul,
    Add,
    Sub,
    Max,
    Abs,
}

struct Node<'a> {
    /// `None` for all that weights do not need.
    op: Option<Op>,
    inputs: Vec<&'a str>,
    outputs: Vec<&'a str>,
}

impl<'a> Node<'a> {
    fn read(node: &'a [u8]) -> Result<Self> {
        let (mut inputs, mut outputs, mut op, mut axis) = (Vec::new(), Vec::new(), "", 0);
        for f in fields(node)? {
            match f.number {
                1 => inputs.push(f.text()?),
                2 => outputs.push(f.text()?),
                4 => op = f.text()?,
                5 => {
                    let attribute = fields(f.bytes()?)?;
                    let get = |number| attribute.iter().find(|f| f.number == number);
                    if let (Some(name), Some(value)) = (get(1), get(3))
                        && name.text()? == "axis"
                    {
                        axis = value.number()? as usize;
                    }
                }
                _ => {}
            }
        }
        let op = match op {
            "Cast" => Some(Op::Cast),
            "Gather" => Some(Op::Gather { axis }),
            "Reshape" => Some(Op::Reshape),
            "Mul" => Some(Op::Mul),
            "Add" => Some(Op::Add),
            "Sub" => Some(Op::Sub),
            "Max" => Some(Op::Max),
            "Abs" => Some(Op::Abs),
            _ => None,
        };
        Ok(Node { op, inputs, outputs })
    }
}

/// Entries of an axis.
fn gather(from: Array, axis: usize, at: Array) -> Result<Array> {
    let (shape, values) = from.float()?;
    let count = *shape.get(axis).ok_or("an axis is missing")?;
    let inner: usize = shape[axis + 1..].iter().product();
    let mut new_shape = shape[..axis].to_vec();
    new_shape.extend(&at.shape);
    new_shape.extend(&shape[axis + 1..]);
    let at: Vec<usize> = at.whole()?.into_iter().map(|i| i as usize).collect();
    if at.iter().any(|i| *i >= count) {
        return Err("a weight is outside its table".into());
    }
    let mut out = Vec::with_capacity(new_shape.iter().product());
    for block in values.chunks_exact((count * inner).max(1)) {
        at.iter().for_each(|i| out.extend_from_slice(&block[i * inner..(i + 1) * inner]));
    }
    Ok(Array { shape: new_shape, values: Values::Float(out) })
}

/// A size of -1 stands for what is left.
fn reshape(from: Array, sizes: &[i64]) -> Result<Array> {
    let count = from.values.len();
    let known: i64 = sizes.iter().filter(|d| **d != -1).product();
    let rest = count.checked_div(known as usize).unwrap_or(0);
    let shape: Vec<usize> = sizes.iter().map(|d| if *d == -1 { rest } else { *d as usize }).collect();
    if shape.iter().try_fold(1usize, |n, d| n.checked_mul(*d)) != Some(count) {
        return Err(format!("a weight with {count} numbers does not fit the shape {sizes:?}").into());
    }
    Ok(Array { shape, values: from.values })
}

/// Two arrays with the same shape, or one and a number.
fn join(a: Array, b: Array, f: impl Fn(f32, f32) -> f32) -> Result<Array> {
    let ((shape, mut a), (other, b)) = (a.float()?, b.float()?);
    if shape == other {
        a.iter_mut().zip(b).for_each(|(a, b)| *a = f(*a, b));
    } else if let ([], [b]) = (&other[..], &b[..]) {
        a.iter_mut().for_each(|a| *a = f(*a, *b));
    } else {
        return Err("the parts of a weight have different shapes".into());
    }
    Ok(Array { shape, values: Values::Float(a) })
}

struct Graph<'a> {
    stored: HashMap<&'a str, Stored<'a>>,
    /// The nodes that are worked out here, by what they give.
    makers: HashMap<&'a str, Node<'a>>,
}

impl<'a> Graph<'a> {
    fn work_out(&self, name: &'a str, file: &mut File, known: &mut HashMap<&'a str, Array>) -> Result<Array> {
        if let Some(array) = known.get(name) {
            return Ok(array.clone());
        }
        let Some(node) = self.makers.get(name) else {
            return self.stored.get(name).ok_or("a weight is missing")?.load(file);
        };
        let mut inputs =
            node.inputs.iter().map(|input| self.work_out(input, file, known)).collect::<Result<Vec<_>>>()?;
        let second = if inputs.len() == 2 { inputs.pop() } else { None };
        let first = inputs.pop().ok_or("a node has no inputs")?;
        let out = match (node.op, second) {
            (Some(Op::Cast), None) => first,
            (Some(Op::Abs), None) => {
                let (shape, values) = first.float()?;
                Array { shape, values: Values::Float(values.into_iter().map(f32::abs).collect()) }
            }
            (Some(Op::Gather { axis }), Some(at)) => gather(first, axis, at)?,
            (Some(Op::Reshape), Some(shape)) => reshape(first, &shape.whole()?)?,
            (Some(Op::Mul), Some(second)) => join(first, second, |a, b| a * b)?,
            (Some(Op::Add), Some(second)) => join(first, second, |a, b| a + b)?,
            (Some(Op::Sub), Some(second)) => join(first, second, |a, b| a - b)?,
            (Some(Op::Max), Some(second)) => join(first, second, f32::max)?,
            _ => return Err("a node has the wrong number of inputs".into()),
        };
        known.insert(name, out.clone());
        Ok(out)
    }
}

/// The entry for a weight that is handed over apart from the model.
fn placeholder(name: &str, weight: &Tensor<f32>) -> Vec<u8> {
    let entry = |key: &str, value: &str| field(13, &[field(1, key.as_bytes()), field(2, value.as_bytes())].concat());
    let mut out: Vec<u8> = weight.shape.iter().flat_map(|d| number(1, *d as u64)).collect();
    out.extend(number(2, kind::F32));
    out.extend(field(8, name.as_bytes()));
    out.extend(entry("location", "memory"));
    out.extend(entry("offset", "0"));
    out.extend(entry("length", &(4 * weight.data.len()).to_string()));
    out.extend(number(14, 1));
    field(5, &out)
}

/// The entry for one of the few tensors that are not packed, with its values.
/// ONNX Runtime for ARM would look for some in the wrong folder.
fn inline(tensor: &Stored, file: &mut File) -> Result<Vec<u8>> {
    let mut out: Vec<u8> = tensor.shape.iter().flat_map(|d| number(1, *d as u64)).collect();
    out.extend(number(2, tensor.kind));
    out.extend(field(8, tensor.name.as_bytes()));
    out.extend(field(9, &tensor.bytes(file)?));
    Ok(field(5, &out))
}

/// `path` is the file with the weights.
pub fn unpack(model: &[u8], path: &Path) -> Result<Unpacked> {
    let model = fields(model)?;
    let graph = model.iter().find(|f| f.number == 7).ok_or("a model has no graph")?;
    let parts = fields(graph.bytes()?)?;
    let mut stored = HashMap::new();
    for part in parts.iter().filter(|f| f.number == 5) {
        let tensor = Stored::read(part.bytes()?)?;
        stored.insert(tensor.name, tensor);
    }
    let mut packed: HashSet<&str> = stored.values().filter(|t| t.is_packed()).map(|t| t.name).collect();
    let mut makers: HashMap<&str, Node> = HashMap::new();
    let mut needed: HashSet<&str> = HashSet::new();
    let mut nodes: Vec<&Field> = Vec::new();
    for part in parts.iter().filter(|f| f.number == 1) {
        let node = Node::read(part.bytes()?)?;
        let is_known = |name: &&str| stored.contains_key(name) || makers.contains_key(name);
        let is_weight = node.op.is_some()
            && node.outputs.len() == 1
            && node.inputs.iter().all(is_known)
            && node.inputs.iter().any(|name| packed.contains(name));
        if is_weight {
            packed.insert(node.outputs[0]);
            makers.insert(node.outputs[0], node);
        } else {
            needed.extend(node.inputs);
            nodes.push(part);
        }
    }
    let mut names: Vec<&str> = needed.iter().copied().filter(|name| makers.contains_key(name)).collect();
    names.sort_unstable();
    let graph = Graph { stored, makers };
    let arrays = cores::each(
        names.len(),
        1,
        |_| Ok(()),
        |(), at| -> Result<Tensor<f32>> {
            let (shape, data) = graph.work_out(names[at], &mut File::open(path)?, &mut HashMap::new())?.float()?;
            Ok(Tensor { shape, data })
        },
    )?;
    let weights: Vec<(String, Tensor<f32>)> = names.into_iter().map(String::from).zip(arrays).collect();

    let mut new_graph: Vec<u8> = nodes.iter().flat_map(|f| f.whole).copied().collect();
    let mut file = File::open(path)?;
    for part in parts.iter().filter(|f| f.number != 1) {
        if part.number == 5 {
            let tensor = Stored::read(part.bytes()?)?;
            if !needed.contains(tensor.name) {
                continue;
            }
            if matches!(tensor.place, Place::File { .. }) {
                new_graph.extend(inline(&tensor, &mut file)?);
                continue;
            }
        }
        new_graph.extend(part.whole);
    }
    weights.iter().for_each(|(name, weight)| new_graph.extend(placeholder(name, weight)));
    let mut out: Vec<u8> = model.iter().filter(|f| f.number != 7).flat_map(|f| f.whole).copied().collect();
    out.extend(field(7, &new_graph));
    Ok(Unpacked { model: out, weights })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widens_numbers() {
        let cases =
            [(0x3c00, 1.0), (0xc000, -2.0), (0x7bff, 65504.0), (0x0001, 2f32.powi(-24)), (0x03ff, 6.097_555e-5)];
        for (half, full) in cases {
            assert_eq!(widen(half), full);
        }
        assert!(widen(0x7e00).is_nan());
        assert_eq!(widen(0xfc00), f32::NEG_INFINITY);
        assert_eq!(widen(0x8000).to_bits(), (-0f32).to_bits());
    }

    #[test]
    fn gathers_on_an_inner_axis() {
        let from = Array { shape: vec![2, 3], values: Values::Float(vec![1., 2., 3., 4., 5., 6.]) };
        let at = Array { shape: vec![2], values: Values::Whole(vec![2, 0]) };
        let (shape, values) = gather(from, 1, at).unwrap().float().unwrap();
        assert_eq!((shape, values), (vec![2, 2], vec![3., 1., 6., 4.]));
    }
}
