//! `threading`, `concurrent.futures`, `queue` and `atexit` for one thread.
//!
//! The values of this runtime belong to one thread. What Python code starts in
//! another thread or process runs here when it is started, so results are the
//! same and only the order in time differs.

use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// `Lock`, `RLock` and the semaphores.
struct Lock {
    kind: &'static str,
    held: Cell<i64>,
    most: i64,
    bounded: bool,
}

impl Lock {
    fn take(&self, wait: bool) -> R<bool> {
        if self.held.get() >= self.most {
            return if wait {
                raise(T::RuntimeError, "this lock is held and nothing can release it")
            } else {
                Ok(false)
            };
        }
        self.held.set(self.held.get() + 1);
        Ok(true)
    }

    fn release(&self, n: i64) -> R<()> {
        if self.held.get() < n && (self.bounded || self.kind != "Semaphore") {
            return raise(
                if self.bounded { T::ValueError } else { T::RuntimeError },
                if self.bounded { "Semaphore released too many times" } else { "release unlocked lock" },
            );
        }
        self.held.set(self.held.get() - n);
        Ok(())
    }
}

impl Native for Lock {
    fn class(&self) -> Rc<Class> {
        thread_class!("lock", "_thread")
    }
    fn methods(&self) -> &'static [&'static str] {
        &["acquire", "release", "locked", "wait", "notify", "notify_all", "wait_for"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::acquire => {
                let [blocking, timeout] = std::mem::take(args).bind("acquire", ["blocking", "timeout"], 0)?;
                let wait = (matches!(blocking, Val::Unbound) || truthy(&blocking)?)
                    && (matches!(timeout, Val::Unbound | Val::None) || builtins::to_f64(&timeout)? < 0.0);
                Val::Bool(self.take(wait)?)
            }
            S::release => {
                let n = args.pos.first().map_or(Ok(1), index_of)?;
                self.release(n)?;
                Val::None
            }
            S::locked => Val::Bool(self.held.get() >= self.most.min(1)),
            S::notify | S::notify_all => Val::None,
            S::wait => Val::Bool(true),
            S::wait_for => call0(&args.pos[0])?,
            _ => return Ok(None),
        }))
    }
    fn enter(&self, this: &Val) -> R {
        self.take(true)?;
        Ok(this.clone())
    }
    fn exit(&self, _: &Val, _: Option<&Exc>) -> R<bool> {
        self.release(1).map(|_| false)
    }
    fn repr(&self) -> R<String> {
        Ok(format!(
            "<{} _thread.{} object at 0x7f0000000000>",
            if self.held.get() > 0 { "locked" } else { "unlocked" },
            self.kind
        ))
    }
}

fn lock(kind: &'static str, most: i64, bounded: bool) -> R {
    Ok(Val::native(Lock { kind, held: Cell::new(0), most, bounded }))
}

#[allow(non_snake_case)]
pub fn Lock_(_: Args) -> R {
    lock("lock", 1, false)
}
#[allow(non_snake_case)]
pub fn RLock(_: Args) -> R {
    lock("RLock", i64::MAX, false)
}
#[allow(non_snake_case)]
pub fn Condition(args: Args) -> R {
    match args.pos.first() {
        Some(l) if !l.is_none() && l.as_native::<Lock>().is_some() => Ok(l.clone()),
        _ => lock("RLock", i64::MAX, false),
    }
}
#[allow(non_snake_case)]
pub fn Semaphore(args: Args) -> R {
    let [n] = args.bind("Semaphore", ["value"], 0)?;
    lock("Semaphore", if matches!(n, Val::Unbound) { 1 } else { index_of(&n)? }, false)
}
#[allow(non_snake_case)]
pub fn BoundedSemaphore(args: Args) -> R {
    let [n] = args.bind("BoundedSemaphore", ["value"], 0)?;
    lock("Semaphore", if matches!(n, Val::Unbound) { 1 } else { index_of(&n)? }, true)
}

struct Event(Cell<bool>);

impl Native for Event {
    fn class(&self) -> Rc<Class> {
        thread_class!("Event", "threading")
    }
    fn methods(&self) -> &'static [&'static str] {
        &["set", "clear", "is_set", "wait"]
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::set => {
                self.0.set(true);
                Val::None
            }
            S::clear => {
                self.0.set(false);
                Val::None
            }
            S::is_set | S::wait => Val::Bool(self.0.get()),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok("<threading.Event>".into())
    }
}

