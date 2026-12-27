//! What the translated modules need around expressions: control flow, module
//! globals, shared variables and constants.

use crate::*;
use std::cell::RefCell;
use std::rc::Rc;

/// How a block with a `finally` or `with` around it was left.
pub enum Flow {
    Done,
    Raise(Exc),
    Return(Val),
    Break,
    Continue,
}

/// `?` inside `try`.
#[macro_export]
macro_rules! t {
    ($label:lifetime, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => break $label Err(e),
        }
    };
}

/// `?` inside a block with a `finally`.
#[macro_export]
macro_rules! f {
    ($label:lifetime, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => break $label $crate::Flow::Raise(e),
        }
    };
}

/// The entry of `with`.
pub fn enter(cm: &Val) -> R {
    match cm {
        Val::Native(n) => n.enter(cm),
        v => {
            if let Val::Obj(o) = v
                && o.cls.find(S::__enter__).is_none()
            {
                return raise(
                    T::TypeError,
                    format!("'{}' object does not support the context manager protocol", type_name(v)),
                );
            }
            call_method(v, S::__enter__, Args::default())
        }
    }
}

/// The exit of `with`, which may end an exception.
pub fn leave(cm: &Val, flow: Flow) -> R<Flow> {
    let raised = match &flow {
        Flow::Raise(e) => Some(e),
        _ => None,
    };
    let ends = match cm {
        Val::Native(n) => n.exit(cm, raised)?,
        v => {
            let args = match raised {
                Some(e) => Args::from([Val::Class(e.0.cls.clone()), e.val(), Val::None]),
                None => Args::from([Val::None, Val::None, Val::None]),
            };
            truthy(&call_method(v, S::__exit__, args)?)?
        }
    };
    Ok(match flow {
        Flow::Raise(_) if ends => Flow::Done,
        f => f,
    })
}

/// A variable that is read before it surely has a value.
#[inline]
pub fn bound<'a>(v: &'a Val, name: &str) -> R<&'a Val> {
    match v {
        Val::Unbound => unbound(name),
        v => Ok(v),
    }
}

#[cold]
fn unbound<V>(name: &str) -> R<V> {
    raise(
        T::UnboundLocalError,
        format!("cannot access local variable '{name}' where it is not associated with a value"),
    )
}

pub fn bound_in(ns: &Namespace, name: Sym) -> R {
    ns.get(name).map_or_else(|| no_name(&name.name()), Ok)
}

#[cold]
pub fn no_name(name: &str) -> R {
    raise(T::NameError, format!("name '{name}' is not defined"))
}

/// A variable that closures share.
#[derive(Clone)]
pub struct Cell(Rc<RefCell<Val>>);

impl Cell {
    pub fn new(v: Val) -> Cell {
        Cell(Rc::new(RefCell::new(v)))
    }

    pub fn empty() -> Cell {
        Cell::new(Val::Unbound)
    }

    #[inline]
    pub fn get(&self, name: &str) -> R {
        match &*self.0.borrow() {
            Val::Unbound => unbound(name),
            v => Ok(v.clone()),
        }
    }

    #[inline]
    pub fn set(&self, v: Val) {
        let old = self.0.replace(v);
        drop(old);
    }
}

/// The global variables of a module.
pub struct Globals {
    slots: RefCell<Vec<Val>>,
    state: std::cell::Cell<u8>,
}

impl Globals {
    pub fn new(n: usize) -> Globals {
        Globals { slots: RefCell::new(vec![Val::Unbound; n]), state: Default::default() }
    }
}

pub type Global = std::thread::LocalKey<Globals>;

/// Runs a module's body the first time that something needs it. While it
/// runs, those that import it in a circle see what is there so far.
pub fn init_module(g: &'static Global, parts: &[fn() -> R<()>]) -> R<()> {
    if g.with(|g| g.state.replace(1)) != 0 {
        return Ok(());
    }
    for part in parts {
        if let Err(e) = part() {
            g.with(|g| g.state.set(0));
            return Err(e);
        }
    }
    Ok(())
}

#[inline]
pub fn global(g: &'static Global, i: usize, init: fn() -> R<()>, names: &[&str]) -> R {
    match g.with(|g| g.slots.borrow()[i].clone()) {
        Val::Unbound => first_global(g, i, init, names),
        v => Ok(v),
    }
}

#[cold]
#[inline(never)]
fn first_global(g: &'static Global, i: usize, init: fn() -> R<()>, names: &[&str]) -> R {
    init()?;
    match g.with(|g| g.slots.borrow()[i].clone()) {
        Val::Unbound => no_name(names[i]),
        v => Ok(v),
    }
}

pub fn set_global(g: &'static Global, i: usize, v: Val) {
    let old = g.with(|g| std::mem::replace(&mut g.slots.borrow_mut()[i], v));
    drop(old);
}

pub fn global_named(g: &'static Global, name: &str, init: fn() -> R<()>, names: &[&str]) -> R {
    match names.iter().position(|n| *n == name) {
        Some(i) => global(g, i, init, names),
        None => no_name(name),
    }
}

