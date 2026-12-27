//! Descriptors, `functools` and `operator`.

use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// `staticmethod` and `classmethod`.
pub struct Wrapped {
    pub function: Val,
    pub to_class: bool,
}

pub struct Property {
    pub get: Val,
    pub set: Val,
    pub doc: Val,
}

pub struct CachedProperty {
    pub function: Val,
    pub name: Cell<Option<Sym>>,
}

/// An attribute of a class that is computed when it is read.
pub struct ClassProperty(pub fn(&Rc<Class>) -> R);

/// An element of a named tuple.
pub struct Element(pub usize);

/// `lru_cache`
pub struct Cached {
    pub function: Val,
    max: Option<usize>,
    kept: RefCell<Dict>,
    hits: Cell<i64>,
    misses: Cell<i64>,
}

pub struct Partial {
    pub function: Val,
    pub args: Args,
}

macro_rules! simple_native {
    ($type:ty, $class:expr) => {
        impl Native for $type {
            fn class(&self) -> Rc<Class> {
                $class
            }
            fn repr(&self) -> R<String> {
                Ok(format!("<{} object at 0x7f0000000000>", self.class().full_name()))
            }
        }
    };
}
pub(crate) use simple_native;

impl Native for Wrapped {
    fn class(&self) -> Rc<Class> {
        cls(if self.to_class { T::ClassMethod } else { T::StaticMethod })
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        if name == S::__func__ || name == S::__wrapped__ {
            Ok(Some(self.function.clone()))
        } else {
            lookup(&self.function, name)
        }
    }
    fn call(&self, args: Args) -> R {
        call(&self.function, args)
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<{}({})>", &*self.class().name, &*repr(&self.function)?))
    }
}

simple_native!(Element, cls(T::Property));
simple_native!(ClassProperty, cls(T::Property));

impl Native for Property {
    fn class(&self) -> Rc<Class> {
        cls(T::Property)
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::fget => Some(self.get.clone()),
            S::fset => Some(self.set.clone()),
            S::__doc__ => Some(self.doc.clone()),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["setter", "getter"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(match name {
            S::setter => {
                Some(Val::native(Property { get: self.get.clone(), set: args.pos[0].clone(), doc: self.doc.clone() }))
            }
            S::getter => {
                Some(Val::native(Property { get: args.pos[0].clone(), set: self.set.clone(), doc: self.doc.clone() }))
            }
            _ => None,
        })
    }
    fn repr(&self) -> R<String> {
        Ok("<property object at 0x7f0000000000>".into())
    }
}

impl Property {
    pub fn set(&self, v: &Val, name: Sym, value: Val) -> R<()> {
        if self.set.is_none() {
            return raise(
                T::AttributeError,
                format!("property '{}' of '{}' object has no setter", &*name.name(), type_name(v)),
            );
        }
        call(&self.set, Args::from([v.clone(), value])).map(drop)
    }
}

simple_native!(CachedProperty, thread_class!("cached_property", "functools"));

impl Native for Cached {
    fn class(&self) -> Rc<Class> {
        thread_class!("_lru_cache_wrapper", "functools")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        if name == S::__wrapped__ {
            return Ok(Some(self.function.clone()));
        }
        lookup(&self.function, name)
    }
    fn methods(&self) -> &'static [&'static str] {
        &["cache_clear", "cache_info"]
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok(match name {
            S::cache_clear => {
                self.kept.borrow_mut().clear();
                self.hits.set(0);
                self.misses.set(0);
                Some(Val::None)
            }
            S::cache_info => {
                let max = self.max.map_or(Val::None, |n| n.into());
                let class = collections::namedtuple(Args::from([
                    Val::str("CacheInfo"),
                    Val::str("hits misses maxsize currsize"),
                ]))?;
                Some(call(
                    &class,
                    Args::from([
                        self.hits.get().into(),
                        self.misses.get().into(),
                        max,
                        self.kept.borrow().len().into(),
                    ]),
                )?)
            }
            _ => None,
        })
    }
    fn call(&self, args: Args) -> R {
        if self.max == Some(0) {
            return call(&self.function, args);
        }
        let key = if args.kw.is_empty() && args.pos.len() == 1 && matches!(args.pos[0], Val::Str(_) | Val::Int(_)) {
            args.pos[0].clone()
        } else {
            let mut all = args.pos.to_vec();
            // Tells `f(1, 2)` from `f(1, b=2)` and a lone tuple from its items.
            all.push(Val::Ellipsis);
            for (n, v) in &args.kw {
                all.extend([Val::Str(n.name()), v.clone()]);
            }
            Val::tuple(all)
        };
        let found = self.kept.borrow().get(&key)?.cloned();
        if let Some(v) = found {
            self.hits.set(self.hits.get() + 1);
            if self.max.is_some() {
                self.kept.borrow_mut().move_to_end(&key, true)?;
            }
            return Ok(v);
        }
        self.misses.set(self.misses.get() + 1);
        let v = call(&self.function, args)?;
        let mut kept = self.kept.borrow_mut();
        kept.insert(key, v.clone())?;
        if self.max.is_some_and(|m| kept.len() > m) {
            kept.pop_first();
        }
        Ok(v)
    }
    fn repr(&self) -> R<String> {
        Ok("<functools._lru_cache_wrapper object at 0x7f0000000000>".into())
    }
}

