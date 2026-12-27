//! Iterators, generators among them.

use crate::*;
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

pub enum It {
    List(Rc<RefCell<Vec<Val>>>, usize),
    Tuple(Tuple, usize),
    /// The next position, what to give, and the size at the start.
    Dict(Rc<DictObj>, usize, Part, usize),
    Set(Rc<RefCell<Set>>, usize, usize),
    FrozenSet(Rc<Set>, usize),
    Range(i64, usize, i64),
    Text(Str, usize),
    Bytes(Rc<Vec<u8>>, usize),
    Owned(std::vec::IntoIter<Val>),
    Fn(Box<dyn FnMut() -> R<Option<Val>>>),
    Gen(Generator),
    /// An object with `__next__`.
    Object(Val),
    Shared(Rc<RefCell<It>>),
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Keys,
    Values,
    Items,
}

/// `iter(v)`
pub fn iter(v: &Val) -> R<It> {
    Ok(match v {
        Val::List(l) => It::List(l.clone(), 0),
        Val::Tuple(t) => It::Tuple(t.clone(), 0),
        Val::Dict(d) => It::Dict(d.clone(), 0, Part::Keys, d.map.borrow().len()),
        Val::Set(s) => It::Set(s.clone(), 0, s.borrow().len()),
        Val::FrozenSet(s) => It::FrozenSet(s.clone(), 0),
        Val::Range(r) => It::Range(r[0], range_len(r), r[2]),
        Val::Str(s) => It::Text(s.clone(), 0),
        Val::Bytes(b) => It::Bytes(b.clone(), 0),
        Val::ByteArray(b) => It::Bytes(Rc::new(b.borrow().clone()), 0),
        Val::Iter(i) => It::Shared(i.clone()),
        Val::Native(n) => n.iter(v)?,
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__iter__) {
                let made = call1(&f, v.clone())?;
                if made.is(v) || matches!(&made, Val::Obj(m) if m.cls.find(S::__next__).is_some()) {
                    return Ok(It::Object(made));
                }
                return iter(&made);
            }
            if o.cls.payload.get().is_some_and(|t| !cls(t).derives(T::BaseException)) {
                return iter(&v.plain());
            }
            if o.cls.find(S::__getitem__).is_some() {
                let (v, mut i) = (v.clone(), 0);
                return Ok(It::Fn(Box::new(move || {
                    i += 1;
                    match getitem(&v, &Val::Int(i - 1)) {
                        Ok(v) => Ok(Some(v)),
                        Err(e) if e.is(T::IndexError) || e.is(T::StopIteration) => Ok(None),
                        Err(e) => Err(e),
                    }
                })));
            }
            return raise(T::TypeError, format!("'{}' object is not iterable", type_name(v)));
        }
        Val::Class(c) if c.on_enum() => It::Owned(enums::members(c).into_iter()),
        _ => return raise(T::TypeError, format!("'{}' object is not iterable", type_name(v))),
    })
}

impl It {
    #[inline]
    pub fn next(&mut self) -> R<Option<Val>> {
        match self {
            It::List(l, i) => {
                *i += 1;
                Ok(l.borrow().get(*i - 1).cloned())
            }
            It::Tuple(t, i) => {
                *i += 1;
                Ok(t.get(*i - 1).cloned())
            }
            It::Range(next, left, step) => {
                if *left == 0 {
                    return Ok(None);
                }
                *left -= 1;
                let v = *next;
                *next = next.wrapping_add(*step);
                Ok(Some(Val::Int(v)))
            }
            _ => self.next_other(),
        }
    }

    fn next_other(&mut self) -> R<Option<Val>> {
        Ok(match self {
            It::Dict(d, at, part, size) => {
                let map = d.map.borrow();
                if map.len() != *size {
                    return raise(T::RuntimeError, "dictionary changed size during iteration");
                }
                map.at_or_after(*at).map(|(i, e)| {
                    *at = i + 1;
                    match part {
                        Part::Keys => e.key.clone(),
                        Part::Values => e.value.clone(),
                        Part::Items => Val::tuple([e.key.clone(), e.value.clone()]),
                    }
                })
            }
            It::Set(s, at, size) => {
                let set = s.borrow();
                if set.len() != *size {
                    return raise(T::RuntimeError, "Set changed size during iteration");
                }
                set.at_or_after(*at).map(|(i, v)| {
                    *at = i + 1;
                    v
                })
            }
            It::FrozenSet(s, at) => s.at_or_after(*at).map(|(i, v)| {
                *at = i + 1;
                v
            }),
            It::Text(s, at) => {
                *at += 1;
                s.char_at(*at - 1).map(|c| Val::Str(Str::from_char(c)))
            }
            It::Bytes(b, at) => {
                *at += 1;
                b.get(*at - 1).map(|b| (*b).into())
            }
            It::Owned(v) => v.next(),
            It::Fn(f) => {
                let v = f()?;
                if v.is_none() {
                    *self = It::Done;
                }
                v
            }
            It::Gen(g) => g.resume(Ok(Val::None))?,
            It::Object(o) => match call_method(o, S::__next__, Args::default()) {
                Ok(v) => Some(v),
                Err(e) if e.is(T::StopIteration) => None,
                Err(e) => return Err(e),
            },
            It::Shared(i) => {
                let Ok(mut i) = i.try_borrow_mut() else { return raise(T::ValueError, "generator already executing") };
                i.next()?
            }
            It::Done => None,
            It::List(..) | It::Tuple(..) | It::Range(..) => self.next()?,
        })
    }
}

