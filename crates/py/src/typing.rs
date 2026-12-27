//! `typing` and `collections.abc`: only what has an effect when code runs.

use crate::*;
use std::rc::Rc;

/// `list[int]`, `Mapping[str, Any]`, `Literal["a"]`
pub struct Alias {
    pub origin: Val,
    pub args: Tuple,
}

pub struct Union(pub Vec<Val>);

/// `Any`, `Literal`, `TypeVar("T")` and other names that only annotate.
pub struct Special(pub Str);

impl Native for Alias {
    fn class(&self) -> Rc<Class> {
        thread_class!("GenericAlias", "types")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        match name {
            S::__origin__ if is_annotated(self) => Ok(Some(self.args[0].clone())),
            S::__metadata__ if is_annotated(self) => Ok(Some(Val::tuple(self.args[1..].to_vec()))),
            S::__origin__ => Ok(Some(self.origin.clone())),
            S::__args__ => Ok(Some(Val::Tuple(self.args.clone()))),
            _ => lookup(&self.origin, name),
        }
    }
    fn call(&self, args: Args) -> R {
        call(&self.origin, args)
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        let Some(o) = other.as_native::<Alias>() else { return Ok(None) };
        Ok(Some(Val::Bool(
            eq(&self.origin, &o.origin)? && eq(&Val::Tuple(self.args.clone()), &Val::Tuple(o.args.clone()))?,
        )))
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(Some(hash_of(&self.origin)? ^ hash_of(&Val::Tuple(self.args.clone()))?))
    }
    fn getitem(&self, _: &Val) -> R {
        Ok(self.origin.clone())
    }
    fn repr(&self) -> R<String> {
        let args = self.args.iter().map(shown).collect::<R<Vec<_>>>()?;
        Ok(format!("{}[{}]", shown(&self.origin)?, args.join(", ")))
    }
}

fn shown(v: &Val) -> R<String> {
    match v {
        Val::Class(c) => Ok(c.full_name()),
        Val::Ellipsis => Ok("...".into()),
        v => repr(v).map(|s| s.to_string()),
    }
}

impl Native for Union {
    fn class(&self) -> Rc<Class> {
        thread_class!("UnionType", "types")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok((name == S::__args__).then(|| Val::tuple(self.0.clone())))
    }
    fn repr(&self) -> R<String> {
        Ok(self
            .0
            .iter()
            .map(|v| if v.is_none() { Ok("None".into()) } else { shown(v) })
            .collect::<R<Vec<_>>>()?
            .join(" | "))
    }
}

impl Native for Special {
    fn class(&self) -> Rc<Class> {
        // `Any` is a class.
        if &*self.0 == "Any" { cls(T::Type) } else { thread_class!("_SpecialForm", "typing") }
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok((name == S::__name__).then(|| Val::Str(self.0.clone())))
    }
    fn getitem(&self, key: &Val) -> R {
        let args = match key {
            Val::Tuple(t) => t.clone(),
            v => [v.clone()].into(),
        };
        match &*self.0 {
            "Optional" => Ok(Val::native(Union(vec![args[0].clone(), Val::None]))),
            "Union" => Ok(Val::native(Union(args.to_vec()))),
            "Final" | "ClassVar" => Ok(args[0].clone()),
            // `Annotated[Annotated[T, a], b]` is `Annotated[T, a, b]`.
            "Annotated" if args[0].as_native::<Alias>().is_some_and(is_annotated) => {
                let inner = args[0].as_native::<Alias>().map(|a| a.args.to_vec()).unwrap_or_default();
                let all: Vec<Val> = inner.into_iter().chain(args[1..].iter().cloned()).collect();
                Ok(Val::native(Alias { origin: special(&self.0), args: all.into() }))
            }
            _ => Ok(Val::native(Alias { origin: special(&self.0), args })),
        }
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        Ok(other.as_native::<Special>().map(|o| Val::Bool(o.0 == self.0)))
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(Some(self.0.hash()))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("typing.{}", &*self.0))
    }
}

