//! `checks.language`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.language";
fn __part0() -> R<()> {
    __set(0, Val::Int(3i64));
    __set(1, {
        let mut d1_ = p::Dict::with_capacity(3);
        d1_.insert(__k(0), Val::Int(1i64))?;
        d1_.insert(__k(1), Val::list(vec![Val::Int(1i64), Val::Int(2i64)]))?;
        d1_.insert(__k(2), Val::None)?;
        Val::dict(d1_)
    });
    __set(2, Val::Int(0i64));
    __set(18, p::mul(&__g(0)?, 2i64)?);
    __set(
        3,
        p::itertools::contextlib::contextmanager(Args::from([p::Func::plain(
            &managed_54__D,
            managed_54__v,
            vec![Val::Unbound, Val::Bool(false)],
        )]))?,
    );
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Manager___init___60__D, Manager___init___60__v, vec![]));
        ns.set(S::__enter__, p::Func::plain(&Manager___enter___62__D, Manager___enter___62__v, vec![]));
        ns.set(S::__exit__, p::Func::plain(&Manager___exit___63__D, Manager___exit___63__v, vec![]));
        let made = p::build_class("Manager", "Manager", __NAME, vec![], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::registry, "ClassVar[list]", p::no_annotation);
        ns.set(S::registry, Val::list(vec![]));
        ns.set(S::size, Val::Int(1i64));
        ns.set(
            S::__init_subclass__,
            p::Func::plain(
                &Base___init_subclass___64__D,
                Base___init_subclass___64__v,
                vec![Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        ns.set(S::__init__, p::Func::plain(&Base___init___66__D, Base___init___66__v, vec![]));
        ns.set(S::double, p::Func::plain(&Base_double_68__D, Base_double_68__v, vec![]));
        ns.set(
            S::half,
            p::functools::property(Args::from([p::Func::plain(&Base_half_69__D, Base_half_69__v, vec![])]))?,
        );
        ns.set(
            S::half,
            p::call1(
                &p::attr(&p::bound_in(&ns, S::half)?, S::setter)?,
                p::Func::plain(&Base_half_70__D, Base_half_70__v, vec![]),
            )?,
        );
        ns.set(
            S::make,
            p::functools::classmethod(Args::from([p::Func::plain(&Base_make_72__D, Base_make_72__v, vec![])]))?,
        );
        ns.set(
            S::helper,
            p::functools::staticmethod(Args::from([p::Func::plain(&Base_helper_73__D, Base_helper_73__v, vec![])]))?,
        );
        ns.set(S::__repr__, p::Func::plain(&Base___repr___74__D, Base___repr___74__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Base___eq___76__D, Base___eq___76__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&Base___lt___78__D, Base___lt___78__v, vec![]));
        let made = p::build_class("Base", "Base", __NAME, vec![], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.keywords.push((S::tag, __k(25)));
        ns.set(S::size, Val::Int(10i64));
        ns.set(S::__slots__, __k(26));
        ns.set(S::__init__, p::Func::plain(&Child___init___79__D, Child___init___79__v, vec![]));
        ns.set(S::double, p::Func::plain(&Child_double_81__D, Child_double_81__v, vec![]));
        ns.set(
            S::slow,
            p::functools::cached_property(Args::from([p::Func::plain(&Child_slow_82__D, Child_slow_82__v, vec![])]))?,
        );
        ns.set(S::__getattr__, p::Func::plain(&Child___getattr___84__D, Child___getattr___84__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&Child___len___85__D, Child___len___85__v, vec![]));
        ns.set(S::__contains__, p::Func::plain(&Child___contains___86__D, Child___contains___86__v, vec![]));
        ns.set(S::__getitem__, p::Func::plain(&Child___getitem___87__D, Child___getitem___87__v, vec![]));
        let made = p::build_class("Child", "Child", __NAME, vec![__g(5)?], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::x, "float", p::no_annotation);
        ns.annotate(S::y, "float", p::no_annotation);
        ns.set(S::y, Val::Float(0.0f64));
        ns.annotate(S::tags, "tuple[str, ...]", p::no_annotation);
        ns.set(S::tags, __k(29));
        ns.set(S::moved, p::Func::plain(&Point_moved_88__D, Point_moved_88__v, vec![]));
        let made = p::build_class("Point", "Point", __NAME, vec![], ns)?;
        made
    });
    __set(
        7,
        p::call1(
            &p::dataclass::dataclass(Args::default().with(S::frozen, Val::Bool(true)).with(S::slots, Val::Bool(true)))?,
            __g(7)?,
        )?,
    );
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::rank, "int", p::no_annotation);
        ns.annotate(S::name, "str", p::no_annotation);
        ns.set(S::name, p::dataclass::field(Args::default().with(S::compare, Val::Bool(false)))?);
        ns.annotate(S::parts, "list[Point]", p::no_annotation);
        ns.set(
            S::parts,
            p::dataclass::field(Args::default().with(S::default_factory, __k(30)).with(S::repr, Val::Bool(false)))?,
        );
        ns.annotate(S::total, "int", p::no_annotation);
        ns.set(
            S::total,
            p::dataclass::field(Args::default().with(S::init, Val::Bool(false)).with(S::default, Val::Int(0i64)))?,
        );
        ns.set(S::__post_init__, p::Func::plain(&Item___post_init___89__D, Item___post_init___89__v, vec![]));
        let made = p::build_class("Item", "Item", __NAME, vec![], ns)?;
        made
    });
    __set(8, p::call1(&p::dataclass::dataclass(Args::default().with(S::order, Val::Bool(true)))?, __g(8)?)?);
    __set(9, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::extra, "dict", p::no_annotation);
        ns.set(
            S::extra,
            p::dataclass::field(Args::default().with(S::default_factory, __k(31)).with(S::kw_only, Val::Bool(true)))?,
        );
        let made = p::build_class("Special", "Special", __NAME, vec![__g(8)?], ns)?;
        made
    });
    __set(9, p::dataclass::dataclass(Args::from([__g(9)?]))?);
    __set(10, {
        let mut ns = p::Namespace::default();
        ns.set(S::RED, __k(34));
        ns.set(S::GREEN, __k(35));
        ns.set(S::ALSO_RED, __k(34));
        ns.set(
            S::upper,
            p::functools::property(Args::from([p::Func::plain(&Color_upper_91__D, Color_upper_91__v, vec![])]))?,
        );
        let made = p::build_class("Color", "Color", __NAME, vec![__k(33)], ns)?;
        made
    });
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::TEXT, __k(37));
        ns.set(S::IMAGE, __k(38));
        let made = p::build_class("Kind", "Kind", __NAME, vec![__k(36), __k(33)], ns)?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::LOW, Val::Int(1i64));
        ns.set(S::HIGH, Val::Int(2i64));
        let made = p::build_class("Level", "Level", __NAME, vec![__k(39)], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::left, "int", p::no_annotation);
        ns.annotate(S::right, "str", p::no_annotation);
        ns.set(S::right, __k(41));
        ns.set(S::swapped, p::Func::plain(&Pair_swapped_92__D, Pair_swapped_92__v, vec![]));
        let made = p::build_class("Pair", "Pair", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(14, p::collections::namedtuple(Args::from([__k(42), __k(43)]))?);
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Fail___init___93__D, Fail___init___93__v, vec![]));
        let made = p::build_class("Fail", "Fail", __NAME, vec![__k(44)], ns)?;
        made
    });
    __set(
        16,
        p::call1(
            &p::functools::lru_cache(Args::default().with(S::maxsize, Val::None))?,
            p::Func::plain(&fib_95__D, fib_95__v, vec![]),
        )?,
    );
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1])
}
#[inline]
fn __g(i: usize) -> R {
    p::global(&__G, i, __init, __SLOTS)
}
#[inline]
fn __set(i: usize, v: Val) {
    p::set_global(&__G, i, v)
}
pub fn __default(name: &str) -> R {
    p::global_named(&__G, name, __init, __SLOTS)
}
pub fn g__LIMIT() -> R {
    __g(0)
}
pub fn g__TABLE() -> R {
    __g(1)
}
pub fn g___count() -> R {
    __g(2)
}
pub fn g__managed() -> R {
    __g(3)
}
pub fn g__Manager() -> R {
    __g(4)
}
pub fn g__Base() -> R {
    __g(5)
}
pub fn g__Child() -> R {
    __g(6)
}
pub fn g__Point() -> R {
    __g(7)
}
pub fn g__Item() -> R {
    __g(8)
}
pub fn g__Special() -> R {
    __g(9)
}
pub fn g__Color() -> R {
    __g(10)
}
pub fn g__Kind() -> R {
    __g(11)
}
pub fn g__Level() -> R {
    __g(12)
}
pub fn g__Pair() -> R {
    __g(13)
}
pub fn g__Triple() -> R {
    __g(14)
}
pub fn g__Fail() -> R {
    __g(15)
}
pub fn g__fib() -> R {
    __g(16)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "annotations" => __k(76),
        "enum" => p::enums::module(),
        "functools" => p::functools::module(),
        "math" => p::math::module(),
        "Counter" => __k(67),
        "OrderedDict" => __k(71),
        "defaultdict" => __k(66),
        "deque" => __k(70),
        "namedtuple" => __k(77),
        "contextmanager" => __k(20),
        "suppress" => __k(78),
        "asdict" => __k(79),
        "dataclass" => __k(32),
        "field" => __k(80),
        "fields" => __k(81),
        "replace" => __k(82),
        "ClassVar" => __k(83),
        "NamedTuple" => __k(40),
        "show" => show__f(),
        "defaults" => defaults__f(),
        "flow" => flow__f(),
        "tries" => tries__f(),
        "loop_finally" => loop_finally__f(),
        "reraise" => reraise__f(),
        "counter" => counter__f(),
        "late" => late__f(),
        "factorial" => factorial__f(),
        "bump_global" => bump_global__f(),
        "numbers" => numbers__f(),
        "outer" => outer__f(),
        "closing" => closing__f(),
        "comprehensions" => comprehensions__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(33); static __K: p::Globals = p::Globals::new(84); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("a"),
    || Val::str("b"),
    || Val::tuple([Val::str("x"), Val::Int(1i64)]),
    || Val::str("else"),
    || Val::str("done"),
    || Val::str("in"),
    || Val::str("zero"),
    || Val::str("one"),
    || Val::str("missing"),
    || Val::str("four"),
    || Val::str("finally"),
    || Val::str("outer"),
    || Val::str("first"),
    || Val::str("second"),
    || Val::str("start"),
    || Val::str("end"),
    || Val::str("closed"),
    || Val::str("enter"),
    || Val::str("caught"),
    || Val::str("exit"),
    || p::native_attr(&p::itertools::contextlib::module(), S::contextmanager),
    || p::tval(T::ZeroDivisionError),
    || p::tval(T::Property),
    || p::tval(T::ClassMethod),
    || p::tval(T::StaticMethod),
    || Val::str("child"),
    || Val::tuple([Val::str("y")]),
    || p::native_attr(&p::functools::module(), S::cached_property),
    || Val::str("dyn_"),
    || Val::tuple([]),
    || p::tval(T::List),
    || p::tval(T::Dict),
    || p::native_attr(&p::dataclass::module(), S::dataclass),
    || p::native_attr(&p::enums::module(), S::Enum),
    || Val::str("red"),
    || Val::str("green"),
    || p::tval(T::Str),
    || Val::str("text"),
    || Val::str("image"),
    || p::native_attr(&p::enums::module(), S::IntEnum),
    || p::native_attr(&p::typing::module(), S::NamedTuple),
    || Val::str("r"),
    || Val::str("Triple"),
    || Val::str("a b c"),
    || p::tval(T::ValueError),
    || Val::str(" "),
    || Val::str("none"),
    || p::builtins::function(S::zip).unwrap_or_default(),
    || Val::str("abc"),
    || p::builtins::function(S::next).unwrap_or_default(),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64)]),
    || Val::str("z"),
    || Val::str("x"),
    || Val::str("e"),
    || Val::str("d"),
    || Val::str("q"),
    || Val::str("c"),
    || Val::str("stop"),
    || Val::str("k"),
    || Val::str("n"),
    || Val::str("other"),
    || Val::str("s"),
    || Val::str("RED"),
    || Val::str("blue"),
    || Val::tuple([Val::Int(1i64), Val::str("r")]),
    || Val::str("bad"),
    || p::native_attr(&p::collections::module(), S::defaultdict),
    || p::native_attr(&p::collections::module(), S::Counter),
    || Val::str("abracadabra"),
    || Val::str("ab"),
    || p::native_attr(&p::collections::module(), S::deque),
    || p::native_attr(&p::collections::module(), S::OrderedDict),
    || Val::tuple([Val::Int(7i64)]),
    || Val::str("yes"),
    || Val::str("no"),
    || Val::str("not empty"),
    || p::stub("__future__.annotations"),
    || p::native_attr(&p::collections::module(), S::namedtuple),
    || p::native_attr(&p::itertools::contextlib::module(), S::suppress),
    || p::native_attr(&p::dataclass::module(), S::asdict),
    || p::native_attr(&p::dataclass::module(), S::field),
    || p::native_attr(&p::dataclass::module(), S::fields),
    || p::native_attr(&p::dataclass::module(), S::replace),
    || p::native_attr(&p::typing::module(), S::ClassVar),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "LIMIT",
    "TABLE",
    "_count",
    "managed",
    "Manager",
    "Base",
    "Child",
    "Point",
    "Item",
    "Special",
    "Color",
    "Kind",
    "Level",
    "Pair",
    "Triple",
    "Fail",
    "fib",
    "show",
    "defaults.c",
    "defaults",
    "flow",
    "tries",
    "loop_finally",
    "reraise",
    "counter",
    "late",
    "factorial",
    "bump_global",
    "numbers",
    "outer",
    "closing",
    "comprehensions",
    "run",
];
pub fn show(mut args: Val, mut sep: Val) -> R {
    p::builtins::print({
        let mut a2_ = Args::default();
        a2_.extend(&{
            let mut v3_: Vec<Val> = vec![];
            let mut it4_ = p::iter(&args)?;
            while let Some(t5_) = it4_.next()? {
                let mut a = Val::Unbound;
                a = t5_;
                v3_.push(Val::Str(p::repr(&a)?));
            }
            Val::list(v3_)
        })?;
        a2_ = a2_.with(S::sep, sep.clone());
        a2_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn show__v(a: &mut [Val]) -> R {
    show(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static show__D: p::FnDef = p::FnDef {
    name: "show",
    qualname: "show",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::sep, p::Kind::KeywordOnly)],
};
pub fn show__f() -> Val {
    p::cached(&__G, 17, || p::Func::plain(&show__D, show__v, vec![Val::Unbound, Val::str(" ")]))
}
pub fn defaults(mut a: Val, mut b: Val, mut rest: Val, mut c: Val, mut d: Val, mut more: Val) -> R {
    return Ok(Val::tuple([a.clone(), b.clone(), rest.clone(), c.clone(), d.clone(), more.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn defaults__v(a: &mut [Val]) -> R {
    defaults(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static defaults__D: p::FnDef = p::FnDef {
    name: "defaults",
    qualname: "defaults",
    module: __NAME,
    params: &[
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::rest, p::Kind::Rest),
        (S::c, p::Kind::KeywordOnly),
        (S::d, p::Kind::KeywordOnly),
        (S::more, p::Kind::Keywords),
    ],
};
pub fn defaults__f() -> Val {
    p::cached(&__G, 19, || {
        p::Func::plain(
            &defaults__D,
            defaults__v,
            vec![Val::Unbound, Val::Int(2i64), Val::Unbound, __g(18).unwrap_or_default(), Val::str("x"), Val::Unbound],
        )
    })
}
pub fn flow(mut n: Val) -> R {
    let mut out = Val::Unbound;
    let mut i = Val::Unbound;
    out = Val::list(vec![]);
    let mut it6_ = p::range_iter(&[n.clone()])?;
    'e9_: {
        'l8_: while let Some(t7_) = it6_.next()? {
            i = t7_;
            if p::eq(&i, 1i64)? {
                continue 'l8_;
            }
            if p::eq(&i, 4i64)? {
                break 'e9_;
            }
            p::call_method(&out, S::append, Args::from([i.clone()]))?;
        }
        p::call_method(&out, S::append, Args::from([__k(3)]))?;
    }
    'e11_: {
        'l10_: while p::gt(&n, 0i64)? {
            p::augment(p::Op::Sub, &mut n, Val::Int(1i64))?;
            if p::eq(&n, 2i64)? {
                break 'e11_;
            }
        }
        p::call_method(&out, S::append, Args::from([__k(4)]))?;
    }
    return Ok(out.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn flow__v(a: &mut [Val]) -> R {
    flow(std::mem::take(&mut a[0]))
}
static flow__D: p::FnDef =
    p::FnDef { name: "flow", qualname: "flow", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn flow__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&flow__D, flow__v, vec![]))
}
pub fn tries(mut kind: Val) -> R {
    let mut log = Val::Unbound;
    let mut error = Val::Unbound;
    log = Val::list(vec![]);
    let r13_: R<()> = 'try12_: {
        let f16_ = 'fin15_: {
            let r18_: R<()> = 'try17_: {
                p::t!('try17_, p::call_method(&log, S::append, Args::from([__k(5)])));
                if p::t!('try17_, p::eq(&kind, 0i64)) {
                    {
                        let e = p::raised(p::t!('try17_, p::construct(T::ValueError, Args::from([__k(6)]))));
                        break 'try17_ Err(e);
                    }
                }
                if p::t!('try17_, p::eq(&kind, 1i64)) {
                    {
                        let e = p::raised(p::t!('try17_, p::construct(T::KeyError, Args::from([__k(7)]))));
                        break 'try17_ Err(e);
                    }
                }
                if p::t!('try17_, p::eq(&kind, 2i64)) {
                    break 'fin15_ p::Flow::Return(log.clone());
                }
                if p::t!('try17_, p::eq(&kind, 3i64)) {
                    p::t!('try17_, p::getitem(&Val::dict(Default::default()), &__k(8)));
                }
                if p::t!('try17_, p::eq(&kind, 4i64)) {
                    {
                        let e = p::raised(
                            p::t!('try17_, p::construct(T::RuntimeError, Args::from([__k(9), Val::Int(4i64)]))),
                        );
                        break 'try17_ Err(e);
                    }
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r18_ {
                Ok(()) => {
                    p::f!('fin15_, p::call_method(&log, S::append, Args::from([__k(3)])));
                }
                Err(e19_) => {
                    if e19_.is(T::ValueError) {
                        error = e19_.val();
                        p::f!('fin15_, p::call_method(&log, S::append, Args::from([Val::Str(p::f!('fin15_, p::str(&error)))])));
                        error = Val::Unbound;
                    } else if (e19_.is(T::KeyError) || e19_.is(T::IndexError)) {
                        error = e19_.val();
                        p::f!('fin15_, p::call_method(&log, S::append, Args::from([Val::Str(p::f!('fin15_, p::repr(&error)))])));
                        p::f!('fin15_, p::call_method(&log, S::append, Args::from([Val::Str(p::f!('fin15_, p::str(&error)))])));
                        error = Val::Unbound;
                    } else {
                        break 'fin15_ p::Flow::Raise(e19_);
                    }
                }
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::t!('try12_, p::call_method(&log, S::append, Args::from([__k(10)])));
        match f16_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'try12_ Err(e);
            }
            p::Flow::Return(v) => {
                return Ok(v);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r13_ {
        Ok(()) => {}
        Err(e14_) => {
            if e14_.is(T::Exception) {
                error = e14_.val();
                p::call_method(
                    &log,
                    S::append,
                    Args::from([Val::tuple([
                        __k(11),
                        p::attr(&Val::Class(p::class_of(&error)), S::__name__)?,
                        p::attr(&error, S::args)?,
                    ])]),
                )?;
                error = Val::Unbound;
            } else {
                return Err(e14_);
            }
        }
    }
    return Ok(log.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tries__v(a: &mut [Val]) -> R {
    tries(std::mem::take(&mut a[0]))
}
static tries__D: p::FnDef =
    p::FnDef { name: "tries", qualname: "tries", module: __NAME, params: &[(S::kind, p::Kind::Normal)] };
pub fn tries__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&tries__D, tries__v, vec![]))
}
pub fn loop_finally() -> R {
    let mut out = Val::Unbound;
    let mut i = Val::Unbound;
    out = Val::list(vec![]);
    let mut it20_ = p::range_iter(&[Val::Int(6i64)])?;
    'l22_: while let Some(t21_) = it20_.next()? {
        i = t21_;
        let f24_ = 'fin23_: {
            if p::f!('fin23_, p::eq(&i, 1i64)) {
                break 'fin23_ p::Flow::Continue;
            }
            if p::f!('fin23_, p::eq(&i, 4i64)) {
                break 'fin23_ p::Flow::Break;
            }
            p::f!('fin23_, p::call_method(&out, S::append, Args::from([i.clone()])));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&out, S::append, Args::from([p::neg(&i)?]))?;
        match f24_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            p::Flow::Break => {
                break 'l22_;
            }
            p::Flow::Continue => {
                continue 'l22_;
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    return Ok(out.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn loop_finally__v(a: &mut [Val]) -> R {
    loop_finally()
}
static loop_finally__D: p::FnDef =
    p::FnDef { name: "loop_finally", qualname: "loop_finally", module: __NAME, params: &[] };
pub fn loop_finally__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&loop_finally__D, loop_finally__v, vec![]))
}
pub fn reraise() -> R {
    let mut e = Val::Unbound;
    let r26_: R<()> = 'try25_: {
        let r29_: R<()> = 'try28_: {
            {
                let e = p::raised(p::t!('try28_, p::construct(T::ValueError, Args::from([__k(12)]))));
                break 'try28_ Err(e);
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r29_ {
            Ok(()) => {}
            Err(e30_) => {
                if e30_.is(T::ValueError) {
                    e = e30_.val();
                    {
                        let e = p::raised_from(
                            p::t!('try25_, p::construct(T::TypeError, Args::from([__k(13)]))),
                            e.clone(),
                        )
                        .during(&e30_);
                        break 'try25_ Err(e);
                    }
                } else {
                    break 'try25_ Err(e30_);
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r26_ {
        Ok(()) => {}
        Err(e27_) => {
            if e27_.is(T::TypeError) {
                e = e27_.val();
                return Ok(Val::tuple([Val::Str(p::repr(&e)?), Val::Str(p::repr(&p::attr(&e, S::__cause__)?)?)]));
            } else {
                return Err(e27_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn reraise__v(a: &mut [Val]) -> R {
    reraise()
}
static reraise__D: p::FnDef = p::FnDef { name: "reraise", qualname: "reraise", module: __NAME, params: &[] };
pub fn reraise__f() -> Val {
    p::cached(&__G, 23, || p::Func::plain(&reraise__D, reraise__v, vec![]))
}
static counter_bump_31__D: p::FnDef =
    p::FnDef { name: "bump", qualname: "counter.<locals>.bump", module: __NAME, params: &[(S::by, p::Kind::Normal)] };
pub fn counter() -> R {
    let n = p::Cell::empty();
    let mut bump = Val::Unbound;
    n.set(Val::Int(0i64));
    bump = {
        let n = n.clone();
        p::Func::closure(
            &counter_bump_31__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut n = n.clone();
                let mut by = std::mem::take(&mut a__[0]);
                n.set(p::inplace(p::Op::Add, &n.get("n")?, &by)?);
                return Ok(n.get("n")?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![Val::Int(1i64)],
        )
    };
    return Ok(bump.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn counter__v(a: &mut [Val]) -> R {
    counter()
}
static counter__D: p::FnDef = p::FnDef { name: "counter", qualname: "counter", module: __NAME, params: &[] };
pub fn counter__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&counter__D, counter__v, vec![]))
}
static late_lambda_35__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "late.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn late_lambda_43(mut x: Val, mut i: Val) -> R {
    Ok(Val::tuple([x.clone(), i.clone()]))
}
fn late_lambda_43__v(a: &mut [Val]) -> R {
    late_lambda_43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static late_lambda_43__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "late.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn late() -> R {
    let mut fs = Val::Unbound;
    let i = p::Cell::empty();
    fs = Val::list(vec![]);
    let mut it32_ = p::range_iter(&[Val::Int(3i64)])?;
    'l34_: while let Some(t33_) = it32_.next()? {
        i.set(t33_);
        p::call_method(
            &fs,
            S::append,
            Args::from([{
                let i = i.clone();
                p::Func::closure(
                    &late_lambda_35__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut i = i.clone();
                        Ok(i.get("i")?)
                    },
                    vec![],
                )
            }]),
        )?;
    }
    return Ok(Val::tuple([
        {
            let mut v36_: Vec<Val> = vec![];
            let mut it37_ = p::iter(&fs)?;
            while let Some(t38_) = it37_.next()? {
                let mut f = Val::Unbound;
                f = t38_;
                v36_.push(p::call(&f, Args::default())?);
            }
            Val::list(v36_)
        },
        {
            let mut v39_: Vec<Val> = vec![];
            let mut it44_ = p::iter(&{
                let mut v40_: Vec<Val> = vec![];
                let mut it41_ = p::range_iter(&[Val::Int(3i64)])?;
                while let Some(t42_) = it41_.next()? {
                    let mut i = Val::Unbound;
                    i = t42_;
                    v40_.push(p::Func::plain(&late_lambda_43__D, late_lambda_43__v, vec![Val::Unbound, i.clone()]));
                }
                Val::list(v40_)
            })?;
            while let Some(t45_) = it44_.next()? {
                let mut f = Val::Unbound;
                f = t45_;
                v39_.push(p::call(&f, Args::from([Val::Int(5i64)]))?);
            }
            Val::list(v39_)
        },
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn late__v(a: &mut [Val]) -> R {
    late()
}
static late__D: p::FnDef = p::FnDef { name: "late", qualname: "late", module: __NAME, params: &[] };
pub fn late__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&late__D, late__v, vec![]))
}
static factorial_inner_46__D: p::FnDef = p::FnDef {
    name: "inner",
    qualname: "factorial.<locals>.inner",
    module: __NAME,
    params: &[(S::k, p::Kind::Normal)],
};
pub fn factorial(mut n: Val) -> R {
    let mut inner = Val::Unbound;
    inner = {
        p::Func::closure(
            &factorial_inner_46__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let this__ = this__.clone();
                let mut k = std::mem::take(&mut a__[0]);
                return Ok((if p::le(&k, 1i64)? {
                    Val::Int(1i64)
                } else {
                    p::mul(&k, &p::call(&this__, Args::from([p::sub(&k, 1i64)?]))?)?
                }));
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(p::call(&inner, Args::from([n.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn factorial__v(a: &mut [Val]) -> R {
    factorial(std::mem::take(&mut a[0]))
}
static factorial__D: p::FnDef =
    p::FnDef { name: "factorial", qualname: "factorial", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn factorial__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&factorial__D, factorial__v, vec![]))
}
pub fn bump_global() -> R {
    __set(2, p::inplace(p::Op::Add, &__g(2)?, 1i64)?);
    return Ok(__g(2)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn bump_global__v(a: &mut [Val]) -> R {
    bump_global()
}
static bump_global__D: p::FnDef =
    p::FnDef { name: "bump_global", qualname: "bump_global", module: __NAME, params: &[] };
pub fn bump_global__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&bump_global__D, bump_global__v, vec![]))
}
pub fn numbers(mut n: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut got = Val::Unbound;
        got = y__.give(__k(14)).await?;
        'l47_: while p::truthy(&n)? {
            p::augment(p::Op::Sub, &mut n, Val::Int(1i64))?;
            got = y__.give(Val::tuple([n.clone(), got.clone()])).await?;
        }
        return Ok(__k(15));
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn numbers__v(a: &mut [Val]) -> R {
    numbers(std::mem::take(&mut a[0]))
}
static numbers__D: p::FnDef =
    p::FnDef { name: "numbers", qualname: "numbers", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn numbers__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&numbers__D, numbers__v, vec![]))
}
static outer_genexpr_48__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "outer.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn outer(mut n: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut result = Val::Unbound;
        result = y__.from(&numbers(n.clone())?).await?;
        y__.give(result.clone()).await?;
        y__.from(&p::call1(
            &{
                p::Func::closure(
                    &outer_genexpr_48__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut arg0__ = std::mem::take(&mut a__[0]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut x = Val::Unbound;
                            let mut it49_ = p::iter(&arg0__)?;
                            'l51_: while let Some(t50_) = it49_.next()? {
                                x = t50_;
                                y__.give(p::mul(&x, &x)?).await?;
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            },
            p::builtins::iter_value(&p::construct(T::Range, Args::from([Val::Int(3i64)]))?)?,
        )?)
        .await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn outer__v(a: &mut [Val]) -> R {
    outer(std::mem::take(&mut a[0]))
}
static outer__D: p::FnDef =
    p::FnDef { name: "outer", qualname: "outer", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn outer__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&outer__D, outer__v, vec![]))
}
pub fn closing(mut log: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let f53_ = 'fin52_: {
            p::f!('fin52_, y__.give(Val::Int(1i64)).await);
            p::f!('fin52_, y__.give(Val::Int(2i64)).await);
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&log, S::append, Args::from([__k(16)]))?;
        match f53_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn closing__v(a: &mut [Val]) -> R {
    closing(std::mem::take(&mut a[0]))
}
static closing__D: p::FnDef =
    p::FnDef { name: "closing", qualname: "closing", module: __NAME, params: &[(S::log, p::Kind::Normal)] };
pub fn closing__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&closing__D, closing__v, vec![]))
}
pub fn managed_54(mut log: Val, mut swallow: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        p::call_method(&log, S::append, Args::from([__k(17)]))?;
        let f56_ = 'fin55_: {
            let r58_: R<()> = 'try57_: {
                p::t!('try57_, y__.give(Val::Int(p::t!('try57_, p::len(&log)))).await);
                #[allow(unreachable_code)]
                Ok(())
            };
            match r58_ {
                Ok(()) => {}
                Err(e59_) => {
                    if e59_.is(T::KeyError) {
                        p::f!('fin55_, p::call_method(&log, S::append, Args::from([__k(18)])));
                        if !p::f!('fin55_, p::truthy(&swallow)) {
                            break 'fin55_ p::Flow::Raise(e59_.clone());
                        }
                    } else {
                        break 'fin55_ p::Flow::Raise(e59_);
                    }
                }
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&log, S::append, Args::from([__k(19)]))?;
        match f56_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn managed_54__v(a: &mut [Val]) -> R {
    managed_54(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static managed_54__D: p::FnDef = p::FnDef {
    name: "managed",
    qualname: "managed",
    module: __NAME,
    params: &[(S::log, p::Kind::Normal), (S::swallow, p::Kind::Normal)],
};
pub fn Manager___init___60(mut self_: Val, mut log: Val) -> R {
    let t61_ = log.clone();
    p::set_attr(&self_, S::log, t61_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Manager___init___60__v(a: &mut [Val]) -> R {
    Manager___init___60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Manager___init___60__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Manager.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::log, p::Kind::Normal)],
};
pub fn Manager___enter___62(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::log)?, S::append, Args::from([__k(5)]))?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Manager___enter___62__v(a: &mut [Val]) -> R {
    Manager___enter___62(std::mem::take(&mut a[0]))
}
static Manager___enter___62__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "Manager.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Manager___exit___63(mut self_: Val, mut kind: Val, mut value: Val, mut trace: Val) -> R {
    p::call_method(
        &p::attr(&self_, S::log)?,
        S::append,
        Args::from([(if p::truthy(&kind)? { p::attr(&kind, S::__name__)? } else { Val::None })]),
    )?;
    return Ok(Val::Bool(p::same(&kind, &__k(21))));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Manager___exit___63__v(a: &mut [Val]) -> R {
    Manager___exit___63(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Manager___exit___63__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "Manager.__exit__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::kind, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::trace, p::Kind::Normal),
    ],
};
pub fn Base___init_subclass___64(mut cls: Val, mut tag: Val, mut kw: Val) -> R {
    p::super_call(&__g(5)?, &cls, S::__init_subclass__, {
        let mut a65_ = Args::default();
        a65_.extend_kw(&kw)?;
        a65_
    })?;
    p::call_method(
        &p::attr(&cls, S::registry)?,
        S::append,
        Args::from([Val::tuple([p::attr(&cls, S::__name__)?, tag.clone()])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base___init_subclass___64__v(a: &mut [Val]) -> R {
    Base___init_subclass___64(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Base___init_subclass___64__D: p::FnDef = p::FnDef {
    name: "__init_subclass__",
    qualname: "Base.__init_subclass__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::kw, p::Kind::Keywords)],
};
pub fn Base___init___66(mut self_: Val, mut x: Val) -> R {
    let t67_ = x.clone();
    p::set_attr(&self_, S::x, t67_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base___init___66__v(a: &mut [Val]) -> R {
    Base___init___66(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base___init___66__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Base.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::x, p::Kind::Normal)],
};
pub fn Base_double_68(mut self_: Val) -> R {
    return Ok(p::mul(&p::attr(&self_, S::x)?, 2i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base_double_68__v(a: &mut [Val]) -> R {
    Base_double_68(std::mem::take(&mut a[0]))
}
static Base_double_68__D: p::FnDef =
    p::FnDef { name: "double", qualname: "Base.double", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Base_half_69(mut self_: Val) -> R {
    return Ok(p::div(&p::attr(&self_, S::x)?, 2i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base_half_69__v(a: &mut [Val]) -> R {
    Base_half_69(std::mem::take(&mut a[0]))
}
static Base_half_69__D: p::FnDef =
    p::FnDef { name: "half", qualname: "Base.half", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Base_half_70(mut self_: Val, mut value: Val) -> R {
    let t71_ = p::mul(&value, 2i64)?;
    p::set_attr(&self_, S::x, t71_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base_half_70__v(a: &mut [Val]) -> R {
    Base_half_70(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base_half_70__D: p::FnDef = p::FnDef {
    name: "half",
    qualname: "Base.half",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Base_make_72(mut cls: Val, mut x: Val) -> R {
    return Ok(p::call(&cls, Args::from([p::add(&x, &p::attr(&cls, S::size)?)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base_make_72__v(a: &mut [Val]) -> R {
    Base_make_72(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base_make_72__D: p::FnDef = p::FnDef {
    name: "make",
    qualname: "Base.make",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::x, p::Kind::Normal)],
};
pub fn Base_helper_73(mut a: Val, mut b: Val) -> R {
    return Ok(p::sub(&a, &b)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base_helper_73__v(a: &mut [Val]) -> R {
    Base_helper_73(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base_helper_73__D: p::FnDef = p::FnDef {
    name: "helper",
    qualname: "Base.helper",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Base___repr___74(mut self_: Val) -> R {
    return Ok({
        let mut s75_ = String::new();
        p::piece(&mut s75_, &p::attr(&Val::Class(p::class_of(&self_)), S::__name__)?, ' ', "")?;
        s75_.push_str("(");
        p::piece(&mut s75_, &p::attr(&self_, S::x)?, 'r', "")?;
        s75_.push_str(")");
        Val::str(s75_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base___repr___74__v(a: &mut [Val]) -> R {
    Base___repr___74(std::mem::take(&mut a[0]))
}
static Base___repr___74__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Base.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Base___eq___76(mut self_: Val, mut other: Val) -> R {
    return Ok((if p::isinstance(&other, &__g(5)?)? {
        p::eq_v(&p::attr(&self_, S::x)?, &p::attr(&other, S::x)?)?
    } else {
        Val::Bool(false)
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base___eq___76__v(a: &mut [Val]) -> R {
    Base___eq___76(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base___eq___76__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Base.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Base___lt___78(mut self_: Val, mut other: Val) -> R {
    return Ok(p::lt_v(&p::attr(&self_, S::x)?, &p::attr(&other, S::x)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Base___lt___78__v(a: &mut [Val]) -> R {
    Base___lt___78(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Base___lt___78__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "Base.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Child___init___79(mut self_: Val, mut x: Val) -> R {
    p::super_call(&__g(6)?, &self_, S::__init__, Args::from([x.clone()]))?;
    let t80_ = p::add(&x, 1i64)?;
    p::set_attr(&self_, S::_Child__secret, t80_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child___init___79__v(a: &mut [Val]) -> R {
    Child___init___79(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Child___init___79__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Child.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::x, p::Kind::Normal)],
};
pub fn Child_double_81(mut self_: Val) -> R {
    return Ok(p::add(
        &p::super_call(&__g(6)?, &self_, S::double, Args::default())?,
        &p::attr(&self_, S::_Child__secret)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child_double_81__v(a: &mut [Val]) -> R {
    Child_double_81(std::mem::take(&mut a[0]))
}
static Child_double_81__D: p::FnDef =
    p::FnDef { name: "double", qualname: "Child.double", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Child_slow_82(mut self_: Val) -> R {
    let t83_ = p::add(&p::attr(&self_, S::size)?, 1i64)?;
    p::set_attr(&self_, S::size, t83_)?;
    return Ok(p::attr(&self_, S::size)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child_slow_82__v(a: &mut [Val]) -> R {
    Child_slow_82(std::mem::take(&mut a[0]))
}
static Child_slow_82__D: p::FnDef =
    p::FnDef { name: "slow", qualname: "Child.slow", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Child___getattr___84(mut self_: Val, mut name: Val) -> R {
    if p::truthy(&p::call_method(&name, S::startswith, Args::from([__k(28)]))?)? {
        return Ok(p::slice(&name, &Val::Int(4i64), &Val::None, &Val::None)?);
    }
    {
        let e = p::raised(p::construct(T::AttributeError, Args::from([name.clone()]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child___getattr___84__v(a: &mut [Val]) -> R {
    Child___getattr___84(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Child___getattr___84__D: p::FnDef = p::FnDef {
    name: "__getattr__",
    qualname: "Child.__getattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Child___len___85(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::x)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child___len___85__v(a: &mut [Val]) -> R {
    Child___len___85(std::mem::take(&mut a[0]))
}
static Child___len___85__D: p::FnDef =
    p::FnDef { name: "__len__", qualname: "Child.__len__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Child___contains___86(mut self_: Val, mut v: Val) -> R {
    return Ok(p::eq_v(&v, &p::attr(&self_, S::x)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child___contains___86__v(a: &mut [Val]) -> R {
    Child___contains___86(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Child___contains___86__D: p::FnDef = p::FnDef {
    name: "__contains__",
    qualname: "Child.__contains__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::v, p::Kind::Normal)],
};
pub fn Child___getitem___87(mut self_: Val, mut i: Val) -> R {
    if p::ge(&i, 3i64)? {
        {
            let e = p::raised(p::construct(T::IndexError, Args::from([i.clone()]))?);
            return Err(e);
        }
    }
    return Ok(p::mul(&i, &p::attr(&self_, S::x)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Child___getitem___87__v(a: &mut [Val]) -> R {
    Child___getitem___87(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Child___getitem___87__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "Child.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn Point_moved_88(mut self_: Val, mut dx: Val) -> R {
    return Ok(p::dataclass::replace(Args::from([self_.clone()]).with(S::x, p::add(&p::attr(&self_, S::x)?, &dx)?))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Point_moved_88__v(a: &mut [Val]) -> R {
    Point_moved_88(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Point_moved_88__D: p::FnDef = p::FnDef {
    name: "moved",
    qualname: "Point.moved",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dx, p::Kind::Normal)],
};
pub fn Item___post_init___89(mut self_: Val) -> R {
    let t90_ = p::add(p::len(&p::attr(&self_, S::parts)?)?, &p::attr(&self_, S::rank)?)?;
    p::set_attr(&self_, S::total, t90_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Item___post_init___89__v(a: &mut [Val]) -> R {
    Item___post_init___89(std::mem::take(&mut a[0]))
}
static Item___post_init___89__D: p::FnDef = p::FnDef {
    name: "__post_init__",
    qualname: "Item.__post_init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Color_upper_91(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::value)?, S::upper, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Color_upper_91__v(a: &mut [Val]) -> R {
    Color_upper_91(std::mem::take(&mut a[0]))
}
static Color_upper_91__D: p::FnDef =
    p::FnDef { name: "upper", qualname: "Color.upper", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Pair_swapped_92(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::right)?, p::attr(&self_, S::left)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Pair_swapped_92__v(a: &mut [Val]) -> R {
    Pair_swapped_92(std::mem::take(&mut a[0]))
}
static Pair_swapped_92__D: p::FnDef =
    p::FnDef { name: "swapped", qualname: "Pair.swapped", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Fail___init___93(mut self_: Val, mut message: Val, mut code: Val) -> R {
    p::super_call(&__g(15)?, &self_, S::__init__, Args::from([message.clone()]))?;
    let t94_ = code.clone();
    p::set_attr(&self_, S::code, t94_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fail___init___93__v(a: &mut [Val]) -> R {
    Fail___init___93(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Fail___init___93__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Fail.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::message, p::Kind::Normal), (S::code, p::Kind::Normal)],
};
pub fn fib_95(mut n: Val) -> R {
    return Ok((if p::lt(&n, 2i64)? {
        n.clone()
    } else {
        p::add(
            &p::call(&__g(16)?, Args::from([p::sub(&n, 1i64)?]))?,
            &p::call(&__g(16)?, Args::from([p::sub(&n, 2i64)?]))?,
        )?
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn fib_95__v(a: &mut [Val]) -> R {
    fib_95(std::mem::take(&mut a[0]))
}
static fib_95__D: p::FnDef =
    p::FnDef { name: "fib", qualname: "fib", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn comprehensions_lambda_127(mut v: Val) -> R {
    Ok(p::neg(&v)?)
}
fn comprehensions_lambda_127__v(a: &mut [Val]) -> R {
    comprehensions_lambda_127(std::mem::take(&mut a[0]))
}
static comprehensions_lambda_127__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "comprehensions.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::v, p::Kind::Normal)],
};
static comprehensions_genexpr_139__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "comprehensions.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn comprehensions() -> R {
    let mut data = Val::Unbound;
    let mut total = Val::Unbound;
    let mut n = Val::Unbound;
    let mut m = Val::Unbound;
    let mut g = Val::Unbound;
    let mut a = Val::Unbound;
    let mut b = Val::Unbound;
    let mut c = Val::Unbound;
    let mut d = Val::Unbound;
    let mut e = Val::Unbound;
    let mut f = Val::Unbound;
    data = Val::list(vec![Val::Int(3i64), Val::Int(1i64), Val::Int(2i64)]);
    show(
        Val::tuple(vec![
            {
                let mut v96_: Vec<Val> = vec![];
                let mut it97_ = p::iter(&data)?;
                while let Some(t98_) = it97_.next()? {
                    let mut x = Val::Unbound;
                    x = t98_;
                    let mut it99_ = p::range_iter(&[x.clone()])?;
                    while let Some(t100_) = it99_.next()? {
                        let mut y = Val::Unbound;
                        y = t100_;
                        if !p::truthy(&y)? {
                            continue;
                        }
                        v96_.push(p::mul(&x, &y)?);
                    }
                }
                Val::list(v96_)
            },
            {
                let mut d101_ = p::Dict::new();
                let mut it102_ = p::iter(&data)?;
                while let Some(t103_) = it102_.next()? {
                    let mut x = Val::Unbound;
                    x = t103_;
                    d101_.insert(x.clone(), Val::Str(p::str(&x)?))?;
                }
                Val::dict(d101_)
            },
            {
                let mut v104_ = p::Set::new();
                let mut it105_ = p::iter(&data)?;
                while let Some(t106_) = it105_.next()? {
                    let mut x = Val::Unbound;
                    x = t106_;
                    v104_.add(p::modulo(&x, 2i64)?)?;
                }
                Val::set(v104_)
            },
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            Val::Bool('any108_: {
                let mut it109_ = p::iter(&data)?;
                while let Some(t110_) = it109_.next()? {
                    let mut x = Val::Unbound;
                    x = t110_;
                    if p::gt(&x, 2i64)? {
                        break 'any108_ true;
                    }
                }
                false
            }),
            Val::Bool('any112_: {
                let mut it113_ = p::iter(&data)?;
                while let Some(t114_) = it113_.next()? {
                    let mut x = Val::Unbound;
                    x = t114_;
                    if !p::gt(&x, 2i64)? {
                        break 'any112_ false;
                    }
                }
                true
            }),
            p::builtins::sum(
                p::owned({
                    let mut v115_: Vec<Val> = vec![];
                    let mut it116_ = p::iter(&data)?;
                    while let Some(t117_) = it116_.next()? {
                        let mut x = Val::Unbound;
                        x = t117_;
                        v115_.push(x.clone());
                    }
                    v115_
                }),
                Val::Int(0),
            )?,
            p::builtins::extreme(
                &mut p::owned({
                    let mut v118_: Vec<Val> = vec![];
                    let mut it119_ = p::iter(&data)?;
                    while let Some(t120_) = it119_.next()? {
                        let mut x = Val::Unbound;
                        x = t120_;
                        v118_.push(Val::tuple([x.clone(), p::neg(&x)?]));
                    }
                    v118_
                }),
                None,
                None,
                p::Cmp::Gt,
            )?,
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            'next121_: {
                let mut it122_ = p::iter(&data)?;
                while let Some(t123_) = it122_.next()? {
                    let mut x = Val::Unbound;
                    x = t123_;
                    if !p::lt(&x, 2i64)? {
                        continue;
                    }
                    break 'next121_ x.clone();
                }
                Val::None
            },
            'next124_: {
                let mut it125_ = p::iter(&data)?;
                while let Some(t126_) = it125_.next()? {
                    let mut x = Val::Unbound;
                    x = t126_;
                    if !p::gt(&x, 5i64)? {
                        continue;
                    }
                    break 'next124_ x.clone();
                }
                __k(46)
            },
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            p::builtins::sorted(
                Args::from([data.clone()])
                    .with(S::key, p::Func::plain(&comprehensions_lambda_127__D, comprehensions_lambda_127__v, vec![])),
            )?,
            {
                let mut v128_: Vec<Val> = vec![];
                let mut it129_ = p::builtins::enumerate(&data, &Val::Int(1i64))?;
                while let Some(t130_) = it129_.next()? {
                    let mut i = Val::Unbound;
                    let mut v = Val::Unbound;
                    let [t131_, t132_] = p::unpack::<2>(&t130_)?;
                    i = t131_;
                    v = t132_;
                    v128_.push(Val::tuple([i.clone(), v.clone()]));
                }
                Val::list(v128_)
            },
            Val::list(p::to_vec(&p::call(&__k(47), Args::from([data.clone(), __k(48)]))?)?),
        ]),
        __k(45),
    )?;
    total = Val::Int(0i64);
    show(
        Val::tuple(vec![
            {
                let mut v133_: Vec<Val> = vec![];
                let mut it134_ = p::iter(&data.clone())?;
                while let Some(t135_) = it134_.next()? {
                    let mut v = Val::Unbound;
                    v = t135_;
                    v133_.push({
                        let t136_ = p::add(&total.clone(), &v.clone())?;
                        total = t136_.clone();
                        t136_
                    });
                }
                Val::list(v133_)
            },
            total.clone(),
        ]),
        __k(45),
    )?;
    if (p::gt(
        &{
            let t137_ = Val::Int(p::len(&data.clone())?);
            n = t137_.clone();
            t137_
        },
        2i64,
    )? && p::truthy(&{
        let t138_ = p::mul(&n.clone(), 2i64)?;
        m = t138_.clone();
        t138_
    })?) {
        show(Val::tuple(vec![n.clone(), m.clone()]), __k(45))?;
    }
    g = p::call1(
        &{
            p::Func::closure(
                &comprehensions_genexpr_139__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut arg0__ = std::mem::take(&mut a__[0]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut x = Val::Unbound;
                        let mut it140_ = p::iter(&arg0__)?;
                        'l142_: while let Some(t141_) = it140_.next()? {
                            x = t141_;
                            y__.give(x.clone()).await?;
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        },
        p::builtins::iter_value(&data)?,
    )?;
    show(
        Val::tuple(vec![
            p::builtins::next(&g)?,
            Val::list(p::to_vec(&g)?),
            p::call(&__k(49), Args::from([g.clone(), __k(15)]))?,
        ]),
        __k(45),
    )?;
    let t143_ = p::construct(T::Range, Args::from([Val::Int(5i64)]))?;
    let mut r147_ = p::unpack_rest(&t143_, 1, 1)?.into_iter();
    let t144_ = r147_.next().unwrap_or_default();
    let t145_ = r147_.next().unwrap_or_default();
    let t146_ = r147_.next().unwrap_or_default();
    a = t144_;
    b = t145_;
    c = t146_;
    let t148_ = __k(50);
    let t149_ = Val::Int(3i64);
    let [t150_, t151_] = p::unpack::<2>(&t148_)?;
    d = t150_;
    e = t151_;
    f = t149_;
    show(
        Val::tuple(vec![
            a.clone(),
            b.clone(),
            c.clone(),
            d.clone(),
            e.clone(),
            f.clone(),
            Val::list({
                let mut v152_: Vec<Val> = vec![];
                p::extend_vec(&mut v152_, &b)?;
                p::extend_vec(&mut v152_, &data)?;
                v152_
            }),
            Val::tuple({
                let mut v153_: Vec<Val> = vec![];
                p::extend_vec(&mut v153_, &b)?;
                v153_.push(Val::Int(9i64));
                v153_
            }),
            {
                let mut d154_ = p::Dict::with_capacity(2);
                p::builtins::dict_update(&mut d154_, &__g(1)?)?;
                d154_.insert(__k(51), Val::Int(0i64))?;
                Val::dict(d154_)
            },
        ]),
        __k(45),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn comprehensions__v(a: &mut [Val]) -> R {
    comprehensions()
}
static comprehensions__D: p::FnDef =
    p::FnDef { name: "comprehensions", qualname: "comprehensions", module: __NAME, params: &[] };
pub fn comprehensions__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&comprehensions__D, comprehensions__v, vec![]))
}
pub fn run_lambda_203() -> R {
    Ok(p::call(&__g(7)?, Args::default())?)
}
fn run_lambda_203__v(a: &mut [Val]) -> R {
    run_lambda_203()
}
static run_lambda_203__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_204() -> R {
    Ok(p::call(&__g(7)?, Args::from([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64), Val::Int(4i64)]))?)
}
fn run_lambda_204__v(a: &mut [Val]) -> R {
    run_lambda_204()
}
static run_lambda_204__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_205() -> R {
    Ok(p::call(&__g(7)?, Args::from([Val::Int(1i64)]).with(S::z, Val::Int(2i64)))?)
}
fn run_lambda_205__v(a: &mut [Val]) -> R {
    run_lambda_205()
}
static run_lambda_205__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_206() -> R {
    Ok(p::call(&defaults__f(), Args::default())?)
}
fn run_lambda_206__v(a: &mut [Val]) -> R {
    run_lambda_206()
}
static run_lambda_206__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_207__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run() -> R {
    let mut k = Val::Unbound;
    let mut c = Val::Unbound;
    let mut g = Val::Unbound;
    let mut e = Val::Unbound;
    let mut log = Val::Unbound;
    let mut it = Val::Unbound;
    let mut n = Val::Unbound;
    let mut m = Val::Unbound;
    let mut b = Val::Unbound;
    let mut ch = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut i = Val::Unbound;
    let mut bad = Val::Unbound;
    let mut q = Val::Unbound;
    let mut d = Val::Unbound;
    let mut x = Val::Unbound;
    let mut y = Val::Unbound;
    show(
        Val::tuple(vec![
            defaults(Val::Int(1i64), Val::Int(2i64), Val::tuple([]), __g(18)?, __k(52), Val::dict(Default::default()))?,
            defaults(
                Val::Int(1i64),
                Val::Int(3i64),
                Val::tuple(vec![Val::Int(4i64), Val::Int(5i64)]),
                Val::Int(1i64),
                __k(52),
                {
                    let mut d155_ = p::Dict::with_capacity(1);
                    d155_.insert(__k(53), Val::Int(2i64))?;
                    Val::dict(d155_)
                },
            )?,
            p::call(&defaults__f(), {
                let mut a156_ = Args::default();
                a156_.extend(&Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]))?;
                a156_.extend_kw(&{
                    let mut d157_ = p::Dict::with_capacity(2);
                    d157_.insert(__k(54), Val::Int(5i64))?;
                    d157_.insert(__k(55), Val::Int(6i64))?;
                    Val::dict(d157_)
                })?;
                a156_
            })?,
        ]),
        __k(45),
    )?;
    show(Val::tuple(vec![flow(Val::Int(3i64))?, flow(Val::Int(6i64))?, flow(Val::Int(0i64))?]), __k(45))?;
    let mut it158_ = p::range_iter(&[Val::Int(6i64)])?;
    'l160_: while let Some(t159_) = it158_.next()? {
        k = t159_;
        show(Val::tuple(vec![tries(k.clone())?]), __k(45))?;
    }
    show(Val::tuple(vec![loop_finally()?, reraise()?]), __k(45))?;
    c = counter()?;
    show(
        Val::tuple(vec![
            p::call(&c, Args::default())?,
            p::call(&c, Args::from([Val::Int(5i64)]))?,
            p::call(&c, Args::default().with(S::by, Val::Int(2i64)))?,
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            late()?,
            factorial(Val::Int(20i64))?,
            factorial(Val::Int(25i64))?,
            bump_global()?,
            bump_global()?,
        ]),
        __k(45),
    )?;
    g = numbers(Val::Int(2i64))?;
    show(
        Val::tuple(vec![
            p::builtins::next(&g)?,
            p::call_method(&g, S::send, Args::from([__k(0)]))?,
            p::call_method(&g, S::send, Args::from([__k(1)]))?,
        ]),
        __k(45),
    )?;
    let r162_: R<()> = 'try161_: {
        p::t!('try161_, p::call_method(&g, S::send, Args::from([__k(56)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r162_ {
        Ok(()) => {}
        Err(e163_) => {
            if e163_.is(T::StopIteration) {
                e = e163_.val();
                show(Val::tuple(vec![__k(57), p::attr(&e, S::value)?]), __k(45))?;
                e = Val::Unbound;
            } else {
                return Err(e163_);
            }
        }
    }
    show(Val::tuple(vec![Val::list(p::to_vec(&outer(Val::Int(2i64))?)?)]), __k(45))?;
    log = Val::list(vec![]);
    it = closing(log.clone())?;
    show(Val::tuple(vec![p::builtins::next(&it)?]), __k(45))?;
    p::call_method(&it, S::close, Args::default())?;
    show(Val::tuple(vec![log.clone()]), __k(45))?;
    log = Val::list(vec![]);
    let cm164_ = p::call(&__g(3)?, Args::from([log.clone()]))?;
    let t167_ = p::enter(&cm164_)?;
    let f166_ = 'fin165_: {
        n = t167_;
        p::f!('fin165_, p::call_method(&log, S::append, Args::from([n.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm164_, f166_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    let r169_: R<()> = 'try168_: {
        let cm171_ = p::t!('try168_, p::call(&p::t!('try168_, __g(3)), Args::from([log.clone()])));
        p::t!('try168_, p::enter(&cm171_));
        let f173_ = 'fin172_: {
            {
                let e = p::raised(p::f!('fin172_, p::construct(T::KeyError, Args::from([__k(58)]))));
                break 'fin172_ p::Flow::Raise(e);
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::t!('try168_, p::leave(&cm171_, f173_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'try168_ Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r169_ {
        Ok(()) => {}
        Err(e170_) => {
            if e170_.is(T::KeyError) {
                e = e170_.val();
                p::call_method(&log, S::append, Args::from([p::attr(&e, S::args)?]))?;
                e = Val::Unbound;
            } else {
                return Err(e170_);
            }
        }
    }
    let cm174_ = p::call(&__g(3)?, Args::from([log.clone()]).with(S::swallow, Val::Bool(true)))?;
    p::enter(&cm174_)?;
    let f176_ = 'fin175_: {
        {
            let e = p::raised(p::f!('fin175_, p::construct(T::KeyError, Args::from([__k(58)]))));
            break 'fin175_ p::Flow::Raise(e);
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm174_, f176_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    let cm177_ = p::call(&__g(4)?, Args::from([log.clone()]))?;
    let t180_ = p::enter(&cm177_)?;
    let f179_ = 'fin178_: {
        m = t180_;
        let cm181_ = p::f!('fin178_, p::itertools::contextlib::suppress(Args::from([__k(44)])));
        p::f!('fin178_, p::enter(&cm181_));
        let f183_ = 'fin182_: {
            p::f!('fin182_, p::builtins::to_int(&__k(52)));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::f!('fin178_, p::leave(&cm181_, f183_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'fin178_ p::Flow::Raise(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm177_, f179_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    let cm184_ = p::call(&__g(4)?, Args::from([log.clone()]))?;
    p::enter(&cm184_)?;
    let f186_ = 'fin185_: {
        p::f!('fin185_, p::div(1i64, 0i64));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm184_, f186_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    show(Val::tuple(vec![log.clone()]), __k(45))?;
    let t187_ = p::call(&__g(5)?, Args::from([Val::Int(3i64)]))?;
    let t188_ = p::call(&__g(6)?, Args::from([Val::Int(4i64)]))?;
    b = t187_;
    ch = t188_;
    show(
        Val::tuple(vec![
            b.clone(),
            ch.clone(),
            p::call_method(&b, S::double, Args::default())?,
            p::call_method(&ch, S::double, Args::default())?,
            p::attr(&b, S::half)?,
            p::call_method(&__g(6)?, S::make, Args::from([Val::Int(1i64)]))?,
            p::call_method(&__g(5)?, S::make, Args::from([Val::Int(1i64)]))?,
            p::call_method(&ch, S::helper, Args::from([Val::Int(5i64), Val::Int(2i64)]))?,
            p::attr(&__g(5)?, S::registry)?,
        ]),
        __k(45),
    )?;
    let t189_ = Val::Int(4i64);
    p::set_attr(&b, S::half, t189_)?;
    show(
        Val::tuple(vec![
            p::attr(&b, S::x)?,
            p::eq_v(&b, &p::call(&__g(5)?, Args::from([Val::Int(8i64)]))?)?,
            p::ne_v(&b, &ch)?,
            p::lt_v(&b, &ch)?,
            p::builtins::sorted(Args::from([Val::list(vec![
                p::call(&__g(5)?, Args::from([Val::Int(3i64)]))?,
                p::call(&__g(5)?, Args::from([Val::Int(1i64)]))?,
            ])]))?,
            p::attr(&ch, S::slow)?,
            p::attr(&ch, S::slow)?,
            p::attr(&ch, S::dyn_abc)?,
            Val::Int(p::len(&ch)?),
            Val::Bool(p::contains(&ch, &Val::Int(4i64))?),
            Val::list(p::to_vec(&ch)?),
            Val::Bool(p::truthy(&p::call(&__g(6)?, Args::from([Val::Int(0i64)]))?)?),
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            Val::Bool(p::has_attr(&ch, S::nope)?),
            p::attr_or(&ch, S::nope, Val::Int(7i64))?,
            Val::Bool(p::has_attr(&ch, S::x)?),
            Val::Bool(p::isinstance(&ch, &__g(5)?)?),
            Val::Bool(p::issubclass(&__g(6)?, &__g(5)?)?),
        ]),
        __k(45),
    )?;
    let r191_: R<()> = 'try190_: {
        p::t!('try190_, p::attr(&ch, S::nope));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r191_ {
        Ok(()) => {}
        Err(e192_) => {
            if e192_.is(T::AttributeError) {
                e = e192_.val();
                show(Val::tuple(vec![Val::Str(p::str(&e)?)]), __k(45))?;
                e = Val::Unbound;
            } else {
                return Err(e192_);
            }
        }
    }
    p_ = p::call(&__g(7)?, Args::from([Val::Float(1.5f64)]))?;
    show(
        Val::tuple(vec![
            p_.clone(),
            p::call_method(&p_, S::moved, Args::from([Val::Int(2i64)]))?,
            p::eq_v(&p_, &p::call(&__g(7)?, Args::from([Val::Float(1.5f64), Val::Float(0.0f64)]))?)?,
            p::eq_v(p::hash_of(&p_)?, p::hash_of(&p::call(&__g(7)?, Args::from([Val::Float(1.5f64)]))?)?)?,
            p::dataclass::asdict(Args::from([p_.clone()]))?,
            {
                let mut v193_: Vec<Val> = vec![];
                let mut it194_ = p::iter(&p::dataclass::fields(Args::from([p_.clone()]))?)?;
                while let Some(t195_) = it194_.next()? {
                    let mut f = Val::Unbound;
                    f = t195_;
                    v193_.push(p::attr(&f, S::name)?);
                }
                Val::list(v193_)
            },
        ]),
        __k(45),
    )?;
    let r197_: R<()> = 'try196_: {
        let t199_ = Val::Int(3i64);
        p::t!('try196_, p::set_attr(&p_, S::x, t199_));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r197_ {
        Ok(()) => {}
        Err(e198_) => {
            if e198_.is(T::AttributeError) {
                e = e198_.val();
                show(
                    Val::tuple(vec![p::attr(&Val::Class(p::class_of(&e)), S::__name__)?, Val::Str(p::str(&e)?)]),
                    __k(45),
                )?;
                e = Val::Unbound;
            } else {
                return Err(e198_);
            }
        }
    }
    i = p::call(&__g(8)?, Args::from([Val::Int(2i64), __k(59), Val::list(vec![p_.clone()])]))?;
    show(
        Val::tuple(vec![
            i.clone(),
            p::lt_v(&i, &p::call(&__g(8)?, Args::from([Val::Int(3i64), __k(0)]))?)?,
            p::eq_v(&i, &p::call(&__g(8)?, Args::from([Val::Int(2i64), __k(60), Val::list(vec![p_.clone()])]))?)?,
            p::dataclass::asdict(Args::from([i.clone()]))?,
            p::call(
                &__g(9)?,
                Args::from([Val::Int(1i64), __k(61)]).with(S::extra, {
                    let mut d200_ = p::Dict::with_capacity(1);
                    d200_.insert(__k(58), Val::Int(1i64))?;
                    Val::dict(d200_)
                }),
            )?,
        ]),
        __k(45),
    )?;
    let mut it201_ = p::iter(&Val::tuple([
        p::Func::plain(&run_lambda_203__D, run_lambda_203__v, vec![]),
        p::Func::plain(&run_lambda_204__D, run_lambda_204__v, vec![]),
        p::Func::plain(&run_lambda_205__D, run_lambda_205__v, vec![]),
        p::Func::plain(&run_lambda_206__D, run_lambda_206__v, vec![]),
        {
            let b = b.clone();
            p::Func::closure(
                &run_lambda_207__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut b = b.clone();
                    Ok(p::call_method(&b, S::double, Args::from([Val::Int(1i64)]))?)
                },
                vec![],
            )
        },
    ]))?;
    'l208_: while let Some(t202_) = it201_.next()? {
        bad = t202_;
        let r210_: R<()> = 'try209_: {
            p::t!('try209_, p::call(&bad, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r210_ {
            Ok(()) => {}
            Err(e211_) => {
                if e211_.is(T::TypeError) {
                    e = e211_.val();
                    show(Val::tuple(vec![Val::Str(p::str(&e)?)]), __k(45))?;
                    e = Val::Unbound;
                } else {
                    return Err(e211_);
                }
            }
        }
    }
    show(
        Val::tuple(vec![
            p::attr(&__g(10)?, S::RED)?,
            p::call(&__g(10)?, Args::from([__k(35)]))?,
            p::getitem(&__g(10)?, &__k(62))?,
            Val::Bool(p::same(&p::attr(&__g(10)?, S::ALSO_RED)?, &p::attr(&__g(10)?, S::RED)?)),
            Val::list(p::to_vec(&__g(10)?)?),
            p::attr(&p::attr(&__g(10)?, S::RED)?, S::upper)?,
            p::attr(&p::attr(&__g(10)?, S::RED)?, S::name)?,
            Val::Str(p::str(&p::attr(&__g(10)?, S::RED)?)?),
        ]),
        __k(45),
    )?;
    show(
        Val::tuple(vec![
            p::eq_v(&p::attr(&__g(11)?, S::TEXT)?, &__k(37))?,
            p::attr(&__g(11)?, S::TEXT)?,
            Val::Str(p::str(&p::attr(&__g(11)?, S::TEXT)?)?),
            {
                let mut s212_ = String::new();
                p::piece(&mut s212_, &p::attr(&__g(11)?, S::TEXT)?, ' ', "")?;
                Val::str(s212_)
            },
            {
                let mut s213_ = String::new();
                p::piece(&mut s213_, &p::attr(&p::attr(&__g(11)?, S::TEXT)?, S::value)?, ' ', ">6")?;
                Val::str(s213_)
            },
            p::getitem(
                &{
                    let mut d214_ = p::Dict::with_capacity(1);
                    d214_.insert(__k(37), Val::Int(1i64))?;
                    Val::dict(d214_)
                },
                &p::attr(&__g(11)?, S::TEXT)?,
            )?,
            p::gt_v(&p::attr(&__g(12)?, S::HIGH)?, 1i64)?,
            p::add(&p::attr(&__g(12)?, S::LOW)?, 1i64)?,
            Val::Str(p::str(&p::attr(&__g(12)?, S::LOW)?)?),
        ]),
        __k(45),
    )?;
    let r216_: R<()> = 'try215_: {
        p::t!('try215_, p::call(&p::t!('try215_, __g(10)), Args::from([__k(63)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r216_ {
        Ok(()) => {}
        Err(e217_) => {
            if e217_.is(T::ValueError) {
                e = e217_.val();
                show(Val::tuple(vec![Val::Str(p::str(&e)?)]), __k(45))?;
                e = Val::Unbound;
            } else {
                return Err(e217_);
            }
        }
    }
    q = p::call(&__g(13)?, Args::from([Val::Int(1i64)]))?;
    show(
        Val::tuple(vec![
            q.clone(),
            p::attr(&q, S::left)?,
            p::at(&q, 1i64)?,
            p::call_method(&q, S::swapped, Args::default())?,
            p::call_method(&q, S::_replace, Args::default().with(S::left, Val::Int(5i64)))?,
            p::eq_v(&q, &__k(64))?,
            p::construct(T::Tuple, Args::from([q.clone()]))?,
            p::call(&__g(14)?, Args::from([Val::Int(1i64), Val::Int(2i64)]).with(S::c, Val::Int(3i64)))?,
            p::attr(&__g(14)?, S::_fields)?,
            Val::Int(p::len(&q)?),
        ]),
        __k(45),
    )?;
    let r219_: R<()> = 'try218_: {
        {
            let e =
                p::raised(p::t!('try218_, p::call(&p::t!('try218_, __g(15)), Args::from([__k(65), Val::Int(7i64)]))));
            break 'try218_ Err(e);
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r219_ {
        Ok(()) => {}
        Err(e220_) => {
            if e220_.is(T::ValueError) {
                e = e220_.val();
                show(
                    Val::tuple(vec![
                        Val::Str(p::repr(&e)?),
                        Val::Str(p::str(&e)?),
                        p::attr(&e, S::code)?,
                        Val::Bool(p::isinstance(&e, &__g(15)?)?),
                    ]),
                    __k(45),
                )?;
                e = Val::Unbound;
            } else {
                return Err(e220_);
            }
        }
    }
    show(
        Val::tuple(vec![
            p::call(&__g(16)?, Args::from([Val::Int(80i64)]))?,
            p::gt_v(&p::attr(&p::call_method(&__g(16)?, S::cache_info, Args::default())?, S::hits)?, 0i64)?,
            p::math::floor_of(2.7f64)?,
        ]),
        __k(45),
    )?;
    comprehensions()?;
    d = p::call(&__k(66), Args::from([__k(30)]))?;
    p::call_method(&p::getitem(&d, &__k(0))?, S::append, Args::from([Val::Int(1i64)]))?;
    p::getitem(&d, &__k(1))?;
    show(
        Val::tuple(vec![
            d.clone(),
            p::construct(T::Dict, Args::from([d.clone()]))?,
            p::call_method(&p::call(&__k(67), Args::from([__k(68)]))?, S::most_common, Args::from([Val::Int(2i64)]))?,
            p::add(
                &p::call(&__k(67), Args::default().with(S::a, Val::Int(1i64)))?,
                &p::call(&__k(67), Args::from([__k(69)]))?,
            )?,
            p::call(
                &__k(70),
                Args::from([Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)])])
                    .with(S::maxlen, Val::Int(2i64)),
            )?,
            p::call(&__k(71), Args::default().with(S::a, Val::Int(1i64)))?,
        ]),
        __k(45),
    )?;
    x = Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64), Val::Int(4i64), Val::Int(5i64)]);
    let t221_ = Val::list(vec![Val::Int(9i64)]);
    p::setitem(&x, &p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(3i64), Val::None]))?, t221_)?;
    p::delitem(&x, &Val::Int(0i64))?;
    p::augment(p::Op::Add, &mut x, __k(72))?;
    y = x.clone();
    p::augment(p::Op::Mul, &mut y, Val::Int(2i64))?;
    show(
        Val::tuple(vec![
            x.clone(),
            Val::Bool(p::same(&x, &y)),
            p::slice(&x, &Val::None, &Val::None, &Val::Int((-1i64)))?,
            p::slice(&x, &Val::Int((-2i64)), &Val::None, &Val::None)?,
            Val::Bool(
                ({
                    let t222_ = 1i64;
                    let t223_ = 2i64;
                    if !p::lt(t222_, t223_)? { false } else { p::lt(t223_, 3i64)? }
                }),
            ),
            Val::Bool(
                ({
                    let t224_ = 1i64;
                    let t225_ = 3i64;
                    if !p::lt(t224_, t225_)? { false } else { p::lt(t225_, 2i64)? }
                }),
            ),
            Val::Bool(!p::truthy(&x)?),
            {
                let t226_ = x.clone();
                if p::truthy(&t226_)? { __k(73) } else { t226_ }
            },
            {
                let t227_ = Val::list(vec![]);
                if !p::truthy(&t227_)? { __k(74) } else { t227_ }
            },
            Val::Bool(Val::None.is_none()),
        ]),
        __k(45),
    )?;
    let r229_: R<()> = 'try228_: {
        if !p::t!('try228_, p::eq(&x, &Val::list(vec![]))) {
            break 'try228_ Err(p::raised(
                p::construct(T::AssertionError, Args::from([__k(75)])).unwrap_or_else(|e| e.val()),
            ));
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r229_ {
        Ok(()) => {}
        Err(e230_) => {
            if e230_.is(T::AssertionError) {
                e = e230_.val();
                show(Val::tuple(vec![e.clone()]), __k(45))?;
                e = Val::Unbound;
            } else {
                return Err(e230_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&run__D, run__v, vec![]))
}
