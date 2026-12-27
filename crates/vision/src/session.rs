//! ONNX Runtime sessions with the options the reference uses.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use ort::environment::Environment;
use ort::ep::CPU;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::{OutputSelector, RunOptions, Session as OrtSession};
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
    I32(&'a Tensor<i32>),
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

enum Source {
    File(PathBuf),
    /// Part of the program.
    Built(&'static [u8]),
}

/// A model. ONNX Runtime does not promise that one session can run on several
/// threads at once, so a second thread that needs the model loads its own copy.
pub struct Session {
    model: Source,
    reduced: Option<Reduced>,
    /// The loaded copies that no thread is using.
    idle: Mutex<Vec<Instance>>,
}

/// Instead of its output, a model gives where this is greatest along an
/// axis, and how great.
#[derive(Clone, Copy)]
pub struct Reduced {
    pub output: &'static str,
    pub axis: u8,
}

const GREATEST: [&str; 2] = ["greatest_at", "greatest"];

/// A field of a protobuf message that holds bytes.
fn field(number: u8, bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![number << 3 | 2];
    let mut len = bytes.len();
    while len >= 128 {
        out.push(len as u8 | 128);
        len >>= 7;
    }
    out.push(len as u8);
    out.extend(bytes);
    out
}

impl Reduced {
    /// What to append to an ONNX file (up to opset 17). Protobuf adds the
    /// nodes and outputs of a second graph to those of the first.
    fn nodes(self) -> Vec<u8> {
        const INT: u8 = 2;
        const INTS: u8 = 7;
        let number = |name: &str, field_number: u8, value: u8, kind: u8| {
            let mut out = field(1, name.as_bytes());
            out.extend([field_number << 3, value, 0xa0, 1, kind]);
            field(5, &out)
        };
        let node = |kind: &str, name: &str, axis: Vec<u8>| {
            let names = [field(1, self.output.as_bytes()), field(2, name.as_bytes()), field(4, kind.as_bytes())];
            field(1, &[names.concat(), axis, number("keepdims", 3, 0, INT)].concat())
        };
        let output = |name: &str, element: u8| {
            let kind = field(2, &field(1, &[1 << 3, element]));
            field(12, &[field(1, name.as_bytes()), kind].concat())
        };
        let graph = [
            node("ArgMax", GREATEST[0], number("axis", 3, self.axis, INT)),
            node("ReduceMax", GREATEST[1], number("axes", 8, self.axis, INTS)),
            output(GREATEST[0], 7),
            output(GREATEST[1], 1),
        ];
        field(7, &graph.concat())
    }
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

/// The most copies of a model that [`spread`] uses at a time.
const COPIES: usize = 4;

/// `[f(0), f(1), ..., f(n - 1)]`, for work that is mostly in models. It runs
/// on several threads, but on so few that not too many copies of a model are
/// loaded.
pub fn spread<T: Send>(n: usize, f: impl Fn(usize) -> Result<T> + Sync) -> Result<Vec<T>> {
    let most = MOST_THREADS.get();
    let next = AtomicUsize::new(0);
    let work = |threads: &usize, _| {
        with_threads(*threads, || {
            let mut done = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    return Ok(done);
                }
                done.push((i, f(i).inspect_err(|_| next.store(n, Ordering::Relaxed))?));
            }
        })
    };
    let parts: Result<Vec<Vec<(usize, T)>>> = cores::each(n.min(COPIES), 1, |threads| Ok(threads.min(most)), work);
    let mut done: Vec<(usize, T)> = parts?.into_iter().flatten().collect();
    done.sort_by_key(|(i, _)| *i);
    Ok(done.into_iter().map(|(_, out)| out).collect())
}

/// Has to run before anything loads ONNX Runtime, while there is one thread:
/// the library reports to Microsoft while it loads if this is not set. Uses
/// the library next to the program if no other is named.
pub fn prepare() {
    let name = match std::env::consts::OS {
        "macos" => "libonnxruntime.dylib",
        "windows" => "onnxruntime.dll",
        _ => "libonnxruntime.so",
    };
    let program = std::env::current_exe().and_then(|p| p.canonicalize()).ok();
    let near = program.as_deref().and_then(Path::parent).into_iter();
    let library = near.flat_map(|dir| [dir.join(name), dir.join("lib").join(name)]).find(|p| p.is_file());
    // SAFETY: the caller has not started a thread yet.
    unsafe {
        std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
        if let Some(library) = library.filter(|_| std::env::var_os("ORT_DYLIB_PATH").is_none()) {
            std::env::set_var("ORT_DYLIB_PATH", library);
        }
    }
}

impl Instance {
    fn load(model: &Source, reduced: Option<Reduced>, threads: usize) -> Result<Instance> {
        // a process has one environment
        static ENVIRONMENT: OnceLock<std::result::Result<Environment, String>> = OnceLock::new();
        let environment = ENVIRONMENT
            .get_or_init(|| ort::init().with_telemetry(false).build().map_err(|e| e.to_string()))
            .as_ref()
            .map_err(String::as_str)?;
        // builder errors hold the builder itself, which cannot change threads
        let session = (|| {
            let mut builder = OrtSession::builder(environment)?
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
                .map_err(ort::Error::<()>::from)?;
            Ok(match (model, reduced) {
                (Source::Built(model), _) => builder.commit_from_memory(model)?,
                (Source::File(path), None) => builder.commit_from_file(path)?,
                (Source::File(path), Some(reduced)) => {
                    let mut model = std::fs::read(path)?;
                    model.extend(reduced.nodes());
                    builder.commit_from_memory(&model)?
                }
            })
        })()
        .map_err(|e: crate::Error| match model {
            Source::File(path) => format!("{}: {e}", path.display()),
            Source::Built(_) => format!("a model in the program: {e}"),
        })?;
        Ok(Instance { session, threads })
    }
}

impl Session {
    /// Loads the first copy at once, so that a missing model is known early.
    pub fn open(path: &Path) -> Result<Session> {
        Self::load(Source::File(path.into()), None)
    }

    /// A model that is part of the program.
    pub fn built(model: &'static [u8]) -> Result<Session> {
        Self::load(Source::Built(model), None)
    }

    /// A model that gives two outputs in place of a large one.
    pub fn reduced(path: &Path, reduced: Reduced) -> Result<Session> {
        Self::load(Source::File(path.into()), Some(reduced))
    }

    fn load(model: Source, reduced: Option<Reduced>) -> Result<Session> {
        let instance = Instance::load(&model, reduced, MOST_THREADS.get())?;
        Ok(Session { model, reduced, idle: Mutex::new(vec![instance]) })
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
        Instance::load(&self.model, self.reduced, threads)
    }

    pub fn run(&self, inputs: &[(&str, Input)]) -> Result<Outputs> {
        let mut feed: Vec<(&str, ort::session::SessionInputValue)> = Vec::with_capacity(inputs.len());
        for (name, value) in inputs {
            let value = match value {
                Input::F32(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::I32(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::I64(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
            };
            feed.push((name, value));
        }
        let mut instance = self.instance()?;
        let [first, second] = GREATEST;
        let reduced = RunOptions::new()?.with_outputs(OutputSelector::no_default().with(first).with(second));
        let outputs = match self.reduced {
            None => instance.session.run(feed)?,
            Some(_) => instance.session.run_with_options(feed, &reduced)?,
        };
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