/// Whether this is `Annotated[...]`, whose type is the first argument.
pub fn is_annotated(a: &Alias) -> bool {
    a.origin.as_native::<Special>().is_some_and(|s| &*s.0 == "Annotated")
}

pub fn annotated(t: Val, metadata: Val) -> Val {
    Val::native(Alias { origin: special("Annotated"), args: [t, metadata].into() })
}

/// The type inside `Annotated[...]`.
fn bare(v: Val) -> Val {
    match v.as_native::<Alias>() {
        Some(a) if is_annotated(a) => a.args[0].clone(),
        _ => v,
    }
}

pub fn special(name: &str) -> Val {
    Val::native(Special(Str::new(name)))
}

pub fn origin(v: &Val) -> Option<Val> {
    v.as_native::<Alias>().map(|a| a.origin.clone())
}

/// `C[key]` for a class.
pub fn subscript(v: &Val, key: &Val) -> R {
    if let Val::Class(c) = v
        && let Some(f) = c.find(S::__class_getitem__)
    {
        return call(&unwrap_static(&f), Args::from([v.clone(), key.clone()]));
    }
    let args = match key {
        Val::Tuple(t) => t.clone(),
        k => [k.clone()].into(),
    };
    Ok(Val::native(Alias { origin: v.clone(), args }))
}

/// `a | b` between types.
pub fn union(a: &Val, b: &Val) -> Option<Val> {
    let parts = |v: &Val| match v {
        Val::Class(_) | Val::None => Some(vec![v.clone()]),
        v if v.as_native::<Alias>().is_some() || v.as_native::<Special>().is_some() => Some(vec![v.clone()]),
        v => v.as_native::<Union>().map(|u| u.0.clone()),
    };
    if a.is_none() && b.is_none() || matches!((a, b), (Val::Str(_), _) | (_, Val::Str(_))) {
        return None;
    }
    let mut all = parts(a)?;
    all.extend(parts(b)?);
    Some(Val::native(Union(all)))
}

/// `isinstance(v, c)` where `c` is not a class.
pub fn instance_check(v: &Val, c: &Val) -> R<Option<bool>> {
    if let Some(u) = c.as_native::<Union>() {
        for c in &u.0 {
            if isinstance(v, c)? {
                return Ok(Some(true));
            }
        }
        return Ok(Some(false));
    }
    if let Some(a) = c.as_native::<Alias>() {
        return isinstance(v, if is_annotated(a) { &a.args[0] } else { &a.origin }).map(Some);
    }
    Ok(match c.as_native::<Special>().map(|s| &*s.0) {
        Some("Any") => Some(true),
        _ => None,
    })
}

const ABSTRACT: [&str; 27] = [
    "Mapping",
    "MutableMapping",
    "Sequence",
    "MutableSequence",
    "Iterable",
    "Iterator",
    "Callable",
    "Hashable",
    "Sized",
    "Container",
    "Collection",
    "Set",
    "MutableSet",
    "Generator",
    "Reversible",
    "ByteString",
    "Buffer",
    "KeysView",
    "ValuesView",
    "ItemsView",
    "MappingView",
    "Awaitable",
    "Coroutine",
    "AsyncIterator",
    "AsyncIterable",
    "AsyncGenerator",
    "Number",
];

thread_local! {
    static ABC: Vec<Rc<Class>> = ABSTRACT.iter().map(|n| Class::native(n, "collections.abc", vec![])).collect();
    static FORMS: [Rc<Class>; 5] = {
        let c = [("Protocol", "typing"), ("Generic", "typing"), ("NamedTuple", "typing"), ("TypedDict", "typing"), ("ABC", "abc")].map(|(n, m)| Class::native(n, m, vec![]));
        c[2].on_subclass.set(Some(collections::prepare_named));
        c[3].make.set(Some(|_, args| construct(T::Dict, args)));
        c
    };
}

pub fn abstract_class(name: &str) -> Option<Val> {
    let at = ABSTRACT.iter().position(|n| *n == name)?;
    ABC.with(|a| Some(Val::Class(a[at].clone())))
}

fn form(i: usize) -> Val {
    FORMS.with(|f| Val::Class(f[i].clone()))
}