#[allow(non_snake_case)]
pub fn Event_(_: Args) -> R {
    Ok(Val::native(Event(Cell::new(false))))
}

struct Thread {
    target: Val,
    args: RefCell<Args>,
    name: Val,
    daemon: Val,
}

impl Native for Thread {
    fn class(&self) -> Rc<Class> {
        thread_class!("Thread", "threading")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::name => Some(self.name.clone()),
            S::daemon => Some(self.daemon.clone()),
            S::ident | S::native_id => Some(1.into()),
            _ => None,
        })
    }
    fn setattr(&self, _: Sym, _: Val) -> R<bool> {
        Ok(true)
    }
    fn methods(&self) -> &'static [&'static str] {
        &["start", "join", "is_alive", "run"]
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok(Some(match name {
            S::start | S::run => {
                if !self.target.is_none()
                    && let Err(e) = call(&self.target, std::mem::take(&mut *self.args.borrow_mut()))
                {
                    if name == S::run {
                        return Err(e);
                    }
                    io::write_out(2, format!("Exception in thread {}: {e}\n", str(&self.name)?).as_bytes())?;
                }
                Val::None
            }
            S::join => Val::None,
            S::is_alive => Val::Bool(false),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<Thread({}, stopped)>", str(&self.name)?))
    }
}

#[allow(non_snake_case)]
pub fn Thread_(args: Args) -> R {
    let [_, target, name, positional, named, daemon] =
        args.bind("Thread", ["group", "target", "name", "args", "kwargs", "daemon"], 0)?;
    let given = |v: Val, d: Val| if matches!(v, Val::Unbound) { d } else { v };
    let mut call_args = Args::default();
    if !matches!(positional, Val::Unbound) {
        call_args.extend(&positional)?;
    }
    if !matches!(named, Val::Unbound | Val::None) {
        call_args.extend_kw(&named)?;
    }
    Ok(Val::native(Thread {
        target: given(target, Val::None),
        args: RefCell::new(call_args),
        name: given(name, Val::str("Thread-1")),
        daemon: given(daemon, Val::Bool(false)),
    }))
}

pub fn current_thread(_: Args) -> R {
    Thread_(Args::default().with(S::name, Val::str("MainThread")))
}
pub fn main_thread(args: Args) -> R {
    current_thread(args)
}
pub fn get_ident(_: Args) -> R {
    Ok(1.into())
}
pub fn active_count(_: Args) -> R {
    Ok(1.into())
}
pub fn local(_: Args) -> R {
    Ok(namespace(Dict::default()))
}

native_module!("threading"; Lock_ as Lock, RLock, Condition, Semaphore, BoundedSemaphore, Event_ as Event, Thread_ as Thread, current_thread, main_thread, get_ident, active_count, local);

pub mod _thread {
    use super::*;

    pub fn allocate_lock(args: Args) -> R {
        Lock_(args)
    }

    native_module!("_thread"; allocate_lock, RLock, get_ident);
}

pub mod futures {
    use super::*;

    struct Future {
        result: Result<Val, Exc>,
    }

    impl Native for Future {
        fn class(&self) -> Rc<Class> {
            thread_class!("Future", "concurrent.futures._base")
        }
        fn methods(&self) -> &'static [&'static str] {
            &["result", "exception", "done", "cancel", "cancelled", "running", "add_done_callback"]
        }
        fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
            Ok(Some(match name {
                S::result => self.result.clone()?,
                S::exception => match &self.result {
                    Ok(_) => Val::None,
                    Err(e) => e.val(),
                },
                S::done => Val::Bool(true),
                S::cancel | S::cancelled | S::running => Val::Bool(false),
                S::add_done_callback => call1(&args.pos[0], this.clone())?,
                _ => return Ok(None),
            }))
        }
        fn hash(&self) -> R<Option<i64>> {
            Ok(Some(self as *const Future as i64 >> 4))
        }
        fn repr(&self) -> R<String> {
            Ok("<Future at 0x7f0000000000 state=finished>".into())
        }
    }

    struct Pool {
        workers: Val,
        down: Cell<bool>,
    }

    impl Native for Pool {
        fn class(&self) -> Rc<Class> {
            thread_class!("ThreadPoolExecutor", "concurrent.futures.thread")
        }
        fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
            Ok((name == S::_max_workers).then(|| self.workers.clone()))
        }
        fn methods(&self) -> &'static [&'static str] {
            &["submit", "map", "shutdown"]
        }
        fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
            Ok(Some(match name {
                S::submit => {
                    if self.down.get() {
                        return raise(T::RuntimeError, "cannot schedule new futures after shutdown");
                    }
                    let f = args.pos.remove(0);
                    Val::native(Future { result: call(&f, std::mem::take(args)) })
                }
                S::map => {
                    args.take(S::timeout);
                    args.take(S::chunksize);
                    let f = args.pos.remove(0);
                    let mut its = args.pos.iter().map(iter).collect::<R<Vec<_>>>()?;
                    let mut out = vec![];
                    'rows: loop {
                        let mut row = Args::default();
                        for it in &mut its {
                            match it.next()? {
                                Some(v) => row.push(v),
                                None => break 'rows,
                            }
                        }
                        out.push(call(&f, row)?);
                    }
                    Val::iter(It::Owned(out.into_iter()))
                }
                S::shutdown => {
                    self.down.set(true);
                    Val::None
                }
                _ => return Ok(None),
            }))
        }
        fn repr(&self) -> R<String> {
            Ok("<concurrent.futures.thread.ThreadPoolExecutor object at 0x7f0000000000>".into())
        }
    }

    #[allow(non_snake_case)]
    pub fn ThreadPoolExecutor(mut args: Args) -> R {
        let workers = args.take(S::max_workers).or_else(|| args.pos.first().cloned()).unwrap_or(Val::Int(1));
        if let Some(f) = args.take(S::initializer) {
            let a = args.take(S::initargs).unwrap_or_else(|| Val::tuple([]));
            let mut b = Args::default();
            b.extend(&a)?;
            call(&f, b)?;
        }
        Ok(Val::native(Pool { workers, down: Cell::new(false) }))
    }
    #[allow(non_snake_case)]
    pub fn ProcessPoolExecutor(args: Args) -> R {
        ThreadPoolExecutor(args)
    }
    pub fn as_completed(args: Args) -> R {
        Ok(Val::iter(It::Owned(to_vec(&args.pos[0])?.into_iter())))
    }
    pub fn wait(args: Args) -> R {
        let done = Val::set(Set::from_vals(to_vec(&args.pos[0])?)?);
        let class =
            collections::namedtuple(Args::from([Val::str("DoneAndNotDoneFutures"), Val::str("done not_done")]))?;
        call(&class, Args::from([done, Val::set(Set::new())]))
    }

    fn others(name: Sym) -> Option<Val> {
        Some(match &*name.name() {
            "ALL_COMPLETED" => Val::str("ALL_COMPLETED"),
            "FIRST_COMPLETED" => Val::str("FIRST_COMPLETED"),
            "FIRST_EXCEPTION" => Val::str("FIRST_EXCEPTION"),
            "Future" => Val::Class(thread_class!("Future", "concurrent.futures._base")),
            "CancelledError" => tval(T::CancelledError),
            "TimeoutError" => tval(T::TimeoutError),
            _ => return None,
        })
    }

    native_module!("concurrent.futures"; ThreadPoolExecutor, ProcessPoolExecutor, as_completed, wait => others);

    pub mod process {
        use super::*;
        native_module!("concurrent.futures.process"; ProcessPoolExecutor; BrokenProcessPool = tval(T::BrokenProcessPool));
    }
}

pub mod atexit {
    use super::*;

    thread_local! {
        static LAST: RefCell<Vec<(Val, Args)>> = const { RefCell::new(vec![]) };
    }

    pub fn register(mut args: Args) -> R {
        let f = args.pos.remove(0);
        LAST.with(|l| l.borrow_mut().push((f.clone(), args)));
        Ok(f)
    }
    pub fn unregister(args: Args) -> R {
        LAST.with(|l| l.borrow_mut().retain(|(f, _)| !f.is(&args.pos[0])));
        Ok(Val::None)
    }
    /// Runs what was registered, the last first.
    pub fn run() {
        while let Some((f, args)) = LAST.with(|l| l.borrow_mut().pop()) {
            let _ = call(&f, args);
        }
    }

    native_module!("atexit"; register, unregister);
}
