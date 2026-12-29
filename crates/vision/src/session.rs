//! ONNX Runtime sessions with the options the reference uses.

use std::cell::Cell;
use std::io::Read;
use std::mem::ManuallyDrop;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use half::f16;
use ort::ep::CPU;
use ort::memory::{AllocationDevice, Allocator, AllocatorType, MemoryInfo, MemoryType};
use ort::session::builder::{AutoDevicePolicy, GraphOptimizationLevel};
use ort::session::{IoBinding, OutputSelector, RunOptions, Session as OrtSession};
use ort::value::{DynValue, Tensor as OrtTensor, TensorRef};

use wire::{Broken, Bytes, Wire, choice, record};

use crate::card::{self, Card};
use crate::proto::field;
use crate::{LOG, Result, elsewhere, weights};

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

impl<T: Wire> Wire for Tensor<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.shape.put(out);
        self.data.put(out);
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        let (shape, data): (Vec<usize>, Vec<T>) = from.get()?;
        let size = shape.iter().try_fold(1usize, |size, side| size.checked_mul(*side));
        if size == Some(data.len()) { Ok(Self { shape, data }) } else { Err(Broken) }
    }
}

pub enum Input<'a> {
    F16(&'a Tensor<f16>),
    F32(&'a Tensor<f32>),
    I64(&'a Tensor<i64>),
    I32(&'a Tensor<i32>),
    U8(&'a Tensor<u8>),
}

pub struct Outputs(Vec<Output>);

enum Output {
    F16(Tensor<f16>),
    F32(Tensor<f32>),
    I64(Tensor<i64>),
}

impl Wire for Output {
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
        }
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(match from.get::<u8>()? {
            0 => Self::F16(from.get()?),
            1 => Self::F32(from.get()?),
            2 => Self::I64(from.get()?),
            _ => return Err(Broken),
        })
    }
}

impl Wire for Outputs {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        Ok(Self(from.get()?))
    }
}

impl Output {
    fn copy(value: &ort::value::DynValue) -> Result<Self> {
        Ok(if let Ok((shape, data)) = value.try_extract_tensor::<f32>() {
            Output::F32(tensor(shape, data))
        } else if let Ok((shape, data)) = value.try_extract_tensor::<i32>() {
            Output::I64(tensor(shape, &data.iter().copied().map(i64::from).collect::<Vec<_>>()))
        } else if let Ok((shape, data)) = value.try_extract_tensor::<f16>() {
            Output::F16(tensor(shape, data))
        } else {
            let (shape, data) = value.try_extract_tensor::<i64>()?;
            Output::I64(tensor(shape, data))
        })
    }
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

    pub fn f16(&mut self, i: usize) -> Tensor<f16> {
        match self.take(i) {
            Output::F16(t) => t,
            _ => panic!("output {i} does not have half the precision"),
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

#[derive(Clone, PartialEq, Eq, Hash)]
enum Source {
    File(PathBuf),
    /// A file in an archive whose weights are next to the archive.
    Packed(PathBuf, &'static str),
    /// Part of the program, by its number in [`BUILT`].
    Built(usize),
}

/// The models that are part of the program.
const BUILT: [&[u8]; 1] = [include_bytes!("../data/magika_v3_3.onnx")];

/// What a session is made of, by which another process asks for it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    model: Source,
    reduced: Option<Reduced>,
    place: Place,
}

record! {
    Key { model, reduced, place }
    Reduced { output, axis }
}
choice! { Place { Processor, AnyCard, Card } }

impl Wire for Source {
    fn put(&self, out: &mut Vec<u8>) {
        let (kind, path, name) = match self {
            Self::File(path) => (0u8, path.to_string_lossy().into_owned(), ""),
            Self::Packed(path, name) => (1, path.to_string_lossy().into_owned(), *name),
            Self::Built(at) => (2, at.to_string(), ""),
        };
        (kind, path, name).put(out);
    }

    fn get(from: &mut Bytes) -> wire::Result<Self> {
        let (kind, path, name): (u8, String, &'static str) = from.get()?;
        Ok(match kind {
            0 => Self::File(path.into()),
            1 => Self::Packed(path.into(), name),
            2 => Self::Built(path.parse().ok().filter(|at| *at < BUILT.len()).ok_or(Broken)?),
            _ => return Err(Broken),
        })
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Source::File(path) => write!(f, "{}", path.display()),
            Source::Packed(path, name) => write!(f, "{}/{name}", path.display()),
            Source::Built(_) => write!(f, "a model in the program"),
        }
    }
}

/// A model, which is loaded when it runs for the first time. All threads use
/// the same one.
pub struct Session {
    key: Key,
    loaded: Mutex<Loaded>,
}

/// Where a model may run.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    Processor,
    /// On the graphics card, if there is one that is [used](card::used).
    AnyCard,
    /// Only on the card.
    Card,
}

#[derive(Default)]
struct Loaded {
    unpacked: Option<Unpacked>,
    /// For threads that work next to others.
    narrow: Option<Arc<Instance>>,
    /// For one that has all cores for itself.
    wide: Option<Arc<Instance>>,
}

/// A model without its large weights, and those.
struct Unpacked {
    model: Vec<u8>,
    weights: Vec<(String, Arc<DynValue>)>,
}

/// Instead of its output, a model gives where this is greatest along an
/// axis, and how great.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reduced {
    pub output: &'static str,
    pub axis: u8,
}

const GREATEST: [&str; 2] = ["greatest_at", "greatest"];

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
    /// What it runs on, if not on the processor.
    card: Option<&'static Card>,
}

impl Instance {
    /// The session for one more thread. `ort` only runs a session that nobody
    /// else holds, as some of ONNX Runtime's back ends need that. With the one
    /// for processors, "multiple threads are allowed" to run a session
    /// (`InferenceSession::Run`), and the arena is off. On a card only the thread
    /// that has the turn runs it.
    fn handle(&self) -> ManuallyDrop<OrtSession> {
        // SAFETY: the copy is never dropped and does not outlive `self`, which
        // its users hold on to. Running a session changes nothing in it.
        ManuallyDrop::new(unsafe { std::ptr::read(&self.session) })
    }
}

/// The threads of a model where nothing else is asked for. The threads that
/// use it at the same time share those. More would change the last digits of
/// results: from six on, ONNX Runtime divides products of matrices otherwise.
const THREADS: usize = 4;

thread_local!(static MOST_THREADS: Cell<usize> = const { Cell::new(THREADS) });

/// Runs `f` with at most `threads` threads for each model.
pub fn with_threads<T>(threads: usize, f: impl FnOnce() -> T) -> T {
    let before = MOST_THREADS.replace(threads);
    let out = f();
    MOST_THREADS.set(before);
    out
}

/// What [`with_threads`] says to this thread.
pub(crate) fn most_threads() -> usize {
    MOST_THREADS.get()
}

/// The most threads of [`spread`].
const WORKERS: usize = 4;

/// `[f(0), f(1), ..., f(n - 1)]`, for work that is mostly in models. It runs
/// on few threads, as each needs memory for a page.
pub fn spread<T: Send>(n: usize, f: impl Fn(usize) -> Result<T> + Sync) -> Result<Vec<T>> {
    spread_over(WORKERS, n, f)
}

/// The same for pairs of `0..n`, with half as many at once, so that it takes
/// no more memory. The last pair may be a single one.
pub fn spread_pairs<T: Send>(n: usize, f: impl Fn(Range<usize>) -> Result<Vec<T>> + Sync) -> Result<Vec<T>> {
    let pairs = spread_over(WORKERS / 2, n.div_ceil(2), |at| f(2 * at..n.min(2 * at + 2)))?;
    Ok(pairs.into_iter().flatten().collect())
}

fn spread_over<T: Send>(workers: usize, n: usize, f: impl Fn(usize) -> Result<T> + Sync) -> Result<Vec<T>> {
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
    let parts: Result<Vec<Vec<(usize, T)>>> = cores::each(n.min(workers), 1, |threads| Ok(threads.min(most)), work);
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
    let program = pyext::path::program().ok();
    let near = program.as_deref().and_then(Path::parent).into_iter();
    let library = near.flat_map(|dir| [dir.join(name), dir.join("lib").join(name)]).find(|p| p.is_file());
    // SAFETY: the caller has not started a thread yet.
    unsafe {
        std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
        // On Windows the library does not know that variable, and reports in
        // another way, unless it is told that it is being tested.
        #[cfg(windows)]
        std::env::set_var("ORT_RUNNING_UNIT_TESTS", "1");
        if let Some(library) = library.filter(|_| std::env::var_os("ORT_DYLIB_PATH").is_none()) {
            std::env::set_var("ORT_DYLIB_PATH", library);
        }
    }
}

/// A file of a ZIP archive.
pub fn unpack(archive: &Path, name: &str) -> Result<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(archive)?)?;
    let mut file = archive.by_name(name)?;
    let mut out = Vec::with_capacity(file.size() as usize);
    file.read_to_end(&mut out)?;
    Ok(out)
}