thread_local! {
    /// Classes that `register` made count as subclasses of others.
    static REGISTERED: std::cell::RefCell<Vec<(Rc<Class>, Rc<Class>)>> = const { std::cell::RefCell::new(vec![]) };
}

/// `cls.register` of an abstract class.
pub fn register(base: &Rc<Class>) -> Val {
    let base = base.clone();
    Func::raw("register", move |args| {
        if let Some(Val::Class(c)) = args.pos.first() {
            REGISTERED.with(|r| r.borrow_mut().push((base.clone(), c.clone())));
        }
        Ok(args.pos[0].clone())
    })
}

/// Whether `v` has what an abstract class or a protocol asks for.
pub fn structural(v: &Val, c: &Rc<Class>) -> R<bool> {
    if REGISTERED.with(|r| !r.borrow().is_empty()) {
        let own = class_of(v);
        if REGISTERED.with(|r| r.borrow().iter().any(|(b, sub)| b.is_subclass(c) && own.is_subclass(sub))) {
            return Ok(true);
        }
    }
    if &*c.module == "collections.abc" {
        return Ok(has_shape(v, &c.name));
    }
    if &*c.module == "os" && &*c.name == "PathLike" {
        return has_attr(v, S::__fspath__);
    }
    // A protocol that was marked with `runtime_checkable`.
    if let Val::Tuple(names) = &*c.extra.borrow() {
        for n in names.iter() {
            if let Val::Str(n) = n
                && !has_attr(v, Sym::new(n))?
            {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

fn has_shape(v: &Val, name: &str) -> bool {
    let own = |n: Sym| match v {
        Val::Obj(o) => o.cls.find(n).is_some_and(|f| !f.is_none()),
        Val::Native(x) => x.class().find(n).is_some(),
        _ => false,
    };
    let view = v.as_native::<collections::View>();
    let mapping = is_a(v, T::Dict);
    let set = is_a(v, T::Set) || is_a(v, T::FrozenSet) || view.is_some_and(|w| w.is_set());
    let list = is_a(v, T::List) || is_a(v, T::ByteArray) || is_a(v, T::Deque);
    let sequence = list || [T::Tuple, T::Str, T::Bytes, T::Range, T::MemoryView].iter().any(|t| is_a(v, *t));
    let sized = mapping || set || sequence || view.is_some() || own(S::__len__);
    let iterator = matches!(v, Val::Iter(_)) || own(S::__next__) || matches!(v, Val::Native(n) if n.iterates());
    let iterable = mapping
        || set
        || sequence
        || view.is_some()
        || iterator
        || own(S::__iter__)
        || matches!(v, Val::Class(c) if c.on_enum());
    let contains = mapping || set || sequence || own(S::__contains__) || view.is_some_and(|w| w.part != Part::Values);
    match name {
        "Mapping" | "MutableMapping" => mapping,
        "Sequence" => sequence,
        "MutableSequence" => list,
        "Set" => set,
        "MutableSet" => is_a(v, T::Set),
        "Iterable" => iterable,
        "Iterator" => iterator,
        "Reversible" => mapping || sequence || own(S::__reversed__),
        "Callable" => callable(v),
        "Hashable" => hash_of(v).is_ok(),
        "Sized" => sized,
        "Container" => contains,
        "Collection" => sized && iterable && contains,
        "Generator" => type_id(v) == Some(T::Generator),
        "ByteString" => is_a(v, T::Bytes) || is_a(v, T::ByteArray),
        "Buffer" => [T::Bytes, T::ByteArray, T::MemoryView].iter().any(|t| is_a(v, *t)),
        "KeysView" => view.is_some_and(|w| w.part == Part::Keys),
        "ValuesView" => view.is_some_and(|w| w.part == Part::Values),
        "ItemsView" => view.is_some_and(|w| w.part == Part::Items),
        "Number" => [T::Int, T::Float].iter().any(|t| is_a(v, *t)),
        _ => false,
    }
}

pub fn cast(args: Args) -> R {
    Ok(args.pos[1].clone())
}

pub fn first(args: Args) -> R {
    Ok(args.pos[0].clone())
}

pub fn runtime_checkable(args: Args) -> R {
    let Val::Class(c) = &args.pos[0] else {
        return raise(T::TypeError, "@runtime_checkable can be only applied to protocol classes");
    };
    let mut names: Vec<Val> = vec![];
    for k in std::iter::once(c).chain(c.mro.iter()).filter(|k| !matches!(&*k.module, "builtins" | "typing")) {
        let own = k
            .order
            .borrow()
            .iter()
            .copied()
            .chain(k.annotations.borrow().iter().map(|a| a.name))
            .map(|n| n.name())
            .collect::<Vec<_>>();
        names.extend(
            own.into_iter()
                .filter(|n| !matches!(&**n, "__doc__" | "__module__" | "__slots__" | "__annotations__"))
                .map(Val::Str),
        );
    }
    *c.extra.borrow_mut() = Val::tuple(names);
    Ok(args.pos[0].clone())
}

pub fn get_origin(args: Args) -> R {
    let v = &args.pos[0];
    Ok(origin(v).or_else(|| v.as_native::<Union>().map(|_| special("Union"))).unwrap_or(Val::None))
}

pub fn get_args(args: Args) -> R {
    let v = &args.pos[0];
    Ok(match (v.as_native::<Alias>(), v.as_native::<Union>()) {
        (Some(a), _) => Val::Tuple(a.args.clone()),
        (_, Some(u)) => Val::tuple(u.0.clone()),
        _ => Val::tuple([]),
    })
}

/// The annotations of a class, evaluated.
pub fn get_type_hints(args: Args) -> R {
    let Val::Class(c) = &args.pos[0] else { return Ok(Val::dict(Dict::new())) };
    let mut d = Dict::new();
    for k in c.mro.iter().rev().chain([c]) {
        for a in k.annotations.borrow().iter() {
            d.insert(Val::Str(a.name.name()), bare((a.value)()?))?;
        }
    }
    Ok(Val::dict(d))
}

#[allow(non_snake_case)]
pub fn TypeVar(args: Args) -> R {
    Ok(special(&*str(&args.pos[0])?))
}

pub fn assert_never(args: Args) -> R {
    raise(T::AssertionError, format!("Expected code to be unreachable, but got: {}", &*repr(&args.pos[0])?))
}

pub fn overload(_: Args) -> R {
    Ok(Val::None)
}

fn find(name: Sym) -> Option<Val> {
    let n = name.name();
    Some(match &*n {
        "Protocol" => form(0),
        "Generic" => form(1),
        "NamedTuple" => form(2),
        "TypedDict" => form(3),
        "TYPE_CHECKING" => Val::Bool(false),
        "List" => tval(T::List),
        "Dict" => tval(T::Dict),
        "Tuple" => tval(T::Tuple),
        "FrozenSet" => tval(T::FrozenSet),
        "Type" => tval(T::Type),
        "Text" => tval(T::Str),
        "DefaultDict" => tval(T::DefaultDict),
        "OrderedDict" => tval(T::OrderedDict),
        "Deque" => tval(T::Deque),
        "Counter" => tval(T::Counter),
        "AbstractSet" => abstract_class("Set")?,
        "SupportsIndex" | "SupportsInt" | "SupportsFloat" => abstract_class("Number")?,
        "Set" => tval(T::Set),
        n => abstract_class(n).unwrap_or_else(|| special(n)),
    })
}

native_module!("typing"; cast, runtime_checkable, get_origin, get_args, get_type_hints, TypeVar, assert_never, overload, first as final_, first as r#final, first as no_type_check, first as override_ => find);

pub mod abc {
    use crate::*;

    #[allow(non_snake_case)]
    pub fn ABC() -> Val {
        super::form(4)
    }

    pub use super::first as abstractmethod;

    native_module!("abc"; abstractmethod; ABC = ABC(), ABCMeta = tval(T::Type));
}

pub mod collections_abc {
    use crate::*;

    fn find(name: Sym) -> Option<Val> {
        super::abstract_class(&name.name())
    }

    native_module!("collections.abc";  => find);
}