impl Native for Partial {
    fn class(&self) -> Rc<Class> {
        thread_class!("partial", "functools")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::func => Some(self.function.clone()),
            S::args => Some(Val::tuple(self.args.pos.to_vec())),
            _ => None,
        })
    }
    fn call(&self, args: Args) -> R {
        let mut all = self.args.clone();
        all.pos.extend(args.pos);
        for (n, v) in args.kw {
            all.take(n);
            all.kw.push((n, v));
        }
        call(&self.function, all)
    }
    fn repr(&self) -> R<String> {
        Ok(format!("functools.partial({})", &*repr(&self.function)?))
    }
}

/// What a descriptor of the runtime gives when it is read through an
/// instance, or through its class if there is none.
pub fn bind(found: &Val, this: Option<&Val>, class: &Rc<Class>) -> R {
    if let Some(p) = found.as_native::<Property>() {
        return match this {
            Some(v) => call1(&p.get, v.clone()),
            None => Ok(found.clone()),
        };
    }
    if let Some(w) = found.as_native::<Wrapped>() {
        return Ok(if w.to_class {
            Val::Method(Rc::new((Val::Class(class.clone()), w.function.clone())))
        } else {
            w.function.clone()
        });
    }
    if let Some(p) = found.as_native::<ClassProperty>() {
        return (p.0)(class);
    }
    let Some(this) = this else { return Ok(found.clone()) };
    if let Some(e) = found.as_native::<Element>() {
        return at(&this.plain(), e.0 as i64);
    }
    if let Some(c) = found.as_native::<CachedProperty>() {
        let v = call1(&c.function, this.clone())?;
        if let (Val::Obj(o), Some(name)) = (this, c.name.get()) {
            o.set(name, v.clone());
        }
        return Ok(v);
    }
    if found.as_native::<Cached>().is_some() {
        return Ok(Val::Method(Rc::new((this.clone(), found.clone()))));
    }
    Ok(found.clone())
}

/// `object.__eq__` and the like, bound to an instance.
pub fn default_method(v: &Val, name: Sym) -> Val {
    let this = v.clone();
    Func::raw(&name.name(), move |args| {
        let arg = |i: usize| args.pos.get(i).cloned().unwrap_or(Val::None);
        Ok(match name {
            S::__init__ => {
                match &this {
                    Val::Obj(o) if o.cls.fields.borrow().is_some() => dataclass::init(&this, args)?,
                    _ => base_init(&this, args)?,
                }
                Val::None
            }
            S::__setattr__ => {
                set_attr_plain(&this, Sym::new(&*str(&arg(0))?), arg(1))?;
                Val::None
            }
            S::__eq__ => eq_v(&this, &arg(0))?,
            S::__hash__ => Val::Int(hash_of(&this)?),
            S::__repr__ => Val::Str(repr(&this)?),
            _ => Val::Str(str(&this)?),
        })
    })
}

pub fn staticmethod(args: Args) -> R {
    let [function] = args.bind("staticmethod", ["function"], 1)?;
    Ok(Val::native(Wrapped { function, to_class: false }))
}

