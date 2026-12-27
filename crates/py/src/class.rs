//! Classes: the builtin ones and those that modules define.

use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub type Make = fn(&Rc<Class>, Args) -> R;
pub type Subclass = fn(&Rc<Class>, &mut Namespace) -> R<()>;

pub struct Class {
    pub name: Str,
    pub qualname: Str,
    pub module: Str,
    pub bases: Vec<Rc<Class>>,
    /// Without the class itself.
    pub mro: Vec<Rc<Class>>,
    pub attrs: RefCell<SymMap<Val>>,
    /// The names of `attrs` in the order of definition.
    pub order: RefCell<Vec<Sym>>,
    found: RefCell<SymMap<Option<Val>>>,
    found_at: Cell<u64>,
    /// Which slot of an instance holds an attribute.
    pub layout: RefCell<SymMap<usize>>,
    pub names: RefCell<Vec<Sym>>,
    /// Which builtin type this is.
    pub builtin: Option<T>,
    /// Which builtin type instances wrap a value of.
    pub payload: Cell<Option<T>>,
    /// Creates instances, for dataclasses, enums and the like.
    pub make: Cell<Option<Make>>,
    /// Runs for every class that derives from this one.
    pub on_subclass: Cell<Option<Subclass>>,
    pub fields: RefCell<Option<Rc<dataclass::Fields>>>,
    pub annotations: RefCell<Vec<Annotation>>,
    /// What a library written in Rust keeps with the class.
    pub extra: RefCell<Val>,
    pub custom_getattr: Cell<bool>,
    pub custom_setattr: Cell<bool>,
    pub custom_new: Cell<bool>,
    pub is_enum: Cell<bool>,
    /// `@dataclass` was applied to this very class.
    pub is_dataclass: Cell<bool>,
}

/// An annotated name of a class body.
#[derive(Clone)]
pub struct Annotation {
    pub name: Sym,
    pub text: &'static str,
    pub value: fn() -> R,
}

/// The body of a class while it runs, and the arguments after the bases.
#[derive(Default)]
pub struct Namespace {
    pub attrs: Vec<(Sym, Val)>,
    pub annotations: Vec<Annotation>,
    pub keywords: Vec<(Sym, Val)>,
}

impl Namespace {
    pub fn set(&mut self, name: Sym, value: Val) {
        match self.attrs.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = value,
            None => self.attrs.push((name, value)),
        }
    }

    pub fn get(&self, name: Sym) -> Option<Val> {
        self.attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone())
    }

    pub fn remove(&mut self, name: Sym) -> Option<Val> {
        let at = self.attrs.iter().position(|(n, _)| *n == name)?;
        Some(self.attrs.remove(at).1)
    }

    pub fn annotate(&mut self, name: Sym, text: &'static str, value: fn() -> R) {
        self.annotations.push(Annotation { name, text, value });
    }

    pub fn keyword(&self, name: Sym) -> Option<Val> {
        self.keywords.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone())
    }
}

thread_local! {
    /// Changes whenever an attribute of a class does, which makes every
    /// remembered lookup stale.
    static EPOCH: Cell<u64> = const { Cell::new(1) };
}

impl Class {
    fn build(name: Str, qualname: Str, module: Str, bases: Vec<Rc<Class>>, builtin: Option<T>) -> R<Class> {
        let mro = linearize(&name, &bases)?;
        let payload = mro.iter().find_map(|c| c.builtin.filter(|t| *t != T::Object).or(c.payload.get()));
        let any = |f: fn(&Class) -> bool| mro.iter().any(|c| f(c));
        let (getattr, setattr, new) =
            (any(|c| c.custom_getattr.get()), any(|c| c.custom_setattr.get()), any(|c| c.custom_new.get()));
        let is_enum = any(|c| c.is_enum.get());
        // Layouts only grow, so a class can start from that of its first base.
        let (layout, names) = match bases.first() {
            Some(b) => (b.layout.borrow().clone(), b.names.borrow().clone()),
            None => Default::default(),
        };
        let fields = RefCell::new(mro.iter().find_map(|c| c.fields.borrow().clone()));
        Ok(Class {
            make: Cell::new(mro.iter().find_map(|c| c.make.get())),
            on_subclass: Cell::new(None),
            name,
            qualname,
            module,
            bases,
            mro,
            attrs: Default::default(),
            order: Default::default(),
            found: Default::default(),
            found_at: Cell::new(0),
            layout: RefCell::new(layout),
            names: RefCell::new(names),
            builtin,
            payload: Cell::new(payload),
            fields,
            annotations: Default::default(),
            extra: RefCell::new(Val::None),
            custom_getattr: Cell::new(getattr),
            custom_setattr: Cell::new(setattr),
            custom_new: Cell::new(new),
            is_enum: Cell::new(is_enum),
            is_dataclass: Cell::new(false),
        })
    }