/// `list(v)` as a Rust vector.
pub fn to_vec(v: &Val) -> R<Vec<Val>> {
    match v {
        Val::List(l) => Ok(l.borrow().clone()),
        Val::Tuple(t) => Ok(t.to_vec()),
        v => drain(&mut iter(v)?),
    }
}

pub fn drain(it: &mut It) -> R<Vec<Val>> {
    if let It::Owned(v) = it {
        return Ok(v.collect());
    }
    let mut out = vec![];
    while let Some(v) = it.next()? {
        out.push(v);
    }
    Ok(out)
}

/// `next(it)` for any iterator, `None` at its end.
pub fn next_of(v: &Val) -> R<Option<Val>> {
    match v {
        Val::Iter(i) => {
            let Ok(mut i) = i.try_borrow_mut() else { return raise(T::ValueError, "generator already executing") };
            i.next()
        }
        Val::Native(n) => match n.next() {
            Some(r) => r,
            None => raise(T::TypeError, format!("'{}' object is not an iterator", type_name(v))),
        },
        Val::Obj(o) if o.cls.find(S::__next__).is_some() => It::Object(v.clone()).next(),
        _ => raise(T::TypeError, format!("'{}' object is not an iterator", type_name(v))),
    }
}

/// A generator is a future that waits after each value it gives.
pub struct Generator {
    body: Option<Pin<Box<dyn Future<Output = R>>>>,
    port: Yield,
    started: bool,
    /// What the function returned.
    pub result: Val,
}

/// The generator's side: where it leaves a value and finds what is sent.
#[derive(Clone, Default)]
pub struct Yield(Rc<Port>);

#[derive(Default)]
struct Port {
    given: RefCell<Option<Val>>,
    sent: RefCell<Option<R>>,
}

pub struct Wait<'a>(&'a Yield, Option<Val>);

impl Yield {
    /// `yield value`
    pub fn give(&self, value: Val) -> Wait<'_> {
        Wait(self, Some(value))
    }

    /// `yield from values`
    pub async fn from(&self, values: &Val) -> R {
        if let Val::Iter(i) = values {
            let mut sent: R = Ok(Val::None);
            loop {
                let step = match &mut *i.borrow_mut() {
                    It::Gen(g) => match g.resume(sent)? {
                        Some(v) => v,
                        None => return Ok(g.result.clone()),
                    },
                    other => match other.next()? {
                        Some(v) => v,
                        None => return Ok(Val::None),
                    },
                };
                sent = self.give(step).await;
                if let Err(e) = &sent
                    && !matches!(&*i.borrow(), It::Gen(_))
                {
                    return Err(e.clone());
                }
            }
        }
        let mut it = iter(values)?;
        while let Some(v) = it.next()? {
            self.give(v).await?;
        }
        Ok(Val::None)
    }
}

impl Future for Wait<'_> {
    type Output = R;
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<R> {
        match self.1.take() {
            Some(v) => {
                *self.0.0.given.borrow_mut() = Some(v);
                Poll::Pending
            }
            None => Poll::Ready(self.0.0.sent.borrow_mut().take().unwrap_or(Ok(Val::None))),
        }
    }
}

impl Generator {
    pub fn new(body: impl AsyncFnOnce(Yield) -> R + 'static) -> Generator {
        let port = Yield::default();
        let inner = port.clone();
        Generator { body: Some(Box::pin(async move { body(inner).await })), port, started: false, result: Val::None }
    }

    /// Runs to the next `yield`; an error is raised where the generator waits.
    pub fn resume(&mut self, sent: R) -> R<Option<Val>> {
        let Some(body) = &mut self.body else {
            return sent.map(|_| None);
        };
        self.started = true;
        *self.port.0.sent.borrow_mut() = Some(sent);
        match body.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Pending => Ok(self.port.0.given.borrow_mut().take()),
            Poll::Ready(r) => {
                self.body = None;
                self.result = r?;
                Ok(None)
            }
        }
    }

    pub fn close(&mut self) {
        self.body = None;
    }

    /// Raises `GeneratorExit` where the generator waits, so that its
    /// `finally` blocks run.
    pub fn resume_close(&mut self) -> R<()> {
        if self.body.is_none() || !self.started {
            return Ok(());
        }
        match self.resume(Err(exc(T::GeneratorExit, ""))) {
            Ok(None) => Ok(()),
            Ok(Some(_)) => raise(T::RuntimeError, "generator ignored GeneratorExit"),
            Err(e) if e.is(T::GeneratorExit) || e.is(T::StopIteration) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

impl Drop for Generator {
    fn drop(&mut self) {
        let _ = self.resume_close();
    }
}

/// The value of a call to a generator function.
pub fn generator(body: impl AsyncFnOnce(Yield) -> R + 'static) -> Val {
    Val::iter(It::Gen(Generator::new(body)))
}
