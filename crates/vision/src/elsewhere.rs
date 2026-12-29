//! Models that run in another process: the one that converts a file has none
//! itself, and asks the one that started it. So a file that ends its process
//! takes no model with it, and each model is in memory once.

use std::collections::HashMap;
use std::hash::Hash;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use imgops::Rgb;
use wire::{Broken, Bytes, Wire, bytes_of, value_of};

use crate::formula;
use crate::session::{Input, Key, Outputs, Session, Tensor, most_threads, with_threads};
use crate::{Error, Result};

/// A session gets tensors and gives others.
const RUN: u8 = 0;
/// Pictures of formulas become LaTeX.
const FORMULAS: u8 = 1;
/// The first number that is free for other questions.
pub const FREE: u8 = 16;

/// Asks a question and waits for the answer. The number says what it is about.
pub type Ask = Box<dyn Fn(u8, Vec<u8>) -> Result<Vec<u8>> + Send + Sync>;

static ELSEWHERE: OnceLock<Ask> = OnceLock::new();

/// Has all models of this process run where `ask` leads.
pub fn set(ask: Ask) {
    let _ = ELSEWHERE.set(ask);
}

/// Asks the other process, if that has the models.
pub fn ask<T: Wire>(kind: u8, question: &impl Wire) -> Option<Result<T>> {
    let ask = ELSEWHERE.get()?;
    Some(ask(kind, bytes_of(question)).and_then(|answer| Ok(value_of(&answer)?)))
}

pub(crate) fn run(key: &Key, inputs: &[(&str, Input)]) -> Option<Result<Outputs>> {
    let ask = ELSEWHERE.get()?;
    let mut question = Vec::new();
    key.put(&mut question);
    most_threads().put(&mut question);
    inputs.len().put(&mut question);
    for (name, input) in inputs {
        String::from(*name).put(&mut question);
        input.put(&mut question);
    }
    Some(ask(RUN, question).and_then(|answer| Ok(value_of(&answer)?)))
}

pub(crate) fn formulas(folder: &Path, crops: &[Rgb]) -> Option<Result<Vec<String>>> {
    let ask = ELSEWHERE.get()?;
    let mut question = Vec::new();
    folder.to_string_lossy().into_owned().put(&mut question);
    most_threads().put(&mut question);
    crops.len().put(&mut question);
    Rgb::put_all(crops, &mut question);
    Some(ask(FORMULAS, question).and_then(|answer| Ok(value_of(&answer)?)))
}

/// One of each model for all who ask.
type Shared<K, V> = LazyLock<Mutex<HashMap<K, Arc<V>>>>;

fn shared<K: Hash + Eq + Clone, V>(all: &Shared<K, V>, key: K, open: impl FnOnce(K) -> Result<V>) -> Result<Arc<V>> {
    let mut all = all.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(model) = all.get(&key) {
        return Ok(model.clone());
    }
    // Opening only looks whether the files are there.
    let model = Arc::new(open(key.clone())?);
    Ok(all.entry(key).or_insert(model).clone())
}

enum Given {
    F16(Tensor<half::f16>),
    F32(Tensor<f32>),
    I64(Tensor<i64>),
    I32(Tensor<i32>),
    U8(Tensor<u8>),
}

impl Given {
    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::F16(from.get()?),
            1 => Self::F32(from.get()?),
            2 => Self::I64(from.get()?),
            3 => Self::I32(from.get()?),
            4 => Self::U8(from.get()?),
            _ => return Err(Broken),
        })
    }

    fn input(&self) -> Input<'_> {
        match self {
            Self::F16(t) => Input::F16(t),
            Self::F32(t) => Input::F32(t),
            Self::I64(t) => Input::I64(t),
            Self::I32(t) => Input::I32(t),
            Self::U8(t) => Input::U8(t),
        }
    }
}

impl Input<'_> {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::F16(t) => {
                out.push(0);
                t.put(out);
            }
            Self::F32(t) => {
                out.push(1);
                t.put(out);
            }
            Self::I64(t) => {
                out.push(2);
                t.put(out);
            }
            Self::I32(t) => {
                out.push(3);
                t.put(out);
            }
            Self::U8(t) => {
                out.push(4);
                t.put(out);
            }
        }
    }
}

struct Run {
    key: Key,
    threads: usize,
    inputs: Vec<(String, Given)>,
}

impl Run {
    fn get(from: &mut Bytes) -> wire::Result<Self> {
        let (key, threads, count): (Key, usize, usize) = from.get()?;
        let inputs = (0..count).map(|_| Ok((from.get()?, Given::get(from)?))).collect::<wire::Result<_>>()?;
        Ok(Self { key, threads, inputs })
    }
}

/// Answers a question about models from another process.
pub fn answer(kind: u8, question: Vec<u8>) -> Result<Vec<u8>> {
    static SESSIONS: Shared<Key, Session> = LazyLock::new(Mutex::default);
    static MODELS: Shared<String, formula::Model> = LazyLock::new(Mutex::default);
    match kind {
        RUN => {
            let Run { key, threads, inputs } = wire::read(&question, Run::get)?;
            drop(question);
            let session = shared(&SESSIONS, key, Session::of)?;
            let inputs: Vec<(&str, Input)> =
                inputs.iter().map(|(name, given)| (name.as_str(), given.input())).collect();
            Ok(bytes_of(&with_threads(threads, || session.run(&inputs))?))
        }
        FORMULAS => {
            let (folder, threads, crops): (String, usize, Vec<Rgb>) = value_of(&question)?;
            drop(question);
            let model = shared(&MODELS, folder, |folder| formula::Model::open(folder.as_ref()))?;
            Ok(bytes_of(&with_threads(threads, || model.read(&crops))?))
        }
        _ => Err(Error::from(Broken)),
    }
}