    /// A class of the runtime, with `object` as its base if none is given.
    pub fn native(name: &str, module: &str, bases: Vec<Rc<Class>>) -> Rc<Class> {
        let bases = if bases.is_empty() { vec![cls(T::Object)] } else { bases };
        let built = Class::build(Str::new(name), Str::new(name), Str::new(module), bases, None);
        Rc::new(built.unwrap_or_else(|e| panic!("class {name}: {e}")))
    }

    pub fn set(&self, name: Sym, value: Val) {
        if name == S::__getattr__ {
            self.custom_getattr.set(true);
        } else if name == S::__setattr__ {
            self.custom_setattr.set(true);
        } else if name == S::__new__ {
            self.custom_new.set(true);
        }
        if self.attrs.borrow_mut().insert(name, value).is_none() {
            self.order.borrow_mut().push(name);
        }
        EPOCH.with(|e| e.set(e.get() + 1));
    }

    pub fn unset(&self, name: Sym) {
        self.attrs.borrow_mut().remove(&name);
        self.order.borrow_mut().retain(|n| *n != name);
        EPOCH.with(|e| e.set(e.get() + 1));
    }

    /// Whether this is an enum with members.
    pub fn on_enum(&self) -> bool {
        self.is_enum.get()
    }

    pub fn own(&self, name: Sym) -> Option<Val> {
        self.attrs.borrow().get(&name).cloned()
    }

    /// An attribute of the class or of one it derives from.
    pub fn find(&self, name: Sym) -> Option<Val> {
        let now = EPOCH.with(Cell::get);
        if self.found_at.get() != now {
            self.found.borrow_mut().clear();
            self.found_at.set(now);
        }
        if let Some(v) = self.found.borrow().get(&name) {
            return v.clone();
        }
        let v = self.own(name).or_else(|| self.mro.iter().find_map(|c| c.own(name)));
        self.found.borrow_mut().insert(name, v.clone());
        v
    }

    pub fn is_subclass(&self, other: &Class) -> bool {
        std::ptr::eq(self, other) || self.mro.iter().any(|c| std::ptr::eq(&**c, other))
    }

    pub fn derives(&self, t: T) -> bool {
        self.builtin == Some(t) || self.mro.iter().any(|c| c.builtin == Some(t))
    }

    pub fn slot(&self, name: Sym) -> Option<usize> {
        self.layout.borrow().get(&name).copied()
    }

    pub fn slot_or_new(&self, name: Sym) -> usize {
        if let Some(i) = self.slot(name) {
            return i;
        }
        let mut names = self.names.borrow_mut();
        let at = names.len();
        names.push(name);
        self.layout.borrow_mut().insert(name, at);
        at
    }

    pub fn full_name(&self) -> String {
        if matches!(&*self.module, "builtins" | "") {
            self.qualname.to_string()
        } else {
            format!("{}.{}", &*self.module, &*self.qualname)
        }
    }
}

/// The C3 order of the classes that a class derives from.
fn linearize(name: &str, bases: &[Rc<Class>]) -> R<Vec<Rc<Class>>> {
    if let [only] = bases {
        return Ok(std::iter::once(only.clone()).chain(only.mro.iter().cloned()).collect());
    }
    let mut lists: Vec<Vec<Rc<Class>>> =
        bases.iter().map(|b| std::iter::once(b.clone()).chain(b.mro.iter().cloned()).rev().collect()).collect();
    lists.push(bases.iter().rev().cloned().collect());
    let mut out = vec![];
    loop {
        lists.retain(|l| !l.is_empty());
        if lists.is_empty() {
            return Ok(out);
        }
        let next = lists
            .iter()
            .filter_map(|l| l.last())
            .find(|c| !lists.iter().any(|l| l[..l.len() - 1].iter().any(|x| Rc::ptr_eq(x, c))));
        let Some(next) = next.cloned() else {
            return raise(T::TypeError, format!("Cannot create a consistent method resolution order (MRO) for {name}"));
        };
        for l in &mut lists {
            if l.last().is_some_and(|c| Rc::ptr_eq(c, &next)) {
                l.pop();
            }
        }
        out.push(next);
    }
}