pub fn classmethod(args: Args) -> R {
    let [function] = args.bind("classmethod", ["function"], 1)?;
    Ok(Val::native(Wrapped { function, to_class: true }))
}

pub fn property(args: Args) -> R {
    let [get, set, _, doc] = args.bind("property", ["fget", "fset", "fdel", "doc"], 0)?;
    let or_none = |v: Val| if matches!(v, Val::Unbound) { Val::None } else { v };
    Ok(Val::native(Property { get: or_none(get), set: or_none(set), doc: or_none(doc) }))
}

pub fn cached_property(args: Args) -> R {
    let [function] = args.bind("cached_property", ["func"], 1)?;
    Ok(Val::native(CachedProperty { function, name: Cell::new(None) }))
}

fn cached(function: Val, max: Option<usize>) -> Val {
    Val::native(Cached { function, max, kept: Default::default(), hits: Cell::new(0), misses: Cell::new(0) })
}

pub fn lru_cache(args: Args) -> R {
    let [max, _typed] = args.bind("lru_cache", ["maxsize", "typed"], 0)?;
    let max = match max {
        Val::Unbound => Some(128),
        Val::None => None,
        v if callable(&v) => return Ok(cached(v, Some(128))),
        v => Some(index_of(&v)?.max(0) as usize),
    };
    Ok(Func::raw("decorating_function", move |args| Ok(cached(args.pos[0].clone(), max))))
}

pub fn cache(args: Args) -> R {
    Ok(cached(args.pos[0].clone(), None))
}

pub fn partial(mut args: Args) -> R {
    if args.pos.is_empty() {
        return raise(T::TypeError, "type 'partial' takes at least one argument");
    }
    let function = args.pos.remove(0);
    Ok(Val::native(Partial { function, args }))
}

pub fn reduce(args: Args) -> R {
    let [f, items, start] = args.bind("reduce", ["function", "iterable", "initial"], 2)?;
    let mut it = iter(&items)?;
    let mut acc = match start {
        Val::Unbound => match it.next()? {
            Some(v) => v,
            None => return raise(T::TypeError, "reduce() of empty iterable with no initial value"),
        },
        v => v,
    };
    while let Some(v) = it.next()? {
        acc = call(&f, Args::from([acc, v]))?;
    }
    Ok(acc)
}

/// Copies what identifies a function to the one that wraps it.
pub fn update_wrapper(args: Args) -> R {
    let (wrapper, wrapped) = (args.pos[0].clone(), args.pos[1].clone());
    for name in [S::__module__, S::__name__, S::__qualname__, S::__doc__] {
        if let Some(v) = lookup(&wrapped, name)? {
            set_attr_plain(&wrapper, name, v)?;
        }
    }
    set_attr_plain(&wrapper, S::__wrapped__, wrapped)?;
    Ok(wrapper)
}

pub fn wraps(args: Args) -> R {
    let wrapped = args.pos[0].clone();
    Ok(Func::raw("wraps", move |args| update_wrapper(Args::from([args.pos[0].clone(), wrapped.clone()]))))
}

/// `cmp_to_key`: sorts through a class whose `<` asks the function.
pub fn cmp_to_key(args: Args) -> R {
    let f = args.pos[0].clone();
    Ok(Func::raw("cmp_to_key", move |args| Ok(Val::native(CmpKey(f.clone(), args.pos[0].clone())))))
}

struct CmpKey(Val, Val);

impl Native for CmpKey {
    fn class(&self) -> Rc<Class> {
        thread_class!("KeyWrapper", "functools")
    }
    fn compare(&self, _: &Val, op: Cmp, other: &Val) -> R<Option<Val>> {
        let Some(other) = other.as_native::<CmpKey>() else { return Ok(None) };
        let r = call(&self.0, Args::from([self.1.clone(), other.1.clone()]))?;
        compare(op, &r, &Val::Int(0)).map(Some)
    }
    fn repr(&self) -> R<String> {
        Ok("<functools.KeyWrapper object at 0x7f0000000000>".into())
    }
}