/// The setting for where the weights of a model are.
const WEIGHTS_FOLDER: &str = "session.model_external_initializers_file_folder_path";

fn folder_of(archive: &Path) -> std::borrow::Cow<'_, str> {
    archive.parent().unwrap_or(Path::new(".")).to_string_lossy()
}

impl Instance {
    fn load(
        source: &Source,
        reduced: Option<Reduced>,
        threads: usize,
        more: &mut Option<Unpacked>,
        card: Option<&'static Card>,
    ) -> Result<Self> {
        let _turn = card.map(|_| card::turn());
        let environment = card::environment()?;
        // builder errors hold the builder itself, which cannot change threads
        let session = (|| {
            let mut builder = OrtSession::builder(environment)?
                // Without this, ONNX Runtime prefers an NPU, on macOS through
                // CoreML, which gives other results. A card is named below.
                .with_auto_device(AutoDevicePolicy::PreferCPU)
                .map_err(ort::Error::<()>::from)?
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
            if let Some(card) = card {
                builder = card::attach(builder, card)?;
            }
            Ok(match (source, reduced) {
                (Source::Packed(archive, name), _) if card.is_some() => builder
                    .with_config_entry(WEIGHTS_FOLDER, folder_of(archive))
                    .map_err(ort::Error::<()>::from)?
                    .commit_from_memory(&unpack(archive, name)?)?,
                (Source::Packed(archive, name), _) => {
                    let unpacked = match more {
                        Some(unpacked) => unpacked,
                        None => more.insert(Unpacked::read(archive, name)?),
                    };
                    builder = builder
                        .with_config_entry(WEIGHTS_FOLDER, folder_of(archive))
                        .map_err(ort::Error::<()>::from)?;
                    for (name, weight) in &unpacked.weights {
                        // the first for the graph, the second so that no copy is made
                        builder =
                            builder.with_external_initializer(name, weight.clone()).map_err(ort::Error::<()>::from)?;
                        builder = builder.with_initializer(name, weight.clone()).map_err(ort::Error::<()>::from)?;
                    }
                    builder.commit_from_memory(&unpacked.model)?
                }
                (Source::Built(at), _) => builder.commit_from_memory(BUILT[*at])?,
                (Source::File(path), None) => builder.commit_from_file(path)?,
                (Source::File(path), Some(reduced)) => {
                    let mut model = std::fs::read(path)?;
                    model.extend(reduced.nodes());
                    builder.commit_from_memory(&model)?
                }
            })
        })()
        .map_err(|e: crate::Error| format!("{source}: {e}"))?;
        Ok(Instance { session, card })
    }
}