/// The `class` statement.
pub fn build_class(
    name: &'static str,
    qualname: &'static str,
    module: &'static str,
    bases: Vec<Val>,
    mut ns: Namespace,
) -> R {
    let mut parents = vec![];
    for b in bases {
        match b {
            Val::Class(c) => parents.push(c),
            // `Generic[T]`, `Mapping[str, int]`: the parameters mean nothing here.
            v => match typing::origin(&v) {
                Some(Val::Class(c)) => parents.push(c),
                _ => return raise(T::TypeError, format!("{name}: a base is not a class but {}", repr(&v)?)),
            },
        }
    }
    parents.dedup_by(|a, b| Rc::ptr_eq(a, b));
    let object = cls(T::Object);
    if parents.len() > 1 {
        parents.retain(|c| !Rc::ptr_eq(c, &object));
    }
    if parents.is_empty() {
        parents.push(object);
    }
    let class = Rc::new(Class::build(Str::new(name), Str::new(qualname), Str::new(module), parents, None)?);
    *class.annotations.borrow_mut() = ns.annotations.clone();
    let hook = class.mro.iter().find_map(|c| c.on_subclass.get());
    if let Some(hook) = hook {
        hook(&class, &mut ns)?;
    }
    if ns.get(S::__init__).is_some() || ns.get(S::__new__).is_some() {
        class.make.set(class.make.get().filter(|_| class.on_enum()));
    }
    let has_eq = ns.get(S::__eq__).is_some() && ns.get(S::__hash__).is_none();
    let set_name: Vec<_> =
        ns.attrs.iter().filter(|(_, v)| matches!(v, Val::Obj(_) | Val::Native(_))).cloned().collect();
    for (n, v) in ns.attrs {
        class.set(n, v);
    }
    if has_eq {
        class.set(S::__hash__, Val::None);
    }
    for (n, v) in set_name {
        if let Some(c) = v.as_native::<functools::CachedProperty>() {
            c.name.set(Some(n));
        } else if let Val::Obj(o) = &v
            && o.cls.find(S::__set_name__).is_some()
        {
            call_method(&v, S::__set_name__, Args::from([Val::Class(class.clone()), Val::Str(n.name())]))?;
        }
    }
    let value = Val::Class(class.clone());
    if let Some(init) = class.mro.iter().find_map(|c| c.own(S::__init_subclass__)) {
        let mut args = Args::from([value.clone()]);
        args.kw = ns.keywords.into();
        call(&unwrap_static(&init), args)?;
    }
    Ok(value)
}

/// The function inside a `staticmethod` or `classmethod`.
pub fn unwrap_static(v: &Val) -> Val {
    match v.as_native::<functools::Wrapped>() {
        Some(w) => w.function.clone(),
        None => v.clone(),
    }
}

macro_rules! types {
    ($($name:ident $(= $shown:literal)? $(in $module:literal)? : $base:ident,)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum T { Object, $($name),* }
        const COUNT: usize = [stringify!(Object), $(stringify!($name)),*].len();
        fn builtins() -> [Rc<Class>; COUNT] {
            let object = Rc::new(Class {
                name: Str::new("object"), qualname: Str::new("object"), module: Str::new("builtins"),
                bases: vec![], mro: vec![], attrs: Default::default(), order: Default::default(),
                found: Default::default(), found_at: Cell::new(0), layout: Default::default(),
                names: Default::default(), builtin: Some(T::Object), payload: Cell::new(None), make: Cell::new(None),
                on_subclass: Cell::new(None), fields: Default::default(), annotations: Default::default(),
                extra: RefCell::new(Val::None), custom_getattr: Cell::new(false),
                custom_setattr: Cell::new(false), custom_new: Cell::new(false),
                is_enum: Cell::new(false), is_dataclass: Cell::new(false),
            });
            let mut all = vec![object];
            $({
                #[allow(unused_mut, unused_assignments)]
                let mut name = stringify!($name);
                $(name = $shown;)?
                #[allow(unused_mut, unused_assignments)]
                let mut module = "builtins";
                $(module = $module;)?
                let base = all[T::$base as usize].clone();
                let class = Class::build(Str::new(name), Str::new(name), Str::new(module), vec![base], Some(T::$name));
                all.push(Rc::new(class.unwrap_or_else(|_| panic!("class {name}"))));
            })*
            all.try_into().unwrap_or_else(|_| panic!("every type is there once"))
        }
    };
}

