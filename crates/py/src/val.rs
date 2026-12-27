//! The value that every Python expression has.

use crate::*;
use num_bigint::BigInt;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Default)]
pub enum Val {
    /// A variable that has no value yet.
    #[default]
    Unbound,
    None,
    Bool(bool),
    Int(i64),
    /// Only for numbers that do not fit an `Int`.
    Big(Rc<BigInt>),
    Float(f64),
    Str(Str),
    Bytes(Rc<Vec<u8>>),
    ByteArray(Rc<RefCell<Vec<u8>>>),
    Tuple(Tuple),
    List(Rc<RefCell<Vec<Val>>>),
    Dict(Rc<DictObj>),
    Set(Rc<RefCell<Set>>),
    FrozenSet(Rc<Set>),
    Range(Rc<[i64; 3]>),
    Slice(Rc<[Val; 3]>),
    Class(Rc<Class>),
    Obj(Rc<Obj>),
    Func(Rc<Func>),
    Method(Rc<(Val, Val)>),
    Iter(Rc<RefCell<It>>),
    Native(Rc<dyn Native>),
    Module(Rc<Module>),
    Ellipsis,
    NotImplemented,
}

pub enum DictKind {
    Plain,
    Ordered,
    Counter,
    Default(RefCell<Val>),
}

pub struct DictObj {
    pub map: RefCell<Dict>,
    pub kind: DictKind,
}

/// An instance of a class that was defined in Python.
pub struct Obj {
    pub cls: Rc<Class>,
    pub slots: RefCell<Vec<Val>>,
    /// The value of the builtin type that the class derives from, or the
    /// arguments of an exception.
    pub base: RefCell<Val>,
    pub id: u64,
}

pub struct Module {
    pub name: Str,
    pub attrs: RefCell<SymMap<Val>>,
    /// Finds what is not in `attrs`, such as functions of the runtime.
    pub lookup: fn(Sym) -> Option<Val>,
}

/// An object that is written in Rust.
#[allow(unused_variables)]
pub trait Native: Any {
    fn class(&self) -> Rc<Class>;
    fn getattr(&self, this: &Val, name: Sym) -> R<Option<Val>> {
        Ok(None)
    }
    fn setattr(&self, name: Sym, value: Val) -> R<bool> {
        Ok(false)
    }
    /// `None` if there is no such method.
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(None)
    }
    /// The methods that `call_method` knows, for reading them as values.
    fn methods(&self) -> &'static [&'static str] {
        &[]
    }
    fn call(&self, args: Args) -> R {
        raise(T::TypeError, format!("'{}' object is not callable", self.class().name.as_ref_str()))
    }
    /// The bytes behind an object that has a buffer, in C order, and the
    /// format of its items.
    fn buffer(&self) -> Option<(std::borrow::Cow<'_, [u8]>, char)> {
        None
    }
    fn len(&self) -> Option<R<usize>> {
        None
    }
    fn truthy(&self) -> R<bool> {
        match self.len() {
            Some(n) => Ok(n? > 0),
            None => Ok(true),
        }
    }
    fn getitem(&self, key: &Val) -> R {
        raise(T::TypeError, format!("'{}' object is not subscriptable", self.class().name.as_ref_str()))
    }
    fn setitem(&self, key: &Val, value: Val) -> R<()> {
        raise(T::TypeError, format!("'{}' object does not support item assignment", self.class().name.as_ref_str()))
    }
    fn delitem(&self, key: &Val) -> R<()> {
        raise(T::TypeError, format!("'{}' object doesn't support item deletion", self.class().name.as_ref_str()))
    }
    fn contains(&self, this: &Val, item: &Val) -> R<bool> {
        let mut it = iter(this)?;
        while let Some(v) = it.next()? {
            if v.is(item) || eq(&v, item)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn iter(&self, this: &Val) -> R<It> {
        raise(T::TypeError, format!("'{}' object is not iterable", self.class().name.as_ref_str()))
    }
    /// Whether `next` gives values; asking must not take one.
    fn iterates(&self) -> bool {
        false
    }
    fn next(&self) -> Option<R<Option<Val>>> {
        None
    }
    /// `None` leaves the comparison to identity.
    fn eq(&self, this: &Val, other: &Val) -> R<Option<Val>> {
        Ok(None)
    }
    fn compare(&self, this: &Val, op: Cmp, other: &Val) -> R<Option<Val>> {
        Ok(None)
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(None)
    }
    /// `reflected` if this object is on the right.
    fn binary(&self, this: &Val, op: Op, other: &Val, reflected: bool) -> R<Option<Val>> {
        Ok(None)
    }
    fn unary(&self, this: &Val, op: char) -> R<Option<Val>> {
        Ok(None)
    }
    fn repr(&self) -> R<String>;
    fn str(&self) -> R<String> {
        self.repr()
    }
    /// `__enter__`
    fn enter(&self, this: &Val) -> R {
        Ok(this.clone())
    }
    /// `__exit__`: true if the exception ends here.
    fn exit(&self, this: &Val, exception: Option<&Exc>) -> R<bool> {
        Ok(false)
    }
}

impl Str {
    pub fn as_ref_str(&self) -> &str {
        self
    }
}

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

pub fn next_id() -> u64 {
    NEXT_ID.with(|n| {
        n.set(n.get() + 1);
        n.get()
    })
}

impl Val {
    #[inline]
    pub fn str(s: impl Into<Box<str>>) -> Val {
        Val::Str(Str::new(s))
    }

    pub fn list(items: Vec<Val>) -> Val {
        Val::List(Rc::new(RefCell::new(items)))
    }

    pub fn tuple(items: impl Into<Tuple>) -> Val {
        Val::Tuple(items.into())
    }

    pub fn dict(map: Dict) -> Val {
        Val::Dict(Rc::new(DictObj { map: RefCell::new(map), kind: DictKind::Plain }))
    }

    pub fn dict_of(kind: DictKind, map: Dict) -> Val {
        Val::Dict(Rc::new(DictObj { map: RefCell::new(map), kind }))
    }

    pub fn set(set: Set) -> Val {
        Val::Set(Rc::new(RefCell::new(set)))
    }

    pub fn frozenset(set: Set) -> Val {
        Val::FrozenSet(Rc::new(set))
    }

    pub fn bytes(data: impl Into<Vec<u8>>) -> Val {
        Val::Bytes(Rc::new(data.into()))
    }

    pub fn iter(it: It) -> Val {
        Val::Iter(Rc::new(RefCell::new(it)))
    }

    pub fn native(n: impl Native) -> Val {
        Val::Native(Rc::new(n))
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Val::None)
    }

    /// The Rust object behind a native value, if it has this type.
    pub fn as_native<N: Native>(&self) -> Option<&N> {
        match self {
            Val::Native(n) => (n.as_ref() as &dyn Any).downcast_ref::<N>(),
            _ => None,
        }
    }

    /// `a is b`
    pub fn is(&self, other: &Val) -> bool {
        match (self, other) {
            (Val::None, Val::None)
            | (Val::Ellipsis, Val::Ellipsis)
            | (Val::NotImplemented, Val::NotImplemented)
            | (Val::Unbound, Val::Unbound) => true,
            (Val::Bool(a), Val::Bool(b)) => a == b,
            (Val::Int(a), Val::Int(b)) => a == b,
            (Val::Float(a), Val::Float(b)) => a.to_bits() == b.to_bits(),
            (Val::Str(a), Val::Str(b)) => a.same(b) || a.len() <= 1 && a == b,
            (Val::Tuple(a), Val::Tuple(b)) => a.ptr_eq(b) || a.is_empty() && b.is_empty(),
            (Val::Class(a), Val::Class(b)) => Rc::ptr_eq(a, b),
            (Val::Func(a), Val::Func(b)) => Rc::ptr_eq(a, b) || a.same_code(b),
            _ => matches!((self.address(), other.address()), (Some(a), Some(b)) if a == b),
        }
    }

    /// Where the value lives, if it is on the heap.
    pub fn address(&self) -> Option<usize> {
        fn at<T: ?Sized>(rc: &Rc<T>) -> usize {
            Rc::as_ptr(rc) as *const u8 as usize
        }
        Some(match self {
            Val::Big(x) => at(x),
            Val::Str(x) => x.address(),
            Val::Bytes(x) => at(x),
            Val::ByteArray(x) => at(x),
            Val::Tuple(x) => x.address(),
            Val::List(x) => at(x),
            Val::Dict(x) => at(x),
            Val::Set(x) => at(x),
            Val::FrozenSet(x) => at(x),
            Val::Range(x) => at(x),
            Val::Slice(x) => at(x),
            Val::Class(x) => at(x),
            Val::Obj(x) => at(x),
            Val::Func(x) => at(x),
            Val::Method(x) => at(x),
            Val::Iter(x) => at(x),
            Val::Native(x) => at(x),
            Val::Module(x) => at(x),
            _ => return None,
        })
    }

    /// The builtin value inside an instance of a class that derives from one.
    pub fn plain(&self) -> Val {
        match self {
            Val::Obj(o) if o.cls.payload.get().is_some() => o.base.borrow().clone(),
            v => v.clone(),
        }
    }
}