pub fn slot_named(g: &'static Global, name: &str, names: &[&str]) -> Option<Val> {
    let i = names.iter().position(|n| *n == name)?;
    match g.with(|g| g.slots.borrow()[i].clone()) {
        Val::Unbound => None,
        v => Some(v),
    }
}

/// The value of a function, made once.
pub fn cached(g: &'static Global, i: usize, make: impl FnOnce() -> Val) -> Val {
    match g.with(|g| g.slots.borrow()[i].clone()) {
        Val::Unbound => {
            let v = make();
            set_global(g, i, v.clone());
            v
        }
        v => v,
    }
}

/// A constant of a module, made once.
#[inline]
pub fn constant(g: &'static Global, i: usize, all: &[fn() -> Val]) -> Val {
    match g.with(|g| g.slots.borrow()[i].clone()) {
        Val::Unbound => cached(g, i, all[i]),
        v => v,
    }
}

pub fn native_attr(module: &Val, name: Sym) -> Val {
    attr(module, name).unwrap_or_else(|e| stub(&format!("{} ({e})", &*name.name())))
}

/// `globals()`
pub fn globals_dict(module: &Val) -> R {
    Ok(Val::native(GlobalsDict(module.clone())))
}

struct GlobalsDict(Val);

impl Native for GlobalsDict {
    fn class(&self) -> Rc<Class> {
        cls(T::Dict)
    }
    fn getitem(&self, key: &Val) -> R {
        attr(&self.0, Sym::new(&str(key)?)).map_err(|_| match key_error::<()>(key) {
            Err(e) => e,
            Ok(()) => exc(T::KeyError, ""),
        })
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        match name {
            S::get => attr_or(&self.0, Sym::new(&*str(&args.pos[0])?), args.pos.get(1).cloned().unwrap_or(Val::None))
                .map(Some),
            _ => Ok(None),
        }
    }
    fn contains(&self, _: &Val, item: &Val) -> R<bool> {
        has_attr(&self.0, Sym::new(&str(item)?))
    }
    fn repr(&self) -> R<String> {
        Ok("{...}".into())
    }
}

/// Something that is not ported: it can be imported and passed around, but
/// using it raises `NotImplementedError`.
pub struct Stub(String);

impl Native for Stub {
    fn class(&self) -> Rc<Class> {
        thread_class!("NotPorted", "builtins")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(Some(stub(&format!("{}.{}", self.0, &*name.name()))))
    }
    fn call(&self, _: Args) -> R {
        raise(T::NotImplementedError, format!("not ported: {}", self.0))
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        raise(T::NotImplementedError, format!("not ported: {}.{}", self.0, &*name.name()))
    }
    fn getitem(&self, _: &Val) -> R {
        Ok(stub(&self.0))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<not ported: {}>", self.0))
    }
}

pub fn stub(name: &str) -> Val {
    Val::native(Stub(name.into()))
}

/// `a is b`
#[inline]
pub fn same(a: &Val, b: &Val) -> bool {
    a.is(b)
}

/// `{...}` of constants after `in`.
pub fn const_set<const N: usize>(items: [Val; N]) -> Val {
    Val::frozenset(Set::from_vals(items).unwrap_or_default())
}

/// A set display of constants, which CPython fills from a frozenset.
pub fn literal_set(items: &Val) -> R {
    let mut out = Set::new();
    if let Val::FrozenSet(s) = items {
        out.merge(s)?;
    }
    Ok(Val::set(out))
}

pub fn set_of(items: Vec<Val>) -> R {
    Set::from_vals(items).map(Val::set)
}

pub fn frozenset_of(items: Vec<Val>) -> R {
    Set::from_vals(items).map(Val::frozenset)
}

pub fn extend_vec(v: &mut Vec<Val>, items: &Val) -> R<()> {
    v.extend(to_vec(items)?);
    Ok(())
}

pub fn owned(items: Vec<Val>) -> It {
    It::Owned(items.into_iter())
}

pub fn range_iter(args: &[Val]) -> R<It> {
    iter(&builtins::range(args)?)
}

/// `x op= v` for a local variable.
#[inline]
pub fn augment(op: Op, v: Val, x: &mut Val) -> R<()> {
    match (&mut *x, &v, op) {
        (Val::Float(a), Val::Float(b), Op::Add) => {
            *a += b;
            return Ok(());
        }
        (Val::Int(a), Val::Int(b), Op::Add) if let Some(c) = a.checked_add(*b) => {
            *a = c;
            return Ok(());
        }
        _ => {}
    }
    *x = inplace(op, x, &v)?;
    Ok(())
}

/// `super().name`
pub fn super_attr(class: &Val, this: &Val, name: Sym) -> R {
    match super_lookup(class, this, name)? {
        Some(v) => Ok(v),
        None => {
            let (class, this) = (class.clone(), this.clone());
            Ok(Func::raw(&name.name(), move |args| super_call(&class, &this, name, args)))
        }
    }
}

pub fn stop_iteration() -> R {
    raise(T::StopIteration, "")
}

pub fn big_int(digits: &str) -> Val {
    builtins::parse_int(digits, 10).unwrap_or_default()
}

pub fn no_annotation() -> R {
    Ok(Val::None)
}