// Bases come before the types that derive from them.
types! {
    Type = "type": Object,
    NoneType: Object,
    Int = "int": Object,
    Bool = "bool": Int,
    Float = "float": Object,
    Str = "str": Object,
    Bytes = "bytes": Object,
    ByteArray = "bytearray": Object,
    MemoryView = "memoryview": Object,
    Tuple = "tuple": Object,
    List = "list": Object,
    Dict = "dict": Object,
    OrderedDict in "collections": Dict,
    DefaultDict = "defaultdict" in "collections": Dict,
    Counter in "collections": Dict,
    Deque = "deque" in "collections": Object,
    Set = "set": Object,
    FrozenSet = "frozenset": Object,
    Range = "range": Object,
    Complex = "complex": Object,
    Slice = "slice": Object,
    Function = "function": Object,
    BuiltinFunction = "builtin_function_or_method": Object,
    MethodType = "method": Object,
    Module = "module": Object,
    Generator = "generator": Object,
    Iterator = "iterator": Object,
    EllipsisType = "ellipsis": Object,
    NotImplementedType: Object,
    Property = "property": Object,
    StaticMethod = "staticmethod": Object,
    ClassMethod = "classmethod": Object,
    Super = "super": Object,
    BaseException: Object,
    Exception: BaseException,
    GeneratorExit: BaseException,
    KeyboardInterrupt: BaseException,
    SystemExit: BaseException,
    CancelledError in "asyncio.exceptions": BaseException,
    ArithmeticError: Exception,
    OverflowError: ArithmeticError,
    ZeroDivisionError: ArithmeticError,
    FloatingPointError: ArithmeticError,
    InvalidOperation in "decimal": ArithmeticError,
    AssertionError: Exception,
    AttributeError: Exception,
    FrozenInstanceError in "dataclasses": AttributeError,
    BufferError: Exception,
    EOFError: Exception,
    ImportError: Exception,
    ModuleNotFoundError: ImportError,
    LookupError: Exception,
    IndexError: LookupError,
    KeyError: LookupError,
    MemoryError: Exception,
    NameError: Exception,
    UnboundLocalError: NameError,
    OSError: Exception,
    ConnectionError: OSError,
    BrokenPipeError: ConnectionError,
    ConnectionRefusedError: ConnectionError,
    ConnectionResetError: ConnectionError,
    FileExistsError: OSError,
    FileNotFoundError: OSError,
    IsADirectoryError: OSError,
    NotADirectoryError: OSError,
    PermissionError: OSError,
    TimeoutError: OSError,
    RuntimeError: Exception,
    NotImplementedError: RuntimeError,
    RecursionError: RuntimeError,
    StopIteration: Exception,
    StopAsyncIteration: Exception,
    SyntaxError: Exception,
    ParseError in "xml.etree.ElementTree": SyntaxError,
    SystemError: Exception,
    StructError = "error" in "struct": Exception,
    CsvError = "Error" in "_csv": Exception,
    ZlibError = "error" in "zlib": Exception,
    TypeError: Exception,
    ValueError: Exception,
    BinasciiError = "Error" in "binascii": ValueError,
    JsonDecodeError = "JSONDecodeError" in "json.decoder": ValueError,
    BrokenProcessPool in "concurrent.futures.process": RuntimeError,
    ReError = "error" in "re": Exception,
    StatisticsError in "statistics": ValueError,
    UnicodeError: ValueError,
    UnicodeDecodeError: UnicodeError,
    UnicodeEncodeError: UnicodeError,
    Warning: Exception,
    UserWarning: Warning,
    RuntimeWarning: Warning,
    DeprecationWarning: Warning,
}

thread_local! {
    static BUILTINS: [Rc<Class>; COUNT] = builtins();
}

/// The class of a builtin type.
#[inline]
pub fn cls(t: T) -> Rc<Class> {
    BUILTINS.with(|b| b[t as usize].clone())
}

pub fn tval(t: T) -> Val {
    Val::Class(cls(t))
}