impl Unpacked {
    fn read(archive: &Path, name: &str) -> Result<Self> {
        let weights::Unpacked { model, weights } =
            weights::unpack(&unpack(archive, name)?, &archive.with_file_name("weights.data"))?;
        let shared = |(name, weight)| Ok((name, Arc::new(owned(weight)?.into_dyn())));
        Ok(Self { model, weights: weights.into_iter().map(shared).collect::<Result<_>>()? })
    }
}

impl Session {
    pub fn open(path: &Path) -> Result<Session> {
        Self::new(Source::File(path.into()), None)
    }

    /// A model in a ZIP archive that has its weights next to it.
    pub fn packed(archive: &Path, name: &'static str) -> Result<Session> {
        Self::new(Source::Packed(archive.into(), name), None)
    }

    /// The model for the language of code, which is part of the program.
    pub fn built() -> Result<Session> {
        Self::new(Source::Built(0), None)
    }

    /// A model that gives two outputs in place of a large one.
    pub fn reduced(path: &Path, reduced: Reduced) -> Result<Session> {
        Self::new(Source::File(path.into()), Some(reduced))
    }

    /// Only looks whether the file is there, so that a missing model is known
    /// early.
    fn new(model: Source, reduced: Option<Reduced>) -> Result<Session> {
        Self::of(Key { model, reduced, place: Place::Processor })
    }