/// `total_ordering`: the other comparisons from `__lt__` and `__eq__`.
pub fn total_ordering(args: Args) -> R {
    let class = args.pos[0].clone();
    let Val::Class(c) = &class else { return raise(T::TypeError, "total_ordering expects a class") };
    let from = |root: Sym, name: Sym| {
        Func::method(&name.name(), move |args| {
            let (a, b) = (&args.pos[0], &args.pos[1]);
            let holds = truthy(&call_method(a, root, Args::from([b.clone()]))?)?;
            Ok(Val::Bool(match (root, name) {
                (S::__lt__, S::__le__) => holds || eq(a, b)?,
                (S::__lt__, S::__gt__) => !holds && ne(a, b)?,
                (S::__lt__, _) => !holds,
                (S::__gt__, S::__ge__) => holds || eq(a, b)?,
                (S::__gt__, S::__lt__) => !holds && ne(a, b)?,
                (S::__le__, S::__lt__) => holds && ne(a, b)?,
                (S::__le__, S::__ge__) => !holds || eq(a, b)?,
                (S::__ge__, S::__gt__) => holds && ne(a, b)?,
                (S::__ge__, S::__le__) => !holds || eq(a, b)?,
                _ => !holds,
            }))
        })
    };
    let all = [S::__lt__, S::__gt__, S::__le__, S::__ge__];
    if let Some(root) = all.into_iter().find(|n| c.find(*n).is_some()) {
        for name in all {
            if c.find(name).is_none() {
                c.set(name, from(root, name));
            }
        }
    }
    Ok(class)
}

native_module!("functools"; lru_cache, cache, partial, reduce, wraps, update_wrapper, cached_property, cmp_to_key, total_ordering);

pub mod operator {
    use crate::*;

    pub fn itemgetter(args: Args) -> R {
        let keys = args.pos;
        Ok(Func::raw("itemgetter", move |args| match &keys[..] {
            [k] => crate::getitem(&args.pos[0], k),
            all => all.iter().map(|k| crate::getitem(&args.pos[0], k)).collect::<R<Vec<_>>>().map(Val::tuple),
        }))
    }

    pub fn attrgetter(args: Args) -> R {
        let names = args.pos.iter().map(str).collect::<R<Vec<_>>>()?;
        Ok(Func::raw("attrgetter", move |args| {
            let one = |path: &Str| path.split('.').try_fold(args.pos[0].clone(), |v, n| attr(&v, Sym::new(n)));
            match &names[..] {
                [n] => one(n),
                all => all.iter().map(one).collect::<R<Vec<_>>>().map(Val::tuple),
            }
        }))
    }

    pub fn methodcaller(mut args: Args) -> R {
        let name = Sym::new(&*str(&args.pos.remove(0))?);
        Ok(Func::raw("methodcaller", move |a| call_method(&a.pos[0], name, args.clone())))
    }

    pub fn index(args: Args) -> R {
        match &args.pos[0] {
            v @ (Val::Int(_) | Val::Big(_)) => Ok(v.clone()),
            v => index_of(v).map(Val::Int),
        }
    }

    macro_rules! two {
        ($($name:ident = $f:path;)*) => { $(pub fn $name(args: Args) -> R { $f(&args.pos[0], &args.pos[1]) })* };
    }
    two! { add = crate::add; sub = crate::sub; mul = crate::mul; truediv = crate::div; eq = crate::eq_v; lt = crate::lt_v; gt = crate::gt_v; le = crate::le_v; ge = crate::ge_v; ne = crate::ne_v; getitem = crate::getitem; }

    macro_rules! ops {
        ($($name:ident = $op:ident;)*) => { $(pub fn $name(args: Args) -> R { binary(Op::$op, &args.pos[0], &args.pos[1]) })* };
    }
    ops! { or_ = Or; and_ = And; xor = Xor; floordiv = FloorDiv; r#mod = Mod; pow = Pow; }

    pub fn neg(args: Args) -> R {
        crate::neg(&args.pos[0])
    }
    pub fn not_(args: Args) -> R {
        Ok(Val::Bool(!truthy(&args.pos[0])?))
    }
    pub fn contains(args: Args) -> R {
        Ok(Val::Bool(crate::contains(&args.pos[0], &args.pos[1])?))
    }

    native_module!("operator"; itemgetter, attrgetter, methodcaller, index, add, sub, mul, truediv, eq, ne, lt, gt, le, ge, getitem, or_, and_, xor, floordiv, r#mod, pow, neg, not_, contains);
}