pub fn type_id(v: &Val) -> Option<T> {
    Some(match v {
        Val::None => T::NoneType,
        Val::Bool(_) => T::Bool,
        Val::Int(_) | Val::Big(_) => T::Int,
        Val::Float(_) => T::Float,
        Val::Str(_) => T::Str,
        Val::Bytes(_) => T::Bytes,
        Val::ByteArray(_) => T::ByteArray,
        Val::Tuple(_) => T::Tuple,
        Val::List(_) => T::List,
        Val::Dict(d) => match d.kind {
            DictKind::Plain => T::Dict,
            DictKind::Ordered => T::OrderedDict,
            DictKind::Counter => T::Counter,
            DictKind::Default(_) => T::DefaultDict,
        },
        Val::Set(_) => T::Set,
        Val::FrozenSet(_) => T::FrozenSet,
        Val::Range(_) => T::Range,
        Val::Slice(_) => T::Slice,
        Val::Class(_) => T::Type,
        Val::Func(f) => {
            if f.is_builtin() {
                T::BuiltinFunction
            } else {
                T::Function
            }
        }
        Val::Method(_) => T::MethodType,
        Val::Iter(i) => {
            if i.try_borrow().is_ok_and(|i| !matches!(*i, It::Gen(_))) {
                T::Iterator
            } else {
                T::Generator
            }
        }
        Val::Module(_) => T::Module,
        Val::Ellipsis => T::EllipsisType,
        Val::NotImplemented => T::NotImplementedType,
        Val::Obj(_) | Val::Native(_) => return None,
        Val::Unbound => T::NoneType,
    })
}

/// `type(v)`
pub fn class_of(v: &Val) -> Rc<Class> {
    match v {
        Val::Obj(o) => o.cls.clone(),
        Val::Native(n) => n.class(),
        v => cls(type_id(v).unwrap_or(T::Object)),
    }
}

pub fn type_name(v: &Val) -> String {
    class_of(v).name.to_string()
}

/// `isinstance(v, t)` for a builtin type.
#[inline]
pub fn is_a(v: &Val, t: T) -> bool {
    match (v, t) {
        (Val::Obj(o), t) => o.cls.derives(t) || o.cls.payload.get() == Some(t),
        (Val::Native(n), t) => n.class().derives(t),
        (_, T::Object) => true,
        (v, t) => match type_id(v) {
            Some(own) => own == t || (t == T::Int && own == T::Bool) || (t == T::Dict && matches!(v, Val::Dict(_))),
            None => false,
        },
    }
}