    pub(crate) fn of(key: Key) -> Result<Session> {
        if let Source::File(path) | Source::Packed(path, _) = &key.model {
            std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(Session { key, loaded: Mutex::default() })
    }

    /// The same model, on the graphics card if one is used and can run it.
    pub fn on_any_card(self) -> Self {
        Self { key: Key { place: Place::AnyCard, ..self.key }, ..self }
    }

    /// The same model, which fails if it cannot run on the graphics card.
    pub fn on_card(self) -> Self {
        Self { key: Key { place: Place::Card, ..self.key }, ..self }
    }

    /// Loads the model now, so that a failure is known early.
    pub fn load(&self) -> Result<()> {
        self.instance().map(|_| ())
    }

    /// Uses the session itself. On a card, others wait meanwhile.
    pub(crate) fn with<T>(&self, f: impl FnOnce(&mut OrtSession) -> Result<T>) -> Result<T> {
        let instance = self.instance()?;
        let _turn = instance.card.map(|_| card::turn());
        f(&mut instance.handle())
    }

    /// The model on the card if it may and can be there.
    fn on_a_card(&self) -> Result<Option<Instance>> {
        let Some(card) = card::used().filter(|_| self.key.place != Place::Processor) else {
            return if self.key.place == Place::Card { Err("no graphics card is used".into()) } else { Ok(None) };
        };
        let instance = cores::timed(&format!("loading {} on the graphics card", self.key.model), || {
            Instance::load(&self.key.model, self.key.reduced, THREADS.min(cores::allowed()), &mut None, Some(card))
        });
        match instance {
            Ok(instance) => {
                card::works();
                Ok(Some(instance))
            }
            Err(why) if self.key.place == Place::Card => Err(why),
            Err(why) => {
                LOG.warning(&format!("the graphics card cannot be used: {why}"));
                Ok(None)
            }
        }
    }

    /// Loads the model if this thread cannot use what is there.
    fn instance(&self) -> Result<Arc<Instance>> {
        let is_wide = MOST_THREADS.get() > 1;
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        let Loaded { unpacked, narrow, wide } = &mut *loaded;
        // threads next to each other lose little with the wide one
        let there = if is_wide { &*wide } else { narrow.as_ref().map_or(&*wide, |_| &*narrow) };
        if let Some(instance) = there {
            return Ok(instance.clone());
        }
        if wide.is_none()
            && let Some(instance) = self.on_a_card()?
        {
            return Ok(wide.insert(Arc::new(instance)).clone());
        }
        let threads = if is_wide { cores::allowed().min(THREADS) } else { 1 };
        let instance = cores::timed(&format!("loading {}", self.key.model), || {
            Instance::load(&self.key.model, self.key.reduced, threads, unpacked, None)
        })?;
        let place = if is_wide { wide } else { narrow };
        Ok(place.insert(Arc::new(instance)).clone())
    }

    pub fn run(&self, inputs: &[(&str, Input)]) -> Result<Outputs> {
        if let Some(outputs) = elsewhere::run(&self.key, inputs) {
            return outputs;
        }
        let mut feed: Vec<(&str, ort::session::SessionInputValue)> = Vec::with_capacity(inputs.len());
        for (name, value) in inputs {
            let value = match value {
                Input::F16(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::F32(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::I32(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::U8(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
                Input::I64(t) => TensorRef::from_array_view((t.shape.clone(), &t.data[..]))?.into_dyn().into(),
            };
            feed.push((name, value));
        }
        let instance = self.instance()?;
        let mut session = instance.handle();
        let _turn = instance.card.map(|_| card::turn());
        let [first, second] = GREATEST;
        let reduced = RunOptions::new()?.with_outputs(OutputSelector::no_default().with(first).with(second));
        let outputs = match self.key.reduced {
            None => session.run(feed)?,
            Some(_) => session.run_with_options(feed, &reduced)?,
        };
        let out = outputs.iter().map(|(_, value)| Output::copy(&value)).collect::<Result<_>>()?;
        Ok(Outputs(out))
    }
}

/// A model that runs many times and changes some tensors in place.
pub struct Bound {
    binding: IoBinding,
    fixed: Vec<(String, OrtTensor<f32>)>,
    /// Inputs that are also outputs, with both names.
    kept: Vec<([String; 2], OrtTensor<f32>)>,
    results: Vec<&'static str>,
    session: ManuallyDrop<OrtSession>,
    /// What `session` belongs to.
    _instance: Arc<Instance>,
}

pub(crate) fn owned<T: ort::value::PrimitiveTensorElementType + std::fmt::Debug + Copy + 'static>(
    tensor: Tensor<T>,
) -> Result<OrtTensor<T>> {
    Ok(OrtTensor::from_array((tensor.shape, tensor.data))?)
}

impl Bound {
    /// `fixed` are inputs that stay as they are, `kept` those that the model
    /// changes, `results` the names of the outputs to return.
    pub fn new(
        owner: &Session,
        fixed: Vec<(String, Tensor<f32>)>,
        kept: Vec<([String; 2], Tensor<f32>)>,
        results: &[&'static str],
    ) -> Result<Self> {
        let instance = owner.instance()?;
        let mut out = Self {
            binding: instance.session.create_binding()?,
            session: instance.handle(),
            _instance: instance,
            fixed: fixed.into_iter().map(|(name, t)| Ok((name, owned(t)?))).collect::<Result<_>>()?,
            kept: Vec::new(),
            results: results.to_vec(),
        };
        out.keep(kept)?;
        Ok(out)
    }

    fn keep(&mut self, kept: Vec<([String; 2], Tensor<f32>)>) -> Result<()> {
        // outputs must be memory that ONNX Runtime allocated
        let place = MemoryInfo::new(AllocationDevice::CPU, 0, AllocatorType::Device, MemoryType::Default)?;
        let allocator = Allocator::new(&self.session, place)?;
        self.kept.clear();
        for (names, tensor) in kept {
            let mut value = OrtTensor::<f32>::new(&allocator, tensor.shape)?;
            value.extract_tensor_mut().1.copy_from_slice(&tensor.data);
            self.kept.push((names, value));
        }
        self.bind()
    }

    fn bind(&mut self) -> Result<()> {
        self.binding.clear();
        for (name, value) in &self.fixed {
            self.binding.bind_input(name.as_str(), value)?;
        }
        for ([input, output], value) in &mut self.kept {
            self.binding.bind_input(input.as_str(), value)?;
            self.binding.bind_output(output.as_str(), value)?;
        }
        let place = MemoryInfo::new(AllocationDevice::CPU, 0, AllocatorType::Device, MemoryType::CPUOutput)?;
        for name in &self.results {
            self.binding.bind_output_to_device(*name, &place)?;
        }
        Ok(())
    }

    /// Replaces the tensors.
    pub fn change(&mut self, new: impl Fn(&str, &[usize], &[f32]) -> Tensor<f32>) -> Result<()> {
        let make = |name: &str, value: &OrtTensor<f32>| {
            let (shape, data) = value.extract_tensor();
            new(name, &shape.iter().map(|d| *d as usize).collect::<Vec<_>>(), data)
        };
        let kept = self.kept.iter().map(|(names, value)| (names.clone(), make(&names[0], value))).collect();
        self.binding.clear();
        for (name, value) in &mut self.fixed {
            *value = owned(make(name, value))?;
        }
        self.keep(kept)
    }

    pub fn run(&mut self, inputs: &[(&str, &Tensor<i64>)]) -> Result<Outputs> {
        for (name, value) in inputs {
            self.binding.bind_input(*name, &owned((*value).clone())?)?;
        }
        let outputs = self.session.run_binding(&self.binding)?;
        let out = self.results.iter().map(|name| Output::copy(&outputs[*name])).collect::<Result<_>>()?;
        Ok(Outputs(out))
    }
}
