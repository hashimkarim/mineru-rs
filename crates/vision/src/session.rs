//! ONNX Runtime sessions with the options the reference uses.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use ort::environment::Environment;
use ort::ep::CPU;
use ort::session::Session as OrtSession;
use ort::session::builder::GraphOptimizationLevel;
use ort::value::TensorRef;

use crate::Result;

fn tensor<T: Copy + Default>(shape: &[i64], data: &[T]) -> Tensor<T> {
    Tensor { shape: shape.iter().map(|&d| d as usize).collect(), data: data.to_vec() }
}

/// A dense tensor on its way in or out of a model.
#[derive(Clone, Debug)]
pub struct Tensor<T> {
    pub shape: Vec<usize>,
    pub data: Vec<T>,
}

impl<T: Copy + Default> Tensor<T> {
    pub fn new(shape: &[usize], data: Vec<T>) -> Self {
        assert_eq!(shape.iter().product::<usize>(), data.len());
        Tensor { shape: shape.to_vec(), data }
    }

    pub fn zeros(shape: &[usize]) -> Self {
        Tensor { shape: shape.to_vec(), data: vec![T::default(); shape.iter().product()] }
    }

    /// The values of one entry of the first axis.
    pub fn at(&self, i: usize) -> &[T] {
        let n = self.data.len() / self.shape[0];
        &self.data[i * n..(i + 1) * n]
    }

    /// `x[rows]` on the first axis.
    pub fn take(&self, rows: &[usize]) -> Self {
        let mut data = Vec::with_capacity(self.data.len() / self.shape[0].max(1) * rows.len());
        for &r in rows {
            data.extend_from_slice(self.at(r));
        }
        let mut shape = self.shape.clone();
        shape[0] = rows.len();
        Tensor { shape, data }
    }
}

pub enum Input<'a> {
    F32(&'a Tensor<f32>),
    I64(&'a Tensor<i64>),
}

pub struct Outputs(Vec<Output>);

enum Output {
    F32(Tensor<f32>),
    I64(Tensor<i64>),
}

impl Outputs {
    fn take(&mut self, i: usize) -> Output {
        std::mem::replace(&mut self.0[i], Output::I64(Tensor::zeros(&[0])))
    }

    pub fn f32(&mut self, i: usize) -> Tensor<f32> {
        match self.take(i) {
            Output::F32(t) => t,
            _ => panic!("output {i} is not float"),
        }
    }

    pub fn i64(&mut self, i: usize) -> Tensor<i64> {
        match self.take(i) {
            Output::I64(t) => t,
            _ => panic!("output {i} is not int64"),
        }
    }

    /// How many outputs there are.
    pub fn count(&self) -> usize {
        self.0.len()
    }
}

/// A model. ONNX Runtime does not promise that one session can run on several
/// threads at once, so a second thread that needs the model loads its own copy.
pub struct Session {
    path: PathBuf,
    /// The loaded copies that no thread is using.
    idle: Mutex<Vec<Instance>>,
}

struct Instance {
    session: OrtSession,
    threads: usize,
}

/// The threads of a model where nothing else is asked for.
const THREADS: usize = 4;

thread_local!(static MOST_THREADS: Cell<usize> = const { Cell::new(THREADS) });

/// Runs `f` with at most `threads` threads for each model.
pub fn with_threads<T>(threads: usize, f: impl FnOnce() -> T) -> T {
    let before = MOST_THREADS.replace(threads);
    let out = f();
    MOST_THREADS.set(before);
    out
}

/// Has to run before anything loads ONNX Runtime, while there is one thread:
/// the library reports to Microsoft while it loads if this is not set.
pub fn disable_telemetry() {
    // SAFETY: the caller has not started a thread yet.
    unsafe { std::env::set_var("ORT_DISABLE_TELEMETRY", "1") };
}

impl Instance {
    fn load(path: &Path, threads: usize) -> Result<Instance> {
        // a process has one environment
        static ENVIRONMENT: OnceLock<std::result::Result<Environment, String>> = OnceLock::new();
        let environment = ENVIRONMENT
            .get_or_init(|| ort::init().with_telemetry(false).build().map_err(|e| e.to_string()))
            .as_ref()
            .map_err(String::as_str)?;
        // builder errors hold the builder itself, which cannot change threads
        let session = (|| {
            OrtSession::builder(environment)?
                .with_execution_providers([CPU::default().with_arena_allocator(false).build()])
                .map_err(ort::Error::<()>::from)?
                .with_intra_threads(threads)
                .map_err(ort::Error::<()>::from)?
                // threads that wait would cost several times the work itself
                .with_intra_op_spinning(false)
                .map_err(ort::Error::<()>::from)?
                .with_inter_threads(1)
                .map_err(ort::Error::<()>::from)?
                .with_optimization_level(GraphOptimizationLevel::All)
                .map_err(ort::Error::<()>::from)?
                .commit_from_file(path)
        })()
        .map_err(|e: ort::Error| format!("{}: {e}", path.display()))?;
        Ok(Instance { session, threads })
    }
}

impl Session {
    /// Loads the first copy at once, so that a missing model is known early.
    pub fn open(path: &Path) -> Result<Session> {
        let instance = Instance::load(path, MOST_THREADS.get())?;
        Ok(Session { path: path.into(), idle: Mutex::new(vec![instance]) })
    }

    /// A copy that uses as many threads as this thread may, or a loaded one
    /// that uses more.
    fn instance(&self) -> Result<Instance> {
        let threads = MOST_THREADS.get();
        let mut idle = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        let best = idle.iter().enumerate().filter(|(_, c)| c.threads >= threads).min_by_key(|(_, c)| c.threads);
        if let Some((at, _)) = best {
            return Ok(idle.swap_remove(at));
        }
        drop(idle);
        Instance::load(&self.path, threads)
    }

    pub fn run(&self, inputs: &[(&str, Input)]) -> Result<Outputs> {
        let mut feed: Vec<(&str, ort::session::SessionInputValue)> = Vec::with_capacity(inputs.len());
        for (name, value) in inputs {
            let value = match value {
                Input::F32(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::I64(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
            };
            feed.push((name, value));
        }
        let mut instance = self.instance()?;
        let outputs = instance.session.run(feed)?;
        let mut out = Vec::with_capacity(outputs.len());
        for (_, value) in outputs.iter() {
            out.push(if let Ok((shape, data)) = value.try_extract_tensor::<f32>() {
                Output::F32(tensor(shape, data))
            } else if let Ok((shape, data)) = value.try_extract_tensor::<i32>() {
                Output::I64(tensor(shape, &data.iter().copied().map(i64::from).collect::<Vec<_>>()))
            } else {
                let (shape, data) = value.try_extract_tensor::<i64>()?;
                Output::I64(tensor(shape, data))
            });
        }
        drop(outputs);
        self.idle.lock().unwrap_or_else(PoisonError::into_inner).push(instance);
        Ok(Outputs(out))
    }
}