impl From<&str> for Val {
    fn from(s: &str) -> Val {
        Val::str(s)
    }
}
impl From<String> for Val {
    fn from(s: String) -> Val {
        Val::str(s)
    }
}
impl From<Str> for Val {
    fn from(s: Str) -> Val {
        Val::Str(s)
    }
}
impl From<bool> for Val {
    fn from(b: bool) -> Val {
        Val::Bool(b)
    }
}
impl From<i64> for Val {
    fn from(n: i64) -> Val {
        Val::Int(n)
    }
}
impl From<i32> for Val {
    fn from(n: i32) -> Val {
        Val::Int(n as i64)
    }
}
impl From<u32> for Val {
    fn from(n: u32) -> Val {
        Val::Int(n as i64)
    }
}
impl From<u8> for Val {
    fn from(n: u8) -> Val {
        Val::Int(n as i64)
    }
}
impl From<usize> for Val {
    fn from(n: usize) -> Val {
        i64::try_from(n).map_or_else(|_| big(n.into()), Val::Int)
    }
}
impl From<u64> for Val {
    fn from(n: u64) -> Val {
        i64::try_from(n).map_or_else(|_| big(n.into()), Val::Int)
    }
}
impl From<f64> for Val {
    fn from(x: f64) -> Val {
        Val::Float(x)
    }
}
impl From<f32> for Val {
    fn from(x: f32) -> Val {
        Val::Float(x as f64)
    }
}
impl From<()> for Val {
    fn from(_: ()) -> Val {
        Val::None
    }
}
impl From<Vec<u8>> for Val {
    fn from(b: Vec<u8>) -> Val {
        Val::bytes(b)
    }
}
impl From<Vec<Val>> for Val {
    fn from(v: Vec<Val>) -> Val {
        Val::list(v)
    }
}
impl<T: Into<Val>> From<Option<T>> for Val {
    fn from(v: Option<T>) -> Val {
        v.map_or(Val::None, Into::into)
    }
}

pub fn big(n: BigInt) -> Val {
    match i64::try_from(&n) {
        Ok(n) => Val::Int(n),
        Err(_) => Val::Big(Rc::new(n)),
    }
}