/// `isinstance(v, c)`
pub fn isinstance(v: &Val, c: &Val) -> R<bool> {
    match c {
        Val::Class(c) => Ok(match c.builtin {
            Some(t) => is_a(v, t),
            None => match v {
                Val::Obj(o) => o.cls.is_subclass(c) || typing::structural(v, c)?,
                Val::Native(n) => n.class().is_subclass(c) || typing::structural(v, c)?,
                _ => typing::structural(v, c)?,
            },
        }),
        Val::Tuple(all) => {
            for c in all.iter() {
                if isinstance(v, c)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Val::None => Ok(v.is_none()),
        c => match typing::instance_check(v, c)? {
            Some(b) => Ok(b),
            None => raise(T::TypeError, "isinstance() arg 2 must be a type, a tuple of types, or a union"),
        },
    }
}

pub fn issubclass(a: &Val, b: &Val) -> R<bool> {
    match (a, b) {
        (Val::Class(a), Val::Class(b)) => Ok(a.is_subclass(b)),
        (Val::Class(_), Val::Tuple(all)) => {
            for b in all.iter() {
                if issubclass(a, b)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        (Val::Class(_), _) => raise(T::TypeError, "issubclass() arg 2 must be a class, a tuple of classes, or a union"),
        _ => raise(T::TypeError, "issubclass() arg 1 must be a class"),
    }
}

/// What pydantic keeps in an instance beside the attributes.
const HIDDEN: [Sym; 2] = [S::__pydantic_fields_set__, S::__pydantic_extra__];

/// An instance without any attribute.
pub fn blank(class: &Rc<Class>, base: Val) -> Rc<Obj> {
    Rc::new(Obj {
        cls: class.clone(),
        slots: RefCell::new(Vec::with_capacity(class.names.borrow().len())),
        base: RefCell::new(base),
        id: next_id(),
    })
}

impl Obj {
    #[inline]
    pub fn get(&self, name: Sym) -> Option<Val> {
        let at = self.cls.slot(name)?;
        match self.slots.borrow().get(at) {
            None | Some(Val::Unbound) => None,
            Some(v) => Some(v.clone()),
        }
    }

    pub fn set(&self, name: Sym, value: Val) {
        let at = self.cls.slot_or_new(name);
        let mut slots = self.slots.borrow_mut();
        if slots.len() <= at {
            slots.resize(at + 1, Val::Unbound);
        }
        let old = std::mem::replace(&mut slots[at], value);
        drop(slots);
        drop(old);
    }

    /// The attributes that are set, in the order of the class.
    pub fn items(&self) -> Vec<(Sym, Val)> {
        let (names, slots) = (self.cls.names.borrow(), self.slots.borrow());
        names
            .iter()
            .zip(slots.iter())
            .filter(|(n, v)| !matches!(v, Val::Unbound) && !HIDDEN.contains(n))
            .map(|(n, v)| (*n, v.clone()))
            .collect()
    }
}

/// `C(...)`
pub fn instantiate(class: &Rc<Class>, args: Args) -> R {
    if let Some(make) = class.make.get() {
        return make(class, args);
    }
    if let Some(t) = class.builtin {
        return construct(t, args);
    }
    instantiate_plain(class, args)
}

/// Creates an instance through `__new__` and `__init__`.
pub fn instantiate_plain(class: &Rc<Class>, args: Args) -> R {
    let object = if class.custom_new.get()
        && let Some(new) = class.find(S::__new__)
    {
        let mut all = args.clone();
        all.pos.insert(0, Val::Class(class.clone()));
        let made = call(&unwrap_static(&new), all)?;
        if !isinstance(&made, &Val::Class(class.clone()))? {
            return Ok(made);
        }
        made
    } else {
        Val::Obj(blank(class, new_payload(class, &args)?))
    };
    match class.find(S::__init__) {
        Some(init) => {
            let mut all = args;
            all.pos.insert(0, object.clone());
            call(&init, all)?;
        }
        None if class.fields.borrow().is_some() => dataclass::init(&object, args)?,
        None => {
            if class.payload.get().is_none() && !class.custom_new.get() && !args.is_empty() {
                return raise(T::TypeError, format!("{}() takes no arguments", &*class.name));
            }
            base_init(&object, args)?;
        }
    }
    Ok(object)
}

fn new_payload(class: &Rc<Class>, args: &Args) -> R {
    Ok(match class.payload.get() {
        None => Val::None,
        // Immutable values are complete once `__new__` returns.
        Some(t @ (T::Int | T::Float | T::Str | T::Bytes | T::Tuple | T::FrozenSet)) => {
            let own_init = class.find(S::__init__).is_some();
            let args = if own_init {
                Args { pos: args.pos.iter().take(1).cloned().collect(), kw: Default::default() }
            } else {
                args.clone()
            };
            construct(t, args)?
        }
        Some(t) if cls(t).derives(T::BaseException) => Val::tuple(args.pos.to_vec()),
        Some(t) => construct(t, Args::default())?,
    })
}

/// `object.__new__(cls)` and those of other builtin types.
pub fn new_object(class: &Val, args: Args) -> R {
    let Val::Class(c) = class else { return raise(T::TypeError, "object.__new__(X): X is not a type object") };
    Ok(Val::Obj(blank(c, new_payload(c, &args)?)))
}

/// `super().__init__(...)` when only a builtin type is left.
pub fn base_init(object: &Val, args: Args) -> R<()> {
    let Val::Obj(o) = object else { return Ok(()) };
    let Some(t) = o.cls.payload.get() else { return Ok(()) };
    match t {
        T::Int | T::Float | T::Str | T::Bytes | T::Tuple | T::FrozenSet => {}
        t if cls(t).derives(T::BaseException) => {
            errors::fill(o, t, &args)?;
            *o.base.borrow_mut() = Val::tuple(args.pos.to_vec());
        }
        T::Dict | T::OrderedDict => {
            let base = o.base.borrow().clone();
            call_method(&base, S::update, args)?;
        }
        t => {
            let made = construct(t, args)?;
            *o.base.borrow_mut() = made;
        }
    }
    Ok(())
}
