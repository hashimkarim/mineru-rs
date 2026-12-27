//! `checks.arrays`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.arrays";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5), __k(6), __k(7), __k(8), __k(9)]));
    __set(1, Val::list(vec![__k(8), __k(9)]));
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Numbers___init___1__D, Numbers___init___1__v, vec![]));
        ns.set(S::next, p::Func::plain(&Numbers_next_3__D, Numbers_next_3__v, vec![]));
        ns.set(S::ints, p::Func::plain(&Numbers_ints_5__D, Numbers_ints_5__v, vec![]));
        ns.set(
            S::floats,
            p::Func::plain(
                &Numbers_floats_9__D,
                Numbers_floats_9__v,
                vec![Val::Unbound, Val::Unbound, Val::Float(100.0f64)],
            ),
        );
        let made = p::build_class("Numbers", "Numbers", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0])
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
pub fn g__TYPES() -> R {
    __g(0)
}
pub fn g__FLOATS() -> R {
    __g(1)
}
pub fn g__Numbers() -> R {
    __g(2)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "np" => np::funcs::module(),
        "show" => show__f(),
        "attempt" => attempt__f(),
        "make" => make__f(),
        "operators" => operators__f(),
        "scalars" => scalars__f(),
        "shapes" => shapes__f(),
        "indexing" => indexing__f(),
        "folds" => folds__f(),
        "functions" => functions__f(),
        "blas" => blas__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(14); static __K: p::Globals = p::Globals::new(204); }
static __CONSTS: &[fn() -> Val] = &[
    || p::native_attr(&np::funcs::module(), S::bool_),
    || p::native_attr(&np::funcs::module(), S::uint8),
    || p::native_attr(&np::funcs::module(), S::int8),
    || p::native_attr(&np::funcs::module(), S::uint16),
    || p::native_attr(&np::funcs::module(), S::int16),
    || p::native_attr(&np::funcs::module(), S::int32),
    || p::native_attr(&np::funcs::module(), S::int64),
    || p::native_attr(&np::funcs::module(), S::uint64),
    || p::native_attr(&np::funcs::module(), S::float32),
    || p::native_attr(&np::funcs::module(), S::float64),
    || p::big_int("18446744073709551616"),
    || p::native_attr(&np::funcs::module(), S::ndarray),
    || Val::str("; "),
    || Val::str("["),
    || Val::str("]"),
    || p::native_attr(&np::funcs::module(), S::generic),
    || Val::str("ignore"),
    || Val::str("\n"),
    || Val::str("+"),
    || Val::str("-"),
    || Val::str("*"),
    || Val::str("/"),
    || Val::str("//"),
    || Val::str("%"),
    || Val::str("&"),
    || Val::str("|"),
    || Val::str("^"),
    || Val::str("<"),
    || Val::str("<="),
    || Val::str("=="),
    || Val::str("!="),
    || Val::str(">"),
    || Val::str("max"),
    || p::native_attr(&np::funcs::module(), S::maximum),
    || Val::str("min"),
    || p::native_attr(&np::funcs::module(), S::minimum),
    || Val::tuple([Val::Int(2i64), Val::Int(3i64)]),
    || Val::tuple([Val::Int(3i64)]),
    || Val::tuple([Val::Int(2i64), Val::Int(2i64)]),
    || Val::str("neg"),
    || Val::str("inv"),
    || Val::str("abs"),
    || Val::str("pow"),
    || Val::str("pow3"),
    || Val::str("shift"),
    || p::native_attr(&np::funcs::module(), S::floating),
    || p::native_attr(&np::funcs::module(), S::integer),
    || Val::str("round"),
    || Val::str("int"),
    || Val::str("big"),
    || Val::str("text"),
    || Val::str("%.2f"),
    || Val::str("%d"),
    || Val::tuple([Val::Int(2i64), Val::Int(3i64), Val::Int(4i64)]),
    || Val::str("reshape"),
    || Val::tuple([Val::Int(4i64), Val::Int((-1i64))]),
    || Val::tuple([Val::Int(24i64)]),
    || Val::str("bad"),
    || Val::str("t"),
    || Val::str("rot"),
    || Val::str("join"),
    || Val::str("join bad"),
    || Val::str("split"),
    || Val::str("split bad"),
    || Val::str("repeat"),
    || Val::tuple([Val::Int(2i64), Val::Int(1i64)]),
    || Val::tuple([Val::Int(2i64), Val::Int(2i64), Val::Int(1i64)]),
    || Val::str("pad"),
    || Val::tuple([Val::tuple([Val::Int(1i64), Val::Int(0i64)]), Val::tuple([Val::Int(0i64), Val::Int(2i64)])]),
    || Val::str("edge"),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64)]),
    || Val::str("squeeze"),
    || Val::tuple([Val::Int(0i64), Val::Int((-1i64))]),
    || Val::tuple([Val::Ellipsis, Val::None]),
    || Val::str("squeeze bad"),
    || Val::str("broadcast"),
    || Val::str("broadcast bad"),
    || Val::str("zeros"),
    || Val::tuple([Val::Int(2i64)]),
    || p::tval(T::Float),
    || p::tval(T::Int),
    || Val::str("arange"),
    || Val::str("linspace"),
    || Val::str("array"),
    || Val::str("ragged"),
    || Val::str("bytes"),
    || Val::bytes(b"\x01\x02\x03\x04"),
    || Val::str("bytes bad"),
    || Val::bytes(b"\x01\x02\x03"),
    || Val::str("flags"),
    || Val::str("C_CONTIGUOUS"),
    || Val::tuple([Val::Int(4i64), Val::Int(5i64)]),
    || Val::tuple([Val::Int(3i64), Val::Int(4i64), Val::Int(2i64)]),
    || Val::str("slice"),
    || Val::str("step"),
    || Val::str("pair"),
    || Val::str("col"),
    || Val::str("cols"),
    || Val::str("ellipsis"),
    || Val::str("none"),
    || Val::tuple([Val::None, Val::Int(1i64)]),
    || Val::str("list"),
    || Val::str("arrays"),
    || Val::str("rows"),
    || Val::str("mix"),
    || Val::str("grid"),
    || Val::str("mask"),
    || Val::str("row mask"),
    || Val::str("mask col"),
    || Val::str("empty"),
    || Val::str("slice empty"),
    || Val::str("two"),
    || Val::str("get "),
    || Val::str("set "),
    || Val::str("add "),
    || Val::str("a"),
    || Val::str("b"),
    || Val::str("c"),
    || Val::str("d"),
    || Val::str("e"),
    || Val::str("f"),
    || Val::str("g"),
    || Val::str("deep "),
    || Val::str("out"),
    || Val::str("many"),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
    || Val::str("kind"),
    || Val::str("x"),
    || Val::str("mask bad"),
    || Val::str("views"),
    || Val::str("casts"),
    || Val::str("cast bad"),
    || Val::str("value bad"),
    || Val::str("readonly"),
    || Val::bytes(b"\x01\x02"),
    || Val::str("where"),
    || Val::str("iter"),
    || Val::str("contains"),
    || Val::str("truth"),
    || Val::str("take"),
    || Val::tuple([Val::Int(3i64), Val::Int(4i64)]),
    || p::native_attr(&np::funcs::module(), S::r_),
    || {
        Val::tuple([
            Val::tuple([Val::Int(7i64)]),
            Val::tuple([Val::Int(3i64), Val::Int(5i64)]),
            Val::tuple([Val::Int(2i64), Val::Int(3i64), Val::Int(4i64)]),
            Val::tuple([Val::Int(5i64), Val::Int(40i64)]),
        ])
    },
    || Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
    || Val::str("sum "),
    || Val::str("mean "),
    || Val::str("max "),
    || Val::str("any "),
    || Val::str("std "),
    || Val::str("median "),
    || Val::str("arg "),
    || Val::str("sort "),
    || Val::str("stable"),
    || Val::str("unique"),
    || {
        Val::tuple([
            Val::Int(3i64),
            Val::Int(8i64),
            Val::Int(9i64),
            Val::Int(100i64),
            Val::Int(128i64),
            Val::Int(129i64),
            Val::Int(1000i64),
            Val::Int(5000i64),
            Val::Int(20000i64),
        ])
    },
    || {
        Val::tuple([
            Val::None,
            Val::Int(0i64),
            Val::Int(1i64),
            Val::Int(2i64),
            Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
            Val::tuple([Val::Int(1i64), Val::Int(2i64)]),
            Val::tuple([Val::Int(0i64), Val::Int(2i64)]),
        ])
    },
    || Val::tuple([Val::Int(4i64), Val::Int(6i64)]),
    || Val::str("quantile"),
    || p::native_attr(&np::funcs::module(), S::abs),
    || Val::str("empty max"),
    || Val::str("empty sum"),
    || Val::tuple([Val::Int(0i64), Val::Int(3i64)]),
    || Val::str("nan"),
    || p::native_attr(&np::funcs::module(), S::nan),
    || p::native_attr(&np::funcs::module(), S::inf),
    || Val::str("ufunc"),
    || p::native_attr(&np::funcs::module(), S::add),
    || p::native_attr(&np::funcs::module(), S::logical_and),
    || {
        Val::tuple([
            Val::str("sqrt"),
            Val::str("exp"),
            Val::str("floor"),
            Val::str("ceil"),
            Val::str("rint"),
            Val::str("abs"),
            Val::str("square"),
            Val::str("sin"),
            Val::str("cos"),
            Val::str("arctan"),
            Val::str("log"),
        ])
    },
    || Val::str("clip"),
    || Val::str("search"),
    || Val::str("right"),
    || Val::str("isin"),
    || Val::str("exp32"),
    || p::native_attr(&np::funcs::module(), S::exp),
    || Val::str("exp64"),
    || Val::str("sin64"),
    || p::native_attr(&np::funcs::module(), S::sin),
    || p::native_attr(&np::funcs::module(), S::cos),
    || p::native_attr(&np::funcs::module(), S::arctan2),
    || p::native_attr(&np::funcs::module(), S::arcsin),
    || p::native_attr(&np::funcs::module(), S::arccos),
    || Val::str("sin32"),
    || p::native_attr(&np::funcs::module(), S::log),
    || p::native_attr(&np::funcs::module(), S::sqrt),
    || Val::str("sinc"),
    || p::native_attr(&np::funcs::module(), S::power),
    || Val::str("next"),
    || p::native_attr(&np::funcs::module(), S::nextafter),
    || Val::str("bin"),
    || Val::str("divide"),
    || p::native_attr(&np::funcs::module(), S::divide),
    || Val::str("dot"),
    || Val::str("types"),
    || p::native_attr(&np::funcs::module(), S::dtype),
    || Val::str("int64"),
    || p::native_attr(&np::funcs::module(), S::unsignedinteger),
    || Val::str("float32"),
    || Val::str("uint8"),
    || Val::str("half"),
    || p::native_attr(&np::funcs::module(), S::float16),
    || {
        Val::tuple([
            Val::Int(2i64),
            Val::Int(3i64),
            Val::Int(4i64),
            Val::Int(5i64),
            Val::Int(8i64),
            Val::Int(15i64),
            Val::Int(16i64),
            Val::Int(17i64),
            Val::Int(31i64),
            Val::Int(32i64),
            Val::Int(33i64),
            Val::Int(40i64),
            Val::Int(64i64),
            Val::Int(100i64),
        ])
    },
    || Val::str("singular"),
    || p::native_attr(&np::linalg::module(), S::inv),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "TYPES",
    "FLOATS",
    "Numbers",
    "show",
    "attempt",
    "make",
    "operators",
    "scalars",
    "shapes",
    "indexing",
    "folds",
    "functions",
    "blas",
    "run",
];
pub fn Numbers___init___1(mut self_: Val, mut seed: Val) -> R {
    let t2_ = seed.clone();
    p::set_attr(&self_, S::state, t2_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Numbers___init___1__v(a: &mut [Val]) -> R {
    Numbers___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Numbers___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Numbers.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::seed, p::Kind::Normal)],
};
pub fn Numbers_next_3(mut self_: Val) -> R {
    let t4_ = p::modulo(
        &p::add(&p::mul(&p::attr(&self_, S::state)?, 6364136223846793005i64)?, 1442695040888963407i64)?,
        &__k(10),
    )?;
    p::set_attr(&self_, S::state, t4_)?;
    return Ok(p::shr(&p::attr(&self_, S::state)?, 33i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Numbers_next_3__v(a: &mut [Val]) -> R {
    Numbers_next_3(std::mem::take(&mut a[0]))
}
static Numbers_next_3__D: p::FnDef =
    p::FnDef { name: "next", qualname: "Numbers.next", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Numbers_ints_5(mut self_: Val, mut n: Val, mut low: Val, mut high: Val) -> R {
    return Ok({
        let mut v6_: Vec<Val> = vec![];
        let mut it7_ = p::range_iter(&[n.clone()])?;
        while let Some(t8_) = it7_.next()? {
            let mut __ = Val::Unbound;
            __ = t8_;
            v6_.push(p::add(
                &low,
                &p::modulo(&p::call_method(&self_, S::next, Args::default())?, &p::sub(&high, &low)?)?,
            )?);
        }
        Val::list(v6_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Numbers_ints_5__v(a: &mut [Val]) -> R {
    Numbers_ints_5(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Numbers_ints_5__D: p::FnDef = p::FnDef {
    name: "ints",
    qualname: "Numbers.ints",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::n, p::Kind::Normal),
        (S::low, p::Kind::Normal),
        (S::high, p::Kind::Normal),
    ],
};
pub fn Numbers_floats_9(mut self_: Val, mut n: Val, mut scale: Val) -> R {
    return Ok({
        let mut v10_: Vec<Val> = vec![];
        let mut it11_ = p::range_iter(&[n.clone()])?;
        while let Some(t12_) = it11_.next()? {
            let mut __ = Val::Unbound;
            __ = t12_;
            v10_.push(p::mul(
                &p::sub(&p::div(&p::call_method(&self_, S::next, Args::default())?, 1073741824.0f64)?, 1.0f64)?,
                &scale,
            )?);
        }
        Val::list(v10_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Numbers_floats_9__v(a: &mut [Val]) -> R {
    Numbers_floats_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Numbers_floats_9__D: p::FnDef = p::FnDef {
    name: "floats",
    qualname: "Numbers.floats",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal), (S::scale, p::Kind::Normal)],
};
pub fn show(mut v: Val) -> R {
    if p::isinstance(&v, &__k(11))? {
        return Ok({
            let mut s13_ = String::new();
            p::piece(&mut s13_, &p::attr(&v, S::dtype)?, ' ', "")?;
            s13_.push_str(" ");
            p::piece(&mut s13_, &p::attr(&v, S::shape)?, ' ', "")?;
            s13_.push_str(" ");
            p::piece(&mut s13_, &p::call_method(&v, S::tolist, Args::default())?, ' ', "")?;
            Val::str(s13_)
        });
    }
    if (p::is_a(&v, T::List) || p::is_a(&v, T::Tuple)) {
        return Ok(p::add(
            &p::add(
                &__k(13),
                &p::call_method(
                    &__k(12),
                    S::join,
                    Args::from([Val::list({
                        let mut v14_: Vec<Val> = vec![];
                        let mut it15_ = p::iter(&v)?;
                        while let Some(t16_) = it15_.next()? {
                            let mut x = Val::Unbound;
                            x = t16_;
                            v14_.push(show(x.clone())?);
                        }
                        v14_
                    })]),
                )?,
            )?,
            &__k(14),
        )?);
    }
    if p::isinstance(&v, &__k(15))? {
        return Ok({
            let mut s17_ = String::new();
            p::piece(&mut s17_, &p::attr(&Val::Class(p::class_of(&v)), S::__name__)?, ' ', "")?;
            s17_.push_str(" ");
            p::piece(&mut s17_, &p::call_method(&v, S::item, Args::default())?, 'r', "")?;
            s17_.push_str(" ");
            p::piece(&mut s17_, &v, ' ', "")?;
            s17_.push_str(" ");
            p::piece(&mut s17_, &v, 'r', "")?;
            Val::str(s17_)
        });
    }
    return Ok({
        let mut s18_ = String::new();
        p::piece(&mut s18_, &p::attr(&Val::Class(p::class_of(&v)), S::__name__)?, ' ', "")?;
        s18_.push_str(" ");
        p::piece(&mut s18_, &v, 'r', "")?;
        Val::str(s18_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn show__v(a: &mut [Val]) -> R {
    show(std::mem::take(&mut a[0]))
}
static show__D: p::FnDef =
    p::FnDef { name: "show", qualname: "show", module: __NAME, params: &[(S::v, p::Kind::Normal)] };
pub fn show__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&show__D, show__v, vec![]))
}
pub fn attempt(mut name: Val, mut f: Val, mut args: Val, mut kw: Val) -> R {
    let mut e = Val::Unbound;
    let r20_: R<()> = 'try19_: {
        let cm22_ = p::t!('try19_, np::funcs::errstate(Args::default().with(S::all, __k(16))));
        p::t!('try19_, p::enter(&cm22_));
        let f24_ = 'fin23_: {
            p::f!('fin23_, p::builtins::print(Args::from([name.clone(), p::f!('fin23_, show(p::f!('fin23_, p::call(&f, { let mut a25_ = Args::default(); p::f!('fin23_, a25_.extend(&args)); p::f!('fin23_, a25_.extend_kw(&kw)); a25_ }))))])));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::t!('try19_, p::leave(&cm22_, f24_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'try19_ Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r20_ {
        Ok(()) => {}
        Err(e21_) => {
            if e21_.is(T::Exception) {
                e = e21_.val();
                p::builtins::print(Args::from([
                    name.clone(),
                    p::attr(&Val::Class(p::class_of(&e)), S::__name__)?,
                    p::at(&p::call_method(&Val::Str(p::str(&e)?), S::split, Args::from([__k(17)]))?, 0i64)?,
                ]))?;
                e = Val::Unbound;
            } else {
                return Err(e21_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn attempt__v(a: &mut [Val]) -> R {
    attempt(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static attempt__D: p::FnDef = p::FnDef {
    name: "attempt",
    qualname: "attempt",
    module: __NAME,
    params: &[
        (S::name, p::Kind::Normal),
        (S::f, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn attempt__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&attempt__D, attempt__v, vec![]))
}
pub fn make(mut numbers: Val, mut dtype: Val, mut shape: Val) -> R {
    let mut n = Val::Unbound;
    let mut s = Val::Unbound;
    let mut low = Val::Unbound;
    n = Val::Int(1i64);
    let mut it26_ = p::iter(&shape)?;
    'l28_: while let Some(t27_) = it26_.next()? {
        s = t27_;
        p::augment(p::Op::Mul, s.clone(), &mut n)?;
    }
    if p::contains(&__g(1)?, &dtype)? {
        return Ok(p::call_method(
            &np::funcs::array(
                Args::from([p::call_method(&numbers, S::floats, Args::from([n.clone()]))?])
                    .with(S::dtype, dtype.clone()),
            )?,
            S::reshape,
            Args::from([shape.clone()]),
        )?);
    }
    if p::same(&dtype, &__k(0)) {
        return Ok(p::call_method(
            &p::call_method(
                &np::funcs::array(Args::from([p::call_method(
                    &numbers,
                    S::ints,
                    Args::from([n.clone(), Val::Int(0i64), Val::Int(2i64)]),
                )?]))?,
                S::astype,
                Args::from([dtype.clone()]),
            )?,
            S::reshape,
            Args::from([shape.clone()]),
        )?);
    }
    low = Val::Int((if p::contains(&Val::tuple([__k(1), __k(3), __k(7)]), &dtype)? { 0i64 } else { (-100i64) }));
    return Ok(p::call_method(
        &np::funcs::array(
            Args::from([p::call_method(&numbers, S::ints, Args::from([n.clone(), low.clone(), Val::Int(127i64)]))?])
                .with(S::dtype, dtype.clone()),
        )?,
        S::reshape,
        Args::from([shape.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make__v(a: &mut [Val]) -> R {
    make(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static make__D: p::FnDef = p::FnDef {
    name: "make",
    qualname: "make",
    module: __NAME,
    params: &[(S::numbers, p::Kind::Normal), (S::dtype, p::Kind::Normal), (S::shape, p::Kind::Normal)],
};
pub fn make__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&make__D, make__v, vec![]))
}
pub fn operators_lambda_30(mut a: Val, mut b: Val) -> R {
    Ok(p::add(&a, &b)?)
}
fn operators_lambda_30__v(a: &mut [Val]) -> R {
    operators_lambda_30(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_30__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_31(mut a: Val, mut b: Val) -> R {
    Ok(p::sub(&a, &b)?)
}
fn operators_lambda_31__v(a: &mut [Val]) -> R {
    operators_lambda_31(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_31__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_32(mut a: Val, mut b: Val) -> R {
    Ok(p::mul(&a, &b)?)
}
fn operators_lambda_32__v(a: &mut [Val]) -> R {
    operators_lambda_32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_32__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_33(mut a: Val, mut b: Val) -> R {
    Ok(p::div(&a, &b)?)
}
fn operators_lambda_33__v(a: &mut [Val]) -> R {
    operators_lambda_33(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_33__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_34(mut a: Val, mut b: Val) -> R {
    Ok(p::floordiv(&a, &b)?)
}
fn operators_lambda_34__v(a: &mut [Val]) -> R {
    operators_lambda_34(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_34__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_35(mut a: Val, mut b: Val) -> R {
    Ok(p::modulo(&a, &b)?)
}
fn operators_lambda_35__v(a: &mut [Val]) -> R {
    operators_lambda_35(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_35__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_36(mut a: Val, mut b: Val) -> R {
    Ok(p::bitand(&a, &b)?)
}
fn operators_lambda_36__v(a: &mut [Val]) -> R {
    operators_lambda_36(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_36__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_37(mut a: Val, mut b: Val) -> R {
    Ok(p::bitor(&a, &b)?)
}
fn operators_lambda_37__v(a: &mut [Val]) -> R {
    operators_lambda_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_37__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_38(mut a: Val, mut b: Val) -> R {
    Ok(p::bitxor(&a, &b)?)
}
fn operators_lambda_38__v(a: &mut [Val]) -> R {
    operators_lambda_38(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_38__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_39(mut a: Val, mut b: Val) -> R {
    Ok(p::lt_v(&a, &b)?)
}
fn operators_lambda_39__v(a: &mut [Val]) -> R {
    operators_lambda_39(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_39__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_40(mut a: Val, mut b: Val) -> R {
    Ok(p::le_v(&a, &b)?)
}
fn operators_lambda_40__v(a: &mut [Val]) -> R {
    operators_lambda_40(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_40__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_41(mut a: Val, mut b: Val) -> R {
    Ok(p::eq_v(&a, &b)?)
}
fn operators_lambda_41__v(a: &mut [Val]) -> R {
    operators_lambda_41(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_41__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_42(mut a: Val, mut b: Val) -> R {
    Ok(p::ne_v(&a, &b)?)
}
fn operators_lambda_42__v(a: &mut [Val]) -> R {
    operators_lambda_42(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_42__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn operators_lambda_43(mut a: Val, mut b: Val) -> R {
    Ok(p::gt_v(&a, &b)?)
}
fn operators_lambda_43__v(a: &mut [Val]) -> R {
    operators_lambda_43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static operators_lambda_43__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "operators.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
static operators_lambda_68__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
static operators_lambda_69__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
static operators_lambda_70__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
static operators_lambda_71__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
static operators_lambda_72__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
static operators_lambda_73__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "operators.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn operators(mut r: Val) -> R {
    let mut ops = Val::Unbound;
    let mut t = Val::Unbound;
    let mut u = Val::Unbound;
    let a = p::Cell::empty();
    let mut b = Val::Unbound;
    let mut name = Val::Unbound;
    let mut f = Val::Unbound;
    let mut other = Val::Unbound;
    ops = {
        let mut d29_ = p::Dict::with_capacity(16);
        d29_.insert(__k(18), p::Func::plain(&operators_lambda_30__D, operators_lambda_30__v, vec![]))?;
        d29_.insert(__k(19), p::Func::plain(&operators_lambda_31__D, operators_lambda_31__v, vec![]))?;
        d29_.insert(__k(20), p::Func::plain(&operators_lambda_32__D, operators_lambda_32__v, vec![]))?;
        d29_.insert(__k(21), p::Func::plain(&operators_lambda_33__D, operators_lambda_33__v, vec![]))?;
        d29_.insert(__k(22), p::Func::plain(&operators_lambda_34__D, operators_lambda_34__v, vec![]))?;
        d29_.insert(__k(23), p::Func::plain(&operators_lambda_35__D, operators_lambda_35__v, vec![]))?;
        d29_.insert(__k(24), p::Func::plain(&operators_lambda_36__D, operators_lambda_36__v, vec![]))?;
        d29_.insert(__k(25), p::Func::plain(&operators_lambda_37__D, operators_lambda_37__v, vec![]))?;
        d29_.insert(__k(26), p::Func::plain(&operators_lambda_38__D, operators_lambda_38__v, vec![]))?;
        d29_.insert(__k(27), p::Func::plain(&operators_lambda_39__D, operators_lambda_39__v, vec![]))?;
        d29_.insert(__k(28), p::Func::plain(&operators_lambda_40__D, operators_lambda_40__v, vec![]))?;
        d29_.insert(__k(29), p::Func::plain(&operators_lambda_41__D, operators_lambda_41__v, vec![]))?;
        d29_.insert(__k(30), p::Func::plain(&operators_lambda_42__D, operators_lambda_42__v, vec![]))?;
        d29_.insert(__k(31), p::Func::plain(&operators_lambda_43__D, operators_lambda_43__v, vec![]))?;
        d29_.insert(__k(32), __k(33))?;
        d29_.insert(__k(34), __k(35))?;
        Val::dict(d29_)
    };
    let mut it44_ = p::iter(&__g(0)?)?;
    'l46_: while let Some(t45_) = it44_.next()? {
        t = t45_;
        let mut it47_ = p::iter(&__g(0)?)?;
        'l49_: while let Some(t48_) = it47_.next()? {
            u = t48_;
            let t50_ = make(r.clone(), t.clone(), __k(36))?;
            let t51_ = make(r.clone(), u.clone(), __k(37))?;
            a.set(t50_);
            b = t51_;
            let mut it52_ = p::iter(&p::call_method(&ops, S::items, Args::default())?)?;
            'l54_: while let Some(t53_) = it52_.next()? {
                let [t55_, t56_] = p::unpack::<2>(&t53_)?;
                name = t55_;
                f = t56_;
                attempt(
                    {
                        let mut s57_ = String::new();
                        p::piece(&mut s57_, &p::attr(&t, S::__name__)?, ' ', "")?;
                        s57_.push_str(" ");
                        p::piece(&mut s57_, &name, ' ', "")?;
                        s57_.push_str(" ");
                        p::piece(&mut s57_, &p::attr(&u, S::__name__)?, ' ', "")?;
                        Val::str(s57_)
                    },
                    f.clone(),
                    Val::tuple(vec![a.get("a")?, b.clone()]),
                    Val::dict(Default::default()),
                )?;
            }
        }
        let mut it58_ = p::iter(&Val::tuple([
            Val::Int(3i64),
            Val::Int((-2i64)),
            Val::Float(2.5f64),
            Val::Bool(true),
            Val::Int(300i64),
            p::call(&__k(8), Args::from([Val::Float(1.5f64)]))?,
            p::call(&__k(6), Args::from([Val::Int(7i64)]))?,
            p::call(&__k(1), Args::from([Val::Int(200i64)]))?,
            Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
        ]))?;
        'l60_: while let Some(t59_) = it58_.next()? {
            other = t59_;
            a.set(make(r.clone(), t.clone(), __k(37))?);
            let mut it61_ = p::iter(&p::call_method(&ops, S::items, Args::default())?)?;
            'l63_: while let Some(t62_) = it61_.next()? {
                let [t64_, t65_] = p::unpack::<2>(&t62_)?;
                name = t64_;
                f = t65_;
                attempt(
                    {
                        let mut s66_ = String::new();
                        p::piece(&mut s66_, &p::attr(&t, S::__name__)?, ' ', "")?;
                        s66_.push_str(" ");
                        p::piece(&mut s66_, &name, ' ', "")?;
                        s66_.push_str(" ");
                        p::piece(&mut s66_, &other, 'r', "")?;
                        Val::str(s66_)
                    },
                    f.clone(),
                    Val::tuple(vec![a.get("a")?, other.clone()]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    {
                        let mut s67_ = String::new();
                        p::piece(&mut s67_, &other, 'r', "")?;
                        s67_.push_str(" ");
                        p::piece(&mut s67_, &name, ' ', "")?;
                        s67_.push_str(" ");
                        p::piece(&mut s67_, &p::attr(&t, S::__name__)?, ' ', "")?;
                        Val::str(s67_)
                    },
                    f.clone(),
                    Val::tuple(vec![other.clone(), a.get("a")?]),
                    Val::dict(Default::default()),
                )?;
            }
        }
        a.set(make(r.clone(), t.clone(), __k(38))?);
        attempt(
            __k(39),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_68__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::neg(&a.get("a")?)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(40),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_69__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::invert(&a.get("a")?)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(41),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_70__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::builtins::abs(&a.get("a")?)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(42),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_71__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::pow(&a.get("a")?, 2i64)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(43),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_72__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::pow(&a.get("a")?, 3i64)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(44),
            {
                let a = a.clone();
                p::Func::closure(
                    &operators_lambda_73__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(p::shl(&a.get("a")?, 1i64)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn operators__v(a: &mut [Val]) -> R {
    operators(std::mem::take(&mut a[0]))
}
static operators__D: p::FnDef =
    p::FnDef { name: "operators", qualname: "operators", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn operators__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&operators__D, operators__v, vec![]))
}
static scalars_lambda_83__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "scalars.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn scalars_lambda_84() -> R {
    Ok(Val::list(vec![
        p::builtins::round(&p::call(&__k(9), Args::from([Val::Float(2.675f64)]))?, &Val::Int(2i64))?,
        p::builtins::round(&p::call(&__k(8), Args::from([Val::Float(2.5f64)]))?, &Val::Unbound)?,
        p::builtins::round(&p::call(&__k(9), Args::from([Val::Float(3.5f64)]))?, &Val::Unbound)?,
        np::funcs::round(Args::from([Val::Float(2.675f64), Val::Int(2i64)]))?,
        np::funcs::round(Args::from([p::call(&__k(8), Args::from([Val::Float(1.23456f64)]))?, Val::Int(3i64)]))?,
        np::funcs::round(Args::from([Val::Int(1234i64), Val::Int((-2i64))]))?,
    ]))
}
fn scalars_lambda_84__v(a: &mut [Val]) -> R {
    scalars_lambda_84()
}
static scalars_lambda_84__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "scalars.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn scalars_lambda_85() -> R {
    Ok(Val::list(vec![
        p::builtins::to_int(&p::call(&__k(8), Args::from([Val::Float(3.9f64)]))?)?,
        p::builtins::float(&p::call(&__k(2), Args::from([Val::Int(3i64)]))?)?,
        Val::list(p::to_vec(&p::construct(T::Range, Args::from([p::call(&__k(6), Args::from([Val::Int(3i64)]))?]))?)?),
        p::getitem(
            &Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
            &p::call(&__k(6), Args::from([Val::Int(1i64)]))?,
        )?,
        p::builtins::max2(p::call(&__k(9), Args::from([Val::Int(1i64)]))?, Val::Float(2.0f64))?,
        p::builtins::min2(p::call(&__k(8), Args::from([Val::Int(1i64)]))?, Val::Int(2i64))?,
    ]))
}
fn scalars_lambda_85__v(a: &mut [Val]) -> R {
    scalars_lambda_85()
}
static scalars_lambda_85__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "scalars.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn scalars_lambda_86() -> R {
    Ok(p::call(&__k(1), Args::from([Val::Int(300i64)]))?)
}
fn scalars_lambda_86__v(a: &mut [Val]) -> R {
    scalars_lambda_86()
}
static scalars_lambda_86__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "scalars.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn scalars_lambda_87() -> R {
    Ok(Val::list(vec![
        {
            let mut s88_ = String::new();
            p::piece(&mut s88_, &p::call(&__k(9), Args::from([Val::Float(1.5f64)]))?, ' ', ".2f")?;
            Val::str(s88_)
        },
        {
            let mut s89_ = String::new();
            p::piece(&mut s89_, &p::call(&__k(6), Args::from([Val::Int(5i64)]))?, ' ', "03d")?;
            Val::str(s89_)
        },
        Val::Str(p::str(&Val::list(vec![
            p::call(&__k(9), Args::from([Val::Float(1.5f64)]))?,
            p::call(&__k(6), Args::from([Val::Int(2i64)]))?,
        ]))?),
        p::modulo(&__k(51), &p::call(&__k(8), Args::from([Val::Float(2.5f64)]))?)?,
        p::modulo(&__k(52), &p::call(&__k(6), Args::from([Val::Int(4i64)]))?)?,
    ]))
}
fn scalars_lambda_87__v(a: &mut [Val]) -> R {
    scalars_lambda_87()
}
static scalars_lambda_87__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "scalars.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn scalars(mut r: Val) -> R {
    let mut values = Val::Unbound;
    let a = p::Cell::empty();
    let b = p::Cell::empty();
    values = Val::list(vec![
        p::call(&__k(8), Args::from([Val::Float(0.1f64)]))?,
        p::call(&__k(9), Args::from([Val::Float(0.1f64)]))?,
        p::call(&__k(1), Args::from([Val::Int(250i64)]))?,
        p::call(&__k(6), Args::from([Val::Int((-7i64))]))?,
        p::call(&__k(0), Args::from([Val::Bool(true)]))?,
        p::call(&__k(8), Args::from([Val::Float(1e+20f64)]))?,
        p::call(&__k(8), Args::from([Val::Int(16777216i64)]))?,
        p::call(&__k(5), Args::from([Val::Int(5i64)]))?,
    ]);
    let mut it74_ = p::iter(&values)?;
    'l76_: while let Some(t75_) = it74_.next()? {
        a.set(t75_);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&a.get("a")?)?),
            Val::Str(p::str(&a.get("a")?)?),
            {
                let mut s77_ = String::new();
                p::piece(&mut s77_, &a.get("a")?, ' ', "")?;
                Val::str(s77_)
            },
            {
                let mut s78_ = String::new();
                p::piece(&mut s78_, &p::builtins::float(&a.get("a")?)?, ' ', ".3f")?;
                Val::str(s78_)
            },
            Val::Bool(p::truthy(&a.get("a")?)?),
            p::eq_v(p::hash_of(&a.get("a")?)?, p::hash_of(&p::call_method(&a.get("a")?, S::item, Args::default())?)?)?,
            p::attr(&a.get("a")?, S::dtype)?,
            p::attr(&p::attr(&a.get("a")?, S::dtype)?, S::name)?,
            p::attr(&p::attr(&a.get("a")?, S::dtype)?, S::kind)?,
            p::attr(&p::attr(&a.get("a")?, S::dtype)?, S::itemsize)?,
            Val::Bool(p::is_a(&a.get("a")?, T::Float)),
            Val::Bool(p::isinstance(&a.get("a")?, &__k(45))?),
            Val::Bool(p::isinstance(&a.get("a")?, &__k(46))?),
        ]))?;
        let mut it79_ = p::iter(&p::add(&values, &Val::list(vec![Val::Int(2i64), Val::Float(0.5f64)]))?)?;
        'l81_: while let Some(t80_) = it79_.next()? {
            b.set(t80_);
            attempt(
                {
                    let mut s82_ = String::new();
                    p::piece(&mut s82_, &a.get("a")?, 'r', "")?;
                    s82_.push_str(" ");
                    p::piece(&mut s82_, &b.get("b")?, 'r', "")?;
                    Val::str(s82_)
                },
                {
                    let a = a.clone();
                    let b = b.clone();
                    p::Func::closure(
                        &scalars_lambda_83__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            let mut b = b.clone();
                            Ok(Val::list(vec![
                                p::add(&a.get("a")?, &b.get("b")?)?,
                                p::mul(&a.get("a")?, &b.get("b")?)?,
                                p::div(&a.get("a")?, &b.get("b")?)?,
                                (if (!p::isinstance(&a.get("a")?, &__k(0))? || !p::isinstance(&b.get("b")?, &__k(0))?) {
                                    p::sub(&a.get("a")?, &b.get("b")?)?
                                } else {
                                    Val::Int(0i64)
                                }),
                                p::lt_v(&a.get("a")?, &b.get("b")?)?,
                                p::eq_v(&a.get("a")?, &b.get("b")?)?,
                            ]))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?;
        }
    }
    attempt(
        __k(47),
        p::Func::plain(&scalars_lambda_84__D, scalars_lambda_84__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(48),
        p::Func::plain(&scalars_lambda_85__D, scalars_lambda_85__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(49),
        p::Func::plain(&scalars_lambda_86__D, scalars_lambda_86__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(50),
        p::Func::plain(&scalars_lambda_87__D, scalars_lambda_87__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    r = Val::Unbound;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn scalars__v(a: &mut [Val]) -> R {
    scalars(std::mem::take(&mut a[0]))
}
static scalars__D: p::FnDef =
    p::FnDef { name: "scalars", qualname: "scalars", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn scalars__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&scalars__D, scalars__v, vec![]))
}
static shapes_lambda_90__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_91__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_92__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_93__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_94__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_95__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_96__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_97__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_98__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_99() -> R {
    Ok(np::funcs::split(Args::from([np::funcs::arange(Args::from([Val::Int(10i64)]))?, Val::Int(3i64)]))?)
}
fn shapes_lambda_99__v(a: &mut [Val]) -> R {
    shapes_lambda_99()
}
static shapes_lambda_99__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_100__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_101__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_102__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_103__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_104() -> R {
    Ok(Val::list(vec![
        np::funcs::broadcast_to(Args::from([np::funcs::arange(Args::from([Val::Int(3i64)]))?, __k(36)]))?,
        p::mul(
            &p::getitem(
                &np::funcs::arange(Args::from([Val::Int(3i64)]))?,
                &Val::tuple([p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, Val::None]),
            )?,
            &np::funcs::arange(Args::from([Val::Int(4i64)]))?,
        )?,
    ]))
}
fn shapes_lambda_104__v(a: &mut [Val]) -> R {
    shapes_lambda_104()
}
static shapes_lambda_104__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_105() -> R {
    Ok(p::add(&np::funcs::arange(Args::from([Val::Int(3i64)]))?, &np::funcs::arange(Args::from([Val::Int(4i64)]))?)?)
}
fn shapes_lambda_105__v(a: &mut [Val]) -> R {
    shapes_lambda_105()
}
static shapes_lambda_105__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_106__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_107() -> R {
    Ok(Val::list(vec![
        np::funcs::arange(Args::from([Val::Int(5i64)]))?,
        np::funcs::arange(Args::from([Val::Int(2i64), Val::Int(9i64), Val::Int(3i64)]))?,
        np::funcs::arange(Args::from([Val::Int(5i64), Val::Int(0i64), Val::Int((-2i64))]))?,
        np::funcs::arange(Args::from([Val::Int(0i64), Val::Int(1i64), Val::Float(0.1f64)]))?,
        np::funcs::arange(Args::from([Val::Float(3.0f64)]))?,
        np::funcs::arange(Args::from([Val::Int(4i64)]).with(S::dtype, __k(8)))?,
        np::funcs::arange(Args::from([Val::Float(0.5f64), Val::Int(3i64)]))?,
        np::funcs::arange(Args::from([Val::Int(0i64)]))?,
    ]))
}
fn shapes_lambda_107__v(a: &mut [Val]) -> R {
    shapes_lambda_107()
}
static shapes_lambda_107__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_108() -> R {
    Ok(Val::list(vec![
        np::funcs::linspace(Args::from([Val::Int(0i64), Val::Int(1i64), Val::Int(7i64)]))?,
        np::funcs::linspace(Args::from([Val::Int(1i64), Val::Int(10i64), Val::Int(4i64)]).with(S::dtype, __k(80)))?,
        np::funcs::linspace(
            Args::from([Val::Int(0i64), Val::Int(1i64), Val::Int(5i64)]).with(S::endpoint, Val::Bool(false)),
        )?,
        np::funcs::linspace(Args::from([
            Val::list(vec![Val::Int(0i64), Val::Int(1i64)]),
            Val::list(vec![Val::Int(1i64), Val::Int(5i64)]),
            Val::Int(3i64),
        ]))?,
        np::funcs::linspace(Args::from([Val::Int(3i64), Val::Int(3i64), Val::Int(1i64)]))?,
        np::funcs::linspace(Args::from([
            p::call(&__k(8), Args::from([Val::Int(0i64)]))?,
            p::call(&__k(8), Args::from([Val::Int(1i64)]))?,
            Val::Int(3i64),
        ]))?,
    ]))
}
fn shapes_lambda_108__v(a: &mut [Val]) -> R {
    shapes_lambda_108()
}
static shapes_lambda_108__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_109__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_110() -> R {
    Ok(np::funcs::array(Args::from([Val::list(vec![
        Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
        Val::list(vec![Val::Int(3i64)]),
    ])]))?)
}
fn shapes_lambda_110__v(a: &mut [Val]) -> R {
    shapes_lambda_110()
}
static shapes_lambda_110__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_111__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes_lambda_112() -> R {
    Ok(np::funcs::frombuffer(Args::from([__k(88), __k(3)]))?)
}
fn shapes_lambda_112__v(a: &mut [Val]) -> R {
    shapes_lambda_112()
}
static shapes_lambda_112__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
static shapes_lambda_113__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "shapes.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn shapes(mut r: Val) -> R {
    let mut a = Val::Unbound;
    a = make(r.clone(), __k(6), __k(53))?;
    attempt(
        __k(54),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_90__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::call_method(&a, S::reshape, Args::from([Val::Int(6i64), Val::Int(4i64)]))?,
                        p::call_method(
                            &a,
                            S::reshape,
                            Args::from([Val::Int((-1i64)), Val::Int(2i64), Val::Int(6i64)]),
                        )?,
                        p::call_method(&a, S::reshape, Args::from([__k(55)]))?,
                        np::funcs::reshape(Args::from([a.clone(), __k(56)]))?,
                        p::call_method(&a, S::ravel, Args::default())?,
                        p::call_method(&a, S::flatten, Args::default())?,
                        p::attr(&a, S::T)?,
                        p::call_method(&a, S::transpose, Args::from([Val::Int(1i64), Val::Int(0i64), Val::Int(2i64)]))?,
                        p::call_method(&a, S::swapaxes, Args::from([Val::Int(0i64), Val::Int(2i64)]))?,
                        np::funcs::moveaxis(Args::from([a.clone(), Val::Int(0i64), Val::Int((-1i64))]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(57),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_91__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::call_method(&a, S::reshape, Args::from([Val::Int(5i64), Val::Int(5i64)]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(57),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_92__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::call_method(&a, S::reshape, Args::from([Val::Int((-1i64)), Val::Int(7i64)]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(58),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_93__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::call_method(&p::attr(&a, S::T)?, S::reshape, Args::from([Val::Int(4i64), Val::Int(6i64)]))?,
                        p::call_method(
                            &p::call_method(
                                &a,
                                S::transpose,
                                Args::from([Val::Int(2i64), Val::Int(0i64), Val::Int(1i64)]),
                            )?,
                            S::reshape,
                            Args::from([Val::Int((-1i64))]),
                        )?,
                        p::call_method(
                            &p::getitem(
                                &a,
                                &Val::tuple([
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::Int((-1i64))]))?,
                                ]),
                            )?,
                            S::reshape,
                            Args::from([Val::Int(6i64), Val::Int(4i64)]),
                        )?,
                        p::call_method(
                            &p::getitem(
                                &a,
                                &Val::tuple([
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                    p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(3i64), Val::None]))?,
                                ]),
                            )?,
                            S::reshape,
                            Args::from([Val::Int(2i64), Val::Int(6i64)]),
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(59),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_94__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::rot90(Args::from([p::at(&a, 0i64)?]))?,
                        np::funcs::rot90(Args::from([p::at(&a, 0i64)?, Val::Int(2i64)]))?,
                        np::funcs::rot90(Args::from([p::at(&a, 0i64)?, Val::Int((-1i64))]))?,
                        np::funcs::rot90(Args::from([p::at(&a, 0i64)?, Val::Int(5i64)]))?,
                        np::funcs::flip(Args::from([p::at(&a, 0i64)?]))?,
                        np::funcs::flip(Args::from([p::at(&a, 0i64)?, Val::Int(0i64)]))?,
                        np::funcs::roll(Args::from([p::at(&a, 0i64)?, Val::Int(1i64)]))?,
                        np::funcs::roll(
                            Args::from([p::at(&a, 0i64)?, Val::Int((-1i64))]).with(S::axis, Val::Int(1i64)),
                        )?,
                        np::funcs::roll(Args::from([p::at(&a, 0i64)?, Val::Int(2i64)]).with(S::axis, Val::Int(0i64)))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(60),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_95__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::concatenate(
                            Args::from([Val::list(vec![a.clone(), a.clone()])]).with(S::axis, Val::Int(1i64)),
                        )?,
                        np::funcs::concatenate(Args::from([Val::list(vec![
                            p::at(&a, 0i64)?,
                            p::call_method(&p::at(&a, 1i64)?, S::astype, Args::from([__k(8)]))?,
                        ])]))?,
                        np::funcs::stack(Args::from([Val::list(vec![p::at(&a, 0i64)?, p::at(&a, 1i64)?])]))?,
                        np::funcs::stack(
                            Args::from([Val::list(vec![p::at(&a, 0i64)?, p::at(&a, 1i64)?])])
                                .with(S::axis, Val::Int((-1i64))),
                        )?,
                        np::funcs::vstack(Args::from([Val::list(vec![
                            p::at(&p::at(&a, 0i64)?, 0i64)?,
                            p::at(&p::at(&a, 0i64)?, 1i64)?,
                        ])]))?,
                        np::funcs::hstack(Args::from([Val::list(vec![p::at(&a, 0i64)?, p::at(&a, 1i64)?])]))?,
                        np::funcs::column_stack(Args::from([Val::list(vec![
                            p::at(&p::at(&a, 0i64)?, 0i64)?,
                            p::at(&p::at(&a, 0i64)?, 1i64)?,
                        ])]))?,
                        np::funcs::append(Args::from([p::at(&a, 0i64)?, Val::Int(5i64)]))?,
                        np::funcs::append(
                            Args::from([p::at(&a, 0i64)?, p::at(&a, 1i64)?]).with(S::axis, Val::Int(0i64)),
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(61),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_96__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(np::funcs::concatenate(Args::from([Val::list(vec![a.clone(), p::at(&a, 0i64)?])]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(61),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_97__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(np::funcs::concatenate(Args::from([Val::list(vec![
                        p::at(&a, 0i64)?,
                        p::attr(&p::at(&a, 0i64)?, S::T)?,
                    ])]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(62),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_98__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::split(Args::from([a.clone(), Val::Int(3i64)]).with(S::axis, Val::Int(1i64)))?,
                        np::funcs::array_split(Args::from([
                            np::funcs::arange(Args::from([Val::Int(10i64)]))?,
                            Val::Int(3i64),
                        ]))?,
                        np::funcs::split(Args::from([
                            np::funcs::arange(Args::from([Val::Int(10i64)]))?,
                            Val::list(vec![Val::Int(2i64), Val::Int(5i64)]),
                        ]))?,
                        np::funcs::array_split(Args::from([
                            np::funcs::arange(Args::from([Val::Int(2i64)]))?,
                            Val::Int(4i64),
                        ]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(63),
        p::Func::plain(&shapes_lambda_99__D, shapes_lambda_99__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(64),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_100__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::repeat(Args::from([p::at(&a, 0i64)?, Val::Int(2i64)]))?,
                        np::funcs::repeat(
                            Args::from([p::at(&a, 0i64)?, Val::Int(2i64)]).with(S::axis, Val::Int(0i64)),
                        )?,
                        np::funcs::repeat(
                            Args::from([
                                p::at(&a, 0i64)?,
                                Val::list(vec![Val::Int(1i64), Val::Int(0i64), Val::Int(2i64)]),
                            ])
                            .with(S::axis, Val::Int(0i64)),
                        )?,
                        np::funcs::tile(Args::from([p::at(&p::at(&a, 0i64)?, 0i64)?, Val::Int(2i64)]))?,
                        np::funcs::tile(Args::from([p::at(&a, 0i64)?, __k(65)]))?,
                        np::funcs::tile(Args::from([np::funcs::arange(Args::from([Val::Int(2i64)]))?, __k(66)]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(67),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_101__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::pad(Args::from([p::at(&a, 0i64)?, Val::Int(1i64)]))?,
                        np::funcs::pad(
                            Args::from([p::at(&a, 0i64)?, __k(68)]).with(S::constant_values, Val::Int(7i64)),
                        )?,
                        np::funcs::pad(Args::from([p::at(&a, 0i64)?, __k(68)]).with(S::mode, __k(69)))?,
                        np::funcs::pad(Args::from([np::funcs::arange(Args::from([Val::Int(3i64)]))?, __k(70)]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(71),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_102__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::call_method(
                            &p::slice(&a, &Val::None, &Val::Int(1i64), &Val::None)?,
                            S::squeeze,
                            Args::default(),
                        )?,
                        p::attr(
                            &p::call_method(
                                &p::slice(&a, &Val::None, &Val::Int(1i64), &Val::None)?,
                                S::squeeze,
                                Args::from([Val::Int(0i64)]),
                            )?,
                            S::shape,
                        )?,
                        p::attr(&p::getitem(&a, &Val::None)?, S::shape)?,
                        p::attr(
                            &p::getitem(
                                &a,
                                &Val::tuple([
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                    Val::None,
                                    Val::Int(0i64),
                                ]),
                            )?,
                            S::shape,
                        )?,
                        p::attr(&np::funcs::expand_dims(Args::from([a.clone(), Val::Int(1i64)]))?, S::shape)?,
                        p::attr(&np::funcs::expand_dims(Args::from([a.clone(), __k(72)]))?, S::shape)?,
                        p::attr(&p::getitem(&a, &__k(73))?, S::shape)?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(74),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_103__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::call_method(&a, S::squeeze, Args::from([Val::Int(1i64)]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(75),
        p::Func::plain(&shapes_lambda_104__D, shapes_lambda_104__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(76),
        p::Func::plain(&shapes_lambda_105__D, shapes_lambda_105__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(77),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_106__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::zeros(Args::from([Val::Int(3i64)]))?,
                        np::funcs::zeros(Args::from([__k(38), __k(1)]))?,
                        np::funcs::ones(Args::from([__k(70)]))?,
                        np::funcs::full(Args::from([__k(78), Val::Int(7i64)]))?,
                        np::funcs::full(Args::from([__k(78), Val::Float(1.5f64)]).with(S::dtype, __k(8)))?,
                        np::funcs::zeros_like(Args::from([p::at(&a, 0i64)?]))?,
                        np::funcs::ones_like(Args::from([p::at(&a, 0i64)?]).with(S::dtype, __k(79)))?,
                        np::funcs::full_like(Args::from([p::at(&a, 0i64)?, Val::Int(9i64)]))?,
                        np::funcs::eye(Args::from([Val::Int(3i64)]))?,
                        np::funcs::eye(Args::from([Val::Int(2i64), Val::Int(3i64)]).with(S::dtype, __k(80)))?,
                        np::funcs::diag(Args::from([Val::list(vec![Val::Int(1i64), Val::Int(2i64)])]))?,
                        np::funcs::diag(Args::from([p::at(&a, 0i64)?]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(81),
        p::Func::plain(&shapes_lambda_107__D, shapes_lambda_107__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(82),
        p::Func::plain(&shapes_lambda_108__D, shapes_lambda_108__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(83),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_109__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::array(Args::from([Val::list(vec![Val::Int(1i64), Val::Float(2.5f64)])]))?,
                        np::funcs::array(Args::from([Val::list(vec![
                            Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                            Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
                        ])]))?,
                        np::funcs::array(Args::from([Val::list(vec![Val::Bool(true), Val::Bool(false)])]))?,
                        np::funcs::array(Args::from([Val::list(vec![Val::Bool(true), Val::Int(2i64)])]))?,
                        np::funcs::array(Args::from([Val::list(vec![
                            p::call(&__k(8), Args::from([Val::Int(1i64)]))?,
                            p::call(&__k(8), Args::from([Val::Int(2i64)]))?,
                        ])]))?,
                        np::funcs::array(Args::from([Val::list(vec![
                            p::call(&__k(8), Args::from([Val::Int(1i64)]))?,
                            Val::Float(2.0f64),
                        ])]))?,
                        np::funcs::array(Args::from([Val::list(vec![])]))?,
                        np::funcs::array(Args::from([Val::Int(5i64)]))?,
                        np::funcs::array(Args::from([Val::list(vec![Val::list(vec![])])]))?,
                        np::funcs::array(Args::from([Val::list(vec![
                            np::funcs::arange(Args::from([Val::Int(2i64)]))?,
                            np::funcs::arange(Args::from([Val::Int(2i64)]))?,
                        ])]))?,
                        np::funcs::array(Args::from([__k(70)]).with(S::dtype, __k(8)))?,
                        np::funcs::array(
                            Args::from([Val::list(vec![Val::Float(1.7f64), Val::Float((-1.7f64))])])
                                .with(S::dtype, __k(80)),
                        )?,
                        np::funcs::asarray_(Args::from([Val::list(vec![
                            p::at(&p::at(&a, 0i64)?, 0i64)?,
                            p::at(&p::at(&a, 0i64)?, 1i64)?,
                        ])]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(84),
        p::Func::plain(&shapes_lambda_110__D, shapes_lambda_110__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(85),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_111__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::frombuffer(Args::from([__k(86), __k(1)]))?,
                        np::funcs::frombuffer(Args::from([__k(86)]).with(S::dtype, __k(3)))?,
                        np::funcs::frombuffer(Args::from([__k(86), __k(1), Val::Int(2i64), Val::Int(1i64)]))?,
                        p::call_method(
                            &np::funcs::arange(Args::from([Val::Int(3i64)]).with(S::dtype, __k(3)))?,
                            S::tobytes,
                            Args::default(),
                        )?,
                        p::call_method(
                            &p::call_method(&p::attr(&p::at(&a, 0i64)?, S::T)?, S::astype, Args::from([__k(1)]))?,
                            S::tobytes,
                            Args::default(),
                        )?,
                        p::call_method(
                            &np::funcs::arange(Args::from([Val::Int(4i64)]).with(S::dtype, __k(1)))?,
                            S::view,
                            Args::from([__k(3)]),
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(87),
        p::Func::plain(&shapes_lambda_112__D, shapes_lambda_112__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(89),
        {
            let a = a.clone();
            p::Func::closure(
                &shapes_lambda_113__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::getitem(&p::attr(&a, S::flags)?, &__k(90))?,
                        p::attr(&p::attr(&p::attr(&a, S::T)?, S::flags)?, S::c_contiguous)?,
                        p::attr(&p::attr(&p::attr(&a, S::T)?, S::flags)?, S::f_contiguous)?,
                        p::attr(
                            &p::attr(&np::funcs::ascontiguousarray(Args::from([p::attr(&a, S::T)?]))?, S::flags)?,
                            S::c_contiguous,
                        )?,
                        p::attr(&a, S::nbytes)?,
                        p::attr(&a, S::itemsize)?,
                        p::attr(&a, S::size)?,
                        p::attr(&a, S::ndim)?,
                        Val::Int(p::len(&a)?),
                        p::attr(&a, S::strides)?,
                        p::attr(
                            &p::getitem(
                                &a,
                                &Val::tuple([
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::Int(2i64)]))?,
                                ]),
                            )?,
                            S::strides,
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn shapes__v(a: &mut [Val]) -> R {
    shapes(std::mem::take(&mut a[0]))
}
static shapes__D: p::FnDef =
    p::FnDef { name: "shapes", qualname: "shapes", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn shapes__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&shapes__D, shapes__v, vec![]))
}
static indexing_lambda_120__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_put_121__D: p::FnDef =
    p::FnDef { name: "put", qualname: "indexing.<locals>.put", module: __NAME, params: &[(S::v, p::Kind::Normal)] };
static indexing_add_123__D: p::FnDef =
    p::FnDef { name: "add", qualname: "indexing.<locals>.add", module: __NAME, params: &[] };
static indexing_lambda_133__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_134__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_135__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_136__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_137__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_138__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_139__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_140__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_views_141__D: p::FnDef =
    p::FnDef { name: "views", qualname: "indexing.<locals>.views", module: __NAME, params: &[] };
pub fn indexing_casts_152() -> R {
    let mut c = Val::Unbound;
    let mut d = Val::Unbound;
    c = np::funcs::zeros(Args::from([Val::Int(3i64), __k(1)]))?;
    let t153_ = Val::list(vec![Val::Float(1.7f64), Val::Float(2.2f64), Val::Int(255i64)]);
    p::setitem(&c, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t153_)?;
    d = np::funcs::zeros(Args::from([Val::Int(3i64), __k(1)]))?;
    let t154_ = Val::Int(3i64);
    p::setitem(&d, &Val::Int(0i64), t154_)?;
    p::augment(p::Op::Add, Val::Int(250i64), &mut d)?;
    return Ok(Val::list(vec![c.clone(), d.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn indexing_casts_152__v(a: &mut [Val]) -> R {
    indexing_casts_152()
}
static indexing_casts_152__D: p::FnDef =
    p::FnDef { name: "casts", qualname: "indexing.<locals>.casts", module: __NAME, params: &[] };
pub fn indexing_lambda_155() -> R {
    Ok(p::call_method(
        &np::funcs::zeros(Args::from([Val::Int(3i64), __k(1)]))?,
        S::__iadd__,
        Args::from([Val::Float(1.5f64)]),
    )?)
}
fn indexing_lambda_155__v(a: &mut [Val]) -> R {
    indexing_lambda_155()
}
static indexing_lambda_155__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_156__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn indexing_lambda_157() -> R {
    Ok(p::call_method(
        &np::funcs::frombuffer(Args::from([__k(134), __k(1)]))?,
        S::__setitem__,
        Args::from([Val::Int(0i64), Val::Int(1i64)]),
    )?)
}
fn indexing_lambda_157__v(a: &mut [Val]) -> R {
    indexing_lambda_157()
}
static indexing_lambda_157__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_158__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_159__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_166__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_167__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn indexing_lambda_168() -> R {
    Ok(Val::Bool(p::truthy(&np::funcs::array(Args::from([Val::list(vec![Val::Int(3i64)])]))?)?))
}
fn indexing_lambda_168__v(a: &mut [Val]) -> R {
    indexing_lambda_168()
}
static indexing_lambda_168__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
static indexing_lambda_169__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "indexing.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn indexing(mut r: Val) -> R {
    let mut a = Val::Unbound;
    let mut b = Val::Unbound;
    let mut i = Val::Unbound;
    let mut keys = Val::Unbound;
    let mut name = Val::Unbound;
    let k = p::Cell::empty();
    let mut put = Val::Unbound;
    let mut add = Val::Unbound;
    let mut views = Val::Unbound;
    let mut casts = Val::Unbound;
    a = make(r.clone(), __k(6), __k(91))?;
    b = make(r.clone(), __k(9), __k(92))?;
    i = np::funcs::array(Args::from([Val::list(vec![Val::Int(2i64), Val::Int(0i64), Val::Int(3i64)])]))?;
    keys = {
        let mut d114_ = p::Dict::with_capacity(21);
        d114_.insert(__k(48), Val::Int(1i64))?;
        d114_.insert(__k(39), Val::Int((-1i64)))?;
        d114_.insert(__k(93), p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(3i64)]))?)?;
        d114_.insert(__k(94), p::construct(T::Slice, Args::from([Val::None, Val::None, Val::Int((-2i64))]))?)?;
        d114_.insert(__k(95), __k(70))?;
        d114_.insert(__k(96), Val::tuple([p::construct(T::Slice, Args::from([Val::None]))?, Val::Int(1i64)]))?;
        d114_.insert(
            __k(97),
            Val::tuple([
                p::construct(T::Slice, Args::from([Val::None]))?,
                p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(4i64)]))?,
            ]),
        )?;
        d114_.insert(__k(98), Val::tuple([Val::Ellipsis, Val::Int(0i64)]))?;
        d114_.insert(__k(99), __k(100))?;
        d114_.insert(__k(101), Val::list(vec![Val::Int(0i64), Val::Int(2i64)]))?;
        d114_.insert(__k(83), i.clone())?;
        d114_.insert(__k(102), Val::tuple([i.clone(), i.clone()]))?;
        d114_.insert(
            __k(103),
            Val::tuple([i.clone(), p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(3i64)]))?]),
        )?;
        d114_.insert(
            __k(104),
            Val::tuple([
                p::construct(T::Slice, Args::from([Val::None]))?,
                Val::list(vec![Val::Int(0i64), Val::Int(2i64)]),
            ]),
        )?;
        d114_.insert(
            __k(105),
            np::funcs::ix_(Args::from([
                Val::list(vec![Val::Int(0i64), Val::Int(2i64)]),
                Val::list(vec![Val::Int(1i64), Val::Int(3i64)]),
            ]))?,
        )?;
        d114_.insert(__k(106), p::gt_v(&a, 0i64)?)?;
        d114_.insert(
            __k(107),
            p::gt_v(
                &p::getitem(
                    &a,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                        Val::Int(0i64),
                    ]),
                )?,
                0i64,
            )?,
        )?;
        d114_.insert(
            __k(108),
            Val::tuple([
                p::gt_v(
                    &p::getitem(
                        &a,
                        &Val::tuple([
                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                            Val::Int(0i64),
                        ]),
                    )?,
                    0i64,
                )?,
                Val::Int(1i64),
            ]),
        )?;
        d114_.insert(__k(109), Val::list(vec![]))?;
        d114_.insert(__k(110), p::construct(T::Slice, Args::from([Val::Int(3i64), Val::Int(1i64)]))?)?;
        d114_.insert(
            __k(111),
            Val::tuple([
                p::getitem(
                    &i,
                    &Val::tuple([p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, Val::None]),
                )?,
                np::funcs::array(Args::from([Val::list(vec![Val::Int(0i64), Val::Int(1i64)])]))?,
            ]),
        )?;
        Val::dict(d114_)
    };
    let mut it115_ = p::iter(&p::call_method(&keys, S::items, Args::default())?)?;
    'l117_: while let Some(t116_) = it115_.next()? {
        let [t118_, t119_] = p::unpack::<2>(&t116_)?;
        name = t118_;
        k.set(t119_);
        attempt(
            p::add(&__k(112), &name)?,
            {
                let a = a.clone();
                let k = k.clone();
                p::Func::closure(
                    &indexing_lambda_120__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        let mut k = k.clone();
                        Ok(p::getitem(&a, &k.get("k")?)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        put = {
            let a = a.clone();
            let k = k.clone();
            p::Func::closure(
                &indexing_put_121__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    let mut k = k.clone();
                    let mut v = std::mem::take(&mut a__[0]);
                    let mut c = Val::Unbound;
                    c = p::call_method(&a, S::copy, Args::default())?;
                    let t122_ = v.clone();
                    p::setitem(&c, &k.get("k")?, t122_)?;
                    return Ok(c.clone());
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
        attempt(
            p::add(&__k(113), &name)?,
            put.clone(),
            Val::tuple(vec![Val::Int(7i64)]),
            Val::dict(Default::default()),
        )?;
        attempt(
            p::add(&__k(113), &name)?,
            put.clone(),
            Val::tuple(vec![Val::Float(2.9f64)]),
            Val::dict(Default::default()),
        )?;
        add = {
            let a = a.clone();
            let k = k.clone();
            p::Func::closure(
                &indexing_add_123__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    let mut k = k.clone();
                    let mut c = Val::Unbound;
                    c = p::call_method(&a, S::astype, Args::from([__k(9)]))?;
                    let t124_ = c.clone();
                    let t125_ = k.get("k")?;
                    let t126_ = p::getitem(&t124_, &t125_)?;
                    let t126_ = p::inplace(p::Op::Add, &t126_, 1.5f64)?;
                    p::setitem(&t124_, &t125_, t126_)?;
                    return Ok(c.clone());
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
        attempt(p::add(&__k(114), &name)?, add.clone(), Val::tuple([]), Val::dict(Default::default()))?;
    }
    let mut it127_ = p::iter(&p::call_method(
        &{
            let mut d129_ = p::Dict::with_capacity(7);
            d129_.insert(
                __k(115),
                Val::tuple([Val::Int(0i64), Val::list(vec![Val::Int(1i64), Val::Int(2i64)]), Val::Int(1i64)]),
            )?;
            d129_.insert(
                __k(116),
                Val::tuple([
                    Val::list(vec![Val::Int(0i64), Val::Int(1i64)]),
                    p::construct(T::Slice, Args::from([Val::None]))?,
                    Val::list(vec![Val::Int(1i64), Val::Int(0i64)]),
                ]),
            )?;
            d129_.insert(
                __k(117),
                Val::tuple([
                    p::construct(T::Slice, Args::from([Val::None]))?,
                    Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                    p::construct(T::Slice, Args::from([Val::None]))?,
                ]),
            )?;
            d129_.insert(
                __k(118),
                Val::tuple([
                    p::construct(T::Slice, Args::from([Val::None]))?,
                    Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                    Val::list(vec![Val::Int(0i64), Val::Int(1i64)]),
                ]),
            )?;
            d129_.insert(
                __k(119),
                p::gt_v(
                    &p::getitem(
                        &b,
                        &Val::tuple([
                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                            Val::Int(0i64),
                        ]),
                    )?,
                    0i64,
                )?,
            )?;
            d129_.insert(__k(120), Val::tuple([Val::Ellipsis, Val::list(vec![Val::Int(1i64), Val::Int(0i64)])]))?;
            d129_.insert(
                __k(121),
                Val::tuple([
                    Val::Int(0i64),
                    p::construct(T::Slice, Args::from([Val::None]))?,
                    Val::list(vec![Val::Int(1i64), Val::Int(0i64)]),
                ]),
            )?;
            Val::dict(d129_)
        },
        S::items,
        Args::default(),
    )?)?;
    'l130_: while let Some(t128_) = it127_.next()? {
        let [t131_, t132_] = p::unpack::<2>(&t128_)?;
        name = t131_;
        k.set(t132_);
        attempt(
            p::add(&__k(122), &name)?,
            {
                let b = b.clone();
                let k = k.clone();
                p::Func::closure(
                    &indexing_lambda_133__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut b = b.clone();
                        let mut k = k.clone();
                        Ok(p::getitem(&b, &k.get("k")?)?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
    }
    attempt(
        __k(123),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_134__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::at(&a, 9i64)?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(123),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_135__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(
                        &a,
                        &Val::tuple([
                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                            Val::Int(9i64),
                        ]),
                    )?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(123),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_136__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(&a, &Val::list(vec![Val::Int(0i64), Val::Int(9i64)]))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(124),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_137__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(&a, &__k(125))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(126),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_138__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(&a, &Val::Float(1.5f64))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(126),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_139__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(&a, &__k(127))?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(128),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_140__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::getitem(
                        &a,
                        &np::funcs::array(Args::from([Val::list(vec![Val::Bool(true), Val::Bool(false)])]))?,
                    )?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    views = {
        let a = a.clone();
        p::Func::closure(
            &indexing_views_141__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut a = a.clone();
                let mut c = Val::Unbound;
                let mut d = Val::Unbound;
                let mut e = Val::Unbound;
                c = p::call_method(&a, S::copy, Args::default())?;
                d = p::getitem(
                    &c,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int(3i64), Val::None]))?,
                        p::construct(T::Slice, Args::from([Val::None, Val::None, Val::Int(2i64)]))?,
                    ]),
                )?;
                let t142_ = Val::Int(0i64);
                p::setitem(&d, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t142_)?;
                let t143_ = Val::Int(9i64);
                p::setitem(&p::attr(&c, S::T)?, &Val::Int(0i64), t143_)?;
                let t144_ = p::getitem(
                    &c,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                        p::construct(T::Slice, Args::from([Val::Int(1i64), Val::None, Val::None]))?,
                    ]),
                )?;
                let t145_ = Val::tuple([
                    p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                    Val::Int(0i64),
                ]);
                let t146_ = p::getitem(&t144_, &t145_)?;
                let t146_ = p::inplace(p::Op::Mul, &t146_, 2i64)?;
                p::setitem(&t144_, &t145_, t146_)?;
                let t147_ = Val::Int(77i64);
                p::setitem(&p::call_method(&c, S::reshape, Args::from([Val::Int((-1i64))]))?, &Val::Int(3i64), t147_)?;
                e = p::at(&c, 0i64)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut e)?;
                let t148_ = Val::Int((-1i64));
                p::setitem(&e, &p::gt_v(&e, 5i64)?, t148_)?;
                let t149_ = p::at(&c, 0i64)?;
                p::setitem(&c, &Val::Int(3i64), t149_)?;
                let t150_ = Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64), Val::Int(4i64)]);
                p::setitem(
                    &c,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                        Val::Int(0i64),
                    ]),
                    t150_,
                )?;
                let t151_ = p::getitem(
                    &c,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::None, Val::Int((-1i64)), Val::None]))?,
                        p::construct(T::Slice, Args::from([Val::None, Val::Int((-1i64)), Val::None]))?,
                    ]),
                )?;
                p::setitem(
                    &c,
                    &Val::tuple([
                        p::construct(T::Slice, Args::from([Val::Int(1i64), Val::None, Val::None]))?,
                        p::construct(T::Slice, Args::from([Val::Int(1i64), Val::None, Val::None]))?,
                    ]),
                    t151_,
                )?;
                return Ok(c.clone());
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    attempt(__k(129), views.clone(), Val::tuple([]), Val::dict(Default::default()))?;
    casts = p::Func::plain(&indexing_casts_152__D, indexing_casts_152__v, vec![]);
    attempt(__k(130), casts.clone(), Val::tuple([]), Val::dict(Default::default()))?;
    attempt(
        __k(131),
        p::Func::plain(&indexing_lambda_155__D, indexing_lambda_155__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(132),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_156__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::call_method(
                        &a,
                        S::__setitem__,
                        Args::from([
                            p::construct(T::Slice, Args::from([Val::None]))?,
                            Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                        ]),
                    )?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(133),
        p::Func::plain(&indexing_lambda_157__D, indexing_lambda_157__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(135),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_158__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::where_(Args::from([p::gt_v(&a, 0i64)?]))?,
                        np::funcs::where_(Args::from([p::gt_v(&a, 0i64)?, a.clone(), Val::Int(0i64)]))?,
                        np::funcs::where_(Args::from([p::gt_v(&a, 0i64)?, Val::Float(1.5f64), a.clone()]))?,
                        np::funcs::where_(Args::from([p::gt_v(&p::at(&a, 0i64)?, 0i64)?, a.clone(), p::neg(&a)?]))?,
                        np::funcs::where_(Args::from([Val::Bool(true), Val::Int(1i64), Val::Int(2i64)]))?,
                        np::funcs::nonzero(Args::from([p::gt_v(&p::at(&a, 0i64)?, 0i64)?]))?,
                        np::funcs::flatnonzero(Args::from([p::gt_v(&a, 50i64)?]))?,
                        np::funcs::argwhere(Args::from([p::gt_v(&a, 50i64)?]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(136),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_159__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(p::add(
                        &{
                            let mut v160_: Vec<Val> = vec![];
                            let mut it161_ = p::iter(&a)?;
                            while let Some(t162_) = it161_.next()? {
                                let mut x = Val::Unbound;
                                x = t162_;
                                v160_.push(x.clone());
                            }
                            Val::list(v160_)
                        },
                        &{
                            let mut v163_: Vec<Val> = vec![];
                            let mut it164_ = p::iter(&p::at(&a, 0i64)?)?;
                            while let Some(t165_) = it164_.next()? {
                                let mut y = Val::Unbound;
                                y = t165_;
                                v163_.push(y.clone());
                            }
                            Val::list(v163_)
                        },
                    )?)
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(137),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_166__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        Val::Bool(p::contains(&a, &p::at(&p::at(&a, 0i64)?, 0i64)?)?),
                        Val::Bool(p::contains(&a, &Val::Int(1000i64))?),
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(138),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_167__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::Bool(p::truthy(&a)?))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(138),
        p::Func::plain(&indexing_lambda_168__D, indexing_lambda_168__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(139),
        {
            let a = a.clone();
            p::Func::closure(
                &indexing_lambda_169__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::call_method(&a, S::take, Args::from([Val::list(vec![Val::Int(0i64), Val::Int(1i64)])]))?,
                        p::call_method(
                            &a,
                            S::take,
                            Args::from([Val::list(vec![Val::Int(0i64), Val::Int(1i64)])]).with(S::axis, Val::Int(1i64)),
                        )?,
                        np::funcs::unravel_index(Args::from([Val::Int(7i64), __k(140)]))?,
                        p::getitem(
                            &__k(141),
                            &Val::tuple([
                                Val::Int(1i64),
                                p::construct(T::Slice, Args::from([Val::Int(2i64), Val::Int(5i64), Val::None]))?,
                                Val::list(vec![Val::Int(7i64), Val::Int(8i64)]),
                            ]),
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn indexing__v(a: &mut [Val]) -> R {
    indexing(std::mem::take(&mut a[0]))
}
static indexing__D: p::FnDef =
    p::FnDef { name: "indexing", qualname: "indexing", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn indexing__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&indexing__D, indexing__v, vec![]))
}
static folds_lambda_180__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_181__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_182__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_183__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_184__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_185__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_186__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_187__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_188__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_197__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_202__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_203__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn folds_lambda_204() -> R {
    Ok(p::call_method(&np::funcs::zeros(Args::from([Val::Int(0i64)]))?, S::max, Args::default())?)
}
fn folds_lambda_204__v(a: &mut [Val]) -> R {
    folds_lambda_204()
}
static folds_lambda_204__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn folds_lambda_205() -> R {
    Ok(Val::list(vec![
        p::call_method(&np::funcs::zeros(Args::from([Val::Int(0i64)]))?, S::sum, Args::default())?,
        p::call_method(
            &np::funcs::zeros(Args::from([__k(161)]))?,
            S::sum,
            Args::default().with(S::axis, Val::Int(0i64)),
        )?,
        p::call_method(
            &np::funcs::zeros(Args::from([Val::Int(0i64)]))?,
            S::max,
            Args::default().with(S::initial, Val::Int(3i64)),
        )?,
        p::call_method(&np::funcs::array(Args::from([Val::list(vec![])]))?, S::any, Args::default())?,
    ]))
}
fn folds_lambda_205__v(a: &mut [Val]) -> R {
    folds_lambda_205()
}
static folds_lambda_205__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn folds_lambda_206() -> R {
    Ok(Val::list(vec![
        np::funcs::max(Args::from([Val::list(vec![Val::Float(1.0f64), __k(163)])]))?,
        np::funcs::median(Args::from([Val::list(vec![Val::Float(1.0f64), __k(163)])]))?,
        np::funcs::sort(Args::from([Val::list(vec![Val::Float(2.0f64), __k(163), Val::Float(1.0f64)])]))?,
        np::funcs::isnan(Args::from([Val::list(vec![Val::Float(1.0f64), __k(163)])]))?,
        np::funcs::isfinite(Args::from([Val::list(vec![Val::Float(1.0f64), __k(164)])]))?,
        np::funcs::unique(Args::from([Val::list(vec![__k(163), Val::Float(1.0f64), __k(163)])]))?,
    ]))
}
fn folds_lambda_206__v(a: &mut [Val]) -> R {
    folds_lambda_206()
}
static folds_lambda_206__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
static folds_lambda_207__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "folds.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn folds(mut r: Val) -> R {
    let t = p::Cell::empty();
    let mut shape = Val::Unbound;
    let a = p::Cell::empty();
    let mut axes = Val::Unbound;
    let axis = p::Cell::empty();
    let mut name = Val::Unbound;
    let mut n = Val::Unbound;
    let mut it170_ = p::iter(&__g(0)?)?;
    'l172_: while let Some(t171_) = it170_.next()? {
        t.set(t171_);
        let mut it173_ = p::iter(&__k(142))?;
        'l175_: while let Some(t174_) = it173_.next()? {
            shape = t174_;
            a.set(make(r.clone(), t.get("t")?, shape.clone())?);
            axes = p::add(
                &Val::list(vec![Val::None, Val::Int(0i64), Val::Int((-1i64))]),
                &(if p::gt(p::len(&shape)?, 1i64)? {
                    Val::list(vec![Val::Int(1i64), __k(143)])
                } else {
                    Val::list(vec![])
                }),
            )?;
            let mut it176_ = p::iter(&axes)?;
            'l178_: while let Some(t177_) = it176_.next()? {
                axis.set(t177_);
                name = {
                    let mut s179_ = String::new();
                    p::piece(&mut s179_, &p::attr(&t.get("t")?, S::__name__)?, ' ', "")?;
                    s179_.push_str(" ");
                    p::piece(&mut s179_, &shape, ' ', "")?;
                    s179_.push_str(" ");
                    p::piece(&mut s179_, &axis.get("axis")?, ' ', "")?;
                    Val::str(s179_)
                };
                attempt(
                    p::add(&__k(144), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        p::Func::closure(
                            &folds_lambda_180__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                Ok(Val::list(vec![
                                    p::call_method(
                                        &a.get("a")?,
                                        S::sum,
                                        Args::default().with(S::axis, axis.get("axis")?),
                                    )?,
                                    p::attr(
                                        &np::funcs::sum(
                                            Args::from([a.get("a")?])
                                                .with(S::axis, axis.get("axis")?)
                                                .with(S::keepdims, Val::Bool(true)),
                                        )?,
                                        S::shape,
                                    )?,
                                ]))
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    p::add(&__k(145), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        p::Func::closure(
                            &folds_lambda_181__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                Ok(p::call_method(
                                    &a.get("a")?,
                                    S::mean,
                                    Args::default().with(S::axis, axis.get("axis")?),
                                )?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    p::add(&__k(146), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        let t = t.clone();
                        p::Func::closure(
                            &folds_lambda_182__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                let mut t = t.clone();
                                Ok(Val::list(vec![
                                    p::call_method(
                                        &a.get("a")?,
                                        S::max,
                                        Args::default().with(S::axis, axis.get("axis")?),
                                    )?,
                                    p::call_method(
                                        &a.get("a")?,
                                        S::min,
                                        Args::default().with(S::axis, axis.get("axis")?),
                                    )?,
                                    (if !p::same(&t.get("t")?, &__k(0)) {
                                        np::funcs::ptp(Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?))?
                                    } else {
                                        Val::Int(0i64)
                                    }),
                                ]))
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    p::add(&__k(147), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        p::Func::closure(
                            &folds_lambda_183__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                Ok(Val::list(vec![
                                    p::call_method(
                                        &a.get("a")?,
                                        S::any,
                                        Args::default().with(S::axis, axis.get("axis")?),
                                    )?,
                                    np::funcs::all(Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?))?,
                                    np::funcs::count_nonzero(
                                        Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?),
                                    )?,
                                ]))
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    p::add(&__k(148), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        p::Func::closure(
                            &folds_lambda_184__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                Ok(p::call_method(
                                    &a.get("a")?,
                                    S::std,
                                    Args::default().with(S::axis, axis.get("axis")?),
                                )?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    p::add(&__k(149), &name)?,
                    {
                        let a = a.clone();
                        let axis = axis.clone();
                        let t = t.clone();
                        p::Func::closure(
                            &folds_lambda_185__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut axis = axis.clone();
                                let mut t = t.clone();
                                Ok((if !p::same(&t.get("t")?, &__k(0)) {
                                    np::funcs::median(Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?))?
                                } else {
                                    Val::Int(0i64)
                                }))
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                if !p::is_a(&axis.get("axis")?, T::Tuple) {
                    attempt(
                        p::add(&__k(150), &name)?,
                        {
                            let a = a.clone();
                            let axis = axis.clone();
                            p::Func::closure(
                                &folds_lambda_186__D,
                                move |this__: &Val, a__: &mut [Val]| -> R {
                                    let mut a = a.clone();
                                    let mut axis = axis.clone();
                                    Ok(Val::list(vec![
                                        p::call_method(
                                            &a.get("a")?,
                                            S::argmax,
                                            Args::default().with(S::axis, axis.get("axis")?),
                                        )?,
                                        p::call_method(
                                            &a.get("a")?,
                                            S::argmin,
                                            Args::default().with(S::axis, axis.get("axis")?),
                                        )?,
                                        np::funcs::cumsum(Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?))?,
                                    ]))
                                },
                                vec![],
                            )
                        },
                        Val::tuple([]),
                        Val::dict(Default::default()),
                    )?;
                    if !axis.get("axis")?.is_none() {
                        attempt(
                            p::add(&__k(151), &name)?,
                            {
                                let a = a.clone();
                                let axis = axis.clone();
                                p::Func::closure(
                                    &folds_lambda_187__D,
                                    move |this__: &Val, a__: &mut [Val]| -> R {
                                        let mut a = a.clone();
                                        let mut axis = axis.clone();
                                        Ok(Val::list(vec![
                                            np::funcs::sort(
                                                Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?),
                                            )?,
                                            np::funcs::argsort(
                                                Args::from([a.get("a")?])
                                                    .with(S::axis, axis.get("axis")?)
                                                    .with(S::kind, __k(152)),
                                            )?,
                                            np::funcs::diff(
                                                Args::from([a.get("a")?]).with(S::axis, axis.get("axis")?),
                                            )?,
                                        ]))
                                    },
                                    vec![],
                                )
                            },
                            Val::tuple([]),
                            Val::dict(Default::default()),
                        )?;
                    }
                }
            }
            attempt(
                __k(153),
                {
                    let a = a.clone();
                    p::Func::closure(
                        &folds_lambda_188__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            Ok(Val::list({
                                let mut v189_: Vec<Val> = vec![];
                                v189_.push(np::funcs::unique(Args::from([a.get("a")?]))?);
                                p::extend_vec(
                                    &mut v189_,
                                    &np::funcs::unique(
                                        Args::from([a.get("a")?]).with(S::return_inverse, Val::Bool(true)),
                                    )?,
                                )?;
                                p::extend_vec(
                                    &mut v189_,
                                    &np::funcs::unique(
                                        Args::from([a.get("a")?]).with(S::return_counts, Val::Bool(true)),
                                    )?,
                                )?;
                                v189_
                            }))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?;
        }
    }
    let mut it190_ = p::iter(&__g(1)?)?;
    'l192_: while let Some(t191_) = it190_.next()? {
        t.set(t191_);
        let mut it193_ = p::iter(&__k(154))?;
        'l195_: while let Some(t194_) = it193_.next()? {
            n = t194_;
            a.set(np::funcs::array(
                Args::from([p::call_method(&r, S::floats, Args::from([n.clone(), Val::Float(1.0f64)]))?])
                    .with(S::dtype, t.get("t")?),
            )?);
            attempt(
                {
                    let mut s196_ = String::new();
                    s196_.push_str("long ");
                    p::piece(&mut s196_, &p::attr(&t.get("t")?, S::__name__)?, ' ', "")?;
                    s196_.push_str(" ");
                    p::piece(&mut s196_, &n, ' ', "")?;
                    Val::str(s196_)
                },
                {
                    let a = a.clone();
                    p::Func::closure(
                        &folds_lambda_197__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            Ok(Val::list(vec![
                                p::call_method(&a.get("a")?, S::sum, Args::default())?,
                                p::call_method(&a.get("a")?, S::mean, Args::default())?,
                                p::call_method(&a.get("a")?, S::std, Args::default())?,
                                np::funcs::median(Args::from([a.get("a")?]))?,
                                p::call_method(
                                    &p::slice(&a.get("a")?, &Val::None, &Val::None, &Val::Int(2i64))?,
                                    S::sum,
                                    Args::default(),
                                )?,
                                p::call_method(
                                    &p::slice(&a.get("a")?, &Val::None, &Val::None, &Val::Int((-1i64)))?,
                                    S::sum,
                                    Args::default(),
                                )?,
                                p::call_method(&a.get("a")?, S::sum, Args::default().with(S::dtype, __k(9)))?,
                                p::call_method(&a.get("a")?, S::sum, Args::default().with(S::dtype, __k(8)))?,
                            ]))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?;
        }
        a.set(p::call_method(
            &np::funcs::array(
                Args::from([p::call_method(&r, S::floats, Args::from([Val::Int(6000i64), Val::Float(1.0f64)]))?])
                    .with(S::dtype, t.get("t")?),
            )?,
            S::reshape,
            Args::from([Val::Int(20i64), Val::Int(30i64), Val::Int(10i64)]),
        )?);
        let mut it198_ = p::iter(&__k(155))?;
        'l200_: while let Some(t199_) = it198_.next()? {
            axis.set(t199_);
            attempt(
                {
                    let mut s201_ = String::new();
                    s201_.push_str("deep ");
                    p::piece(&mut s201_, &p::attr(&t.get("t")?, S::__name__)?, ' ', "")?;
                    s201_.push_str(" ");
                    p::piece(&mut s201_, &axis.get("axis")?, ' ', "")?;
                    Val::str(s201_)
                },
                {
                    let a = a.clone();
                    let axis = axis.clone();
                    p::Func::closure(
                        &folds_lambda_202__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            let mut axis = axis.clone();
                            Ok(Val::list(vec![
                                p::call_method(&a.get("a")?, S::sum, Args::default().with(S::axis, axis.get("axis")?))?,
                                p::call_method(
                                    &p::attr(&a.get("a")?, S::T)?,
                                    S::sum,
                                    Args::default().with(S::axis, axis.get("axis")?),
                                )?,
                                p::call_method(
                                    &p::call_method(
                                        &a.get("a")?,
                                        S::transpose,
                                        Args::from([Val::Int(1i64), Val::Int(0i64), Val::Int(2i64)]),
                                    )?,
                                    S::mean,
                                    Args::default().with(S::axis, axis.get("axis")?),
                                )?,
                                p::call_method(
                                    &p::getitem(
                                        &a.get("a")?,
                                        &Val::tuple([
                                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?,
                                            p::construct(T::Slice, Args::from([Val::None, Val::None, Val::Int(3i64)]))?,
                                        ]),
                                    )?,
                                    S::sum,
                                    Args::default().with(S::axis, axis.get("axis")?),
                                )?,
                            ]))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?;
        }
    }
    a.set(make(r.clone(), __k(9), __k(156))?);
    attempt(
        __k(157),
        {
            let a = a.clone();
            p::Func::closure(
                &folds_lambda_203__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        np::funcs::quantile(Args::from([a.get("a")?, Val::Float(0.3f64)]))?,
                        np::funcs::quantile(
                            Args::from([
                                a.get("a")?,
                                Val::list(vec![Val::Float(0.25f64), Val::Float(0.5f64), Val::Float(0.9f64)]),
                            ])
                            .with(S::axis, Val::Int(0i64)),
                        )?,
                        np::funcs::percentile(Args::from([a.get("a")?, Val::Int(75i64)]))?,
                        np::funcs::quantile(Args::from([
                            p::call_method(&a.get("a")?, S::astype, Args::from([__k(8)]))?,
                            Val::Float(0.7f64),
                        ]))?,
                        np::funcs::average(
                            Args::from([a.get("a")?]).with(S::weights, p::call(&__k(158), Args::from([a.get("a")?]))?),
                        )?,
                        np::funcs::average(Args::from([p::at(&a.get("a")?, 0i64)?]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(159),
        p::Func::plain(&folds_lambda_204__D, folds_lambda_204__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(160),
        p::Func::plain(&folds_lambda_205__D, folds_lambda_205__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(162),
        p::Func::plain(&folds_lambda_206__D, folds_lambda_206__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(165),
        {
            let a = a.clone();
            p::Func::closure(
                &folds_lambda_207__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut a = a.clone();
                    Ok(Val::list(vec![
                        p::call_method(&__k(166), S::reduce, Args::from([a.get("a")?]).with(S::axis, Val::Int(1i64)))?,
                        p::call_method(&__k(33), S::accumulate, Args::from([p::at(&a.get("a")?, 0i64)?]))?,
                        p::call_method(&__k(33), S::reduce, Args::from([a.get("a")?]))?,
                        p::call_method(
                            &__k(167),
                            S::reduce,
                            Args::from([p::gt_v(&a.get("a")?, 0i64)?]).with(S::axis, Val::Int(0i64)),
                        )?,
                        np::funcs::outer(Args::from([
                            Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                            Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
                        ]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn folds__v(a: &mut [Val]) -> R {
    folds(std::mem::take(&mut a[0]))
}
static folds__D: p::FnDef =
    p::FnDef { name: "folds", qualname: "folds", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn folds__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&folds__D, folds__v, vec![]))
}
static functions_lambda_215__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_216__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_217__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_218__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_219__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_220__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
static functions_lambda_221__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_222() -> R {
    Ok(Val::list(vec![
        p::call(
            &__k(188),
            Args::from([
                p::call(&__k(8), Args::from([Val::Int(1i64)]))?,
                p::call(&__k(8), Args::from([Val::Int(2i64)]))?,
            ]),
        )?,
        p::call(&__k(188), Args::from([Val::Float(1.0f64), Val::Float(0.0f64)]))?,
        p::call(
            &__k(188),
            Args::from([
                np::funcs::array(Args::from([Val::list(vec![Val::Float(0.0f64), Val::Float((-1.0f64))])]))?,
                Val::Float(5.0f64),
            ]),
        )?,
    ]))
}
fn functions_lambda_222__v(a: &mut [Val]) -> R {
    functions_lambda_222()
}
static functions_lambda_222__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_223() -> R {
    Ok(Val::list(vec![
        np::funcs::bincount(Args::from([Val::list(vec![Val::Int(1i64), Val::Int(1i64), Val::Int(3i64)])]))?,
        np::funcs::bincount(
            Args::from([np::funcs::array(Args::from([Val::list(vec![Val::Int(0i64), Val::Int(2i64)]), __k(1)]))?])
                .with(S::minlength, Val::Int(5i64)),
        )?,
        np::funcs::diff(
            Args::from([Val::list(vec![Val::Int(1i64), Val::Int(4i64), Val::Int(9i64)])])
                .with(S::prepend, Val::Int(0i64))
                .with(S::append, Val::Int(20i64)),
        )?,
        np::funcs::diff(Args::from([Val::list(vec![Val::Bool(true), Val::Bool(false), Val::Bool(false)])]))?,
    ]))
}
fn functions_lambda_223__v(a: &mut [Val]) -> R {
    functions_lambda_223()
}
static functions_lambda_223__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_224() -> R {
    Ok(Val::list(vec![
        p::call(
            &__k(191),
            Args::from([
                Val::list(vec![Val::Float(1.0f64), Val::Float(2.0f64)]),
                Val::list(vec![Val::Float(0.0f64), Val::Float(4.0f64)]),
            ])
            .with(S::out, np::funcs::zeros(Args::from([Val::Int(2i64)]))?)
            .with(S::r#where, np::funcs::array(Args::from([Val::list(vec![Val::Bool(false), Val::Bool(true)])]))?),
        )?,
        p::div(
            &np::funcs::array(Args::from([Val::list(vec![
                Val::Float(1.0f64),
                Val::Float((-1.0f64)),
                Val::Float(0.0f64),
            ])]))?,
            0i64,
        )?,
        p::floordiv(&np::funcs::array(Args::from([Val::list(vec![Val::Int(5i64), Val::Int((-5i64))])]))?, 0i64)?,
        p::modulo(&np::funcs::array(Args::from([Val::list(vec![Val::Int(5i64), Val::Int((-5i64))])]))?, 3i64)?,
        p::modulo(&np::funcs::array(Args::from([Val::list(vec![Val::Float(5.5f64), Val::Float((-5.5f64))])]))?, 3i64)?,
        p::floordiv(
            &np::funcs::array(Args::from([Val::list(vec![Val::Float(5.5f64), Val::Float((-5.5f64))])]))?,
            3i64,
        )?,
        p::modulo(&np::funcs::array(Args::from([Val::list(vec![Val::Float(7.5f64)])]))?, (-2i64))?,
    ]))
}
fn functions_lambda_224__v(a: &mut [Val]) -> R {
    functions_lambda_224()
}
static functions_lambda_224__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_225() -> R {
    Ok(Val::list(vec![
        np::funcs::dot(Args::from([
            Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
            Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
        ]))?,
        np::funcs::dot(Args::from([
            np::funcs::array(Args::from([Val::list(vec![
                Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
            ])]))?,
            Val::list(vec![Val::Int(1i64), Val::Int(1i64)]),
        ]))?,
        p::matmul(
            &np::funcs::array(Args::from([Val::list(vec![
                Val::list(vec![Val::Int(1i64), Val::Int(2i64)]),
                Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
            ])]))?,
            &np::funcs::array(Args::from([Val::list(vec![
                Val::list(vec![Val::Int(0i64), Val::Int(1i64)]),
                Val::list(vec![Val::Int(1i64), Val::Int(0i64)]),
            ])]))?,
        )?,
    ]))
}
fn functions_lambda_225__v(a: &mut [Val]) -> R {
    functions_lambda_225()
}
static functions_lambda_225__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_226() -> R {
    Ok(Val::list(vec![
        np::funcs::issubdtype(Args::from([__k(1), __k(46)]))?,
        np::funcs::issubdtype(Args::from([__k(8), __k(45)]))?,
        np::funcs::issubdtype(Args::from([p::call(&__k(194), Args::from([__k(195)]))?, __k(196)]))?,
        p::eq_v(&p::call(&__k(194), Args::from([__k(197)]))?, &__k(8))?,
        p::eq_v(&p::call(&__k(194), Args::from([__k(1)]))?, &__k(198))?,
        p::attr(&np::funcs::iinfo(Args::from([__k(1)]))?, S::max)?,
        p::attr(&np::funcs::iinfo(Args::from([__k(6)]))?, S::min)?,
        p::attr(&np::funcs::iinfo(Args::from([__k(8)]))?, S::eps)?,
        p::eq_v(&p::attr(&np::funcs::array(Args::from([Val::list(vec![Val::Int(1i64)])]))?, S::dtype)?, &__k(80))?,
    ]))
}
fn functions_lambda_226__v(a: &mut [Val]) -> R {
    functions_lambda_226()
}
static functions_lambda_226__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_227() -> R {
    Ok({
        let mut v228_: Vec<Val> = vec![];
        let mut it229_ = p::iter(&Val::tuple([__k(1), __k(2), __k(3), __k(4), __k(5), __k(6)]))?;
        while let Some(t230_) = it229_.next()? {
            let mut t = Val::Unbound;
            t = t230_;
            v228_.push(p::call_method(
                &np::funcs::array(Args::from([Val::list(vec![
                    Val::Float(300.7f64),
                    Val::Float((-1.5f64)),
                    Val::Float(1e+20f64),
                    __k(163),
                ])]))?,
                S::astype,
                Args::from([t.clone()]),
            )?);
        }
        Val::list(v228_)
    })
}
fn functions_lambda_227__v(a: &mut [Val]) -> R {
    functions_lambda_227()
}
static functions_lambda_227__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions_lambda_231() -> R {
    Ok(Val::list(vec![
        np::funcs::array(Args::from([
            Val::list(vec![Val::Float(1.1f64), Val::Float(70000.0f64), Val::Float(1e-08f64)]),
            __k(200),
        ]))?,
        p::add(&np::funcs::array(Args::from([Val::list(vec![Val::Float(0.1f64)]), __k(200)]))?, 1i64)?,
        p::call_method(
            &np::funcs::array(Args::from([Val::list(vec![Val::Int(1i64), Val::Int(2i64)]), __k(200)]))?,
            S::sum,
            Args::default(),
        )?,
    ]))
}
fn functions_lambda_231__v(a: &mut [Val]) -> R {
    functions_lambda_231()
}
static functions_lambda_231__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "functions.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn functions(mut r: Val) -> R {
    let mut t = Val::Unbound;
    let a = p::Cell::empty();
    let mut name = Val::Unbound;
    let f = p::Cell::empty();
    let mut it208_ = p::iter(&Val::tuple([__k(1), __k(6), __k(8), __k(9)]))?;
    'l210_: while let Some(t209_) = it208_.next()? {
        t = t209_;
        a.set(make(r.clone(), t.clone(), __k(140))?);
        let mut it211_ = p::iter(&__k(168))?;
        'l213_: while let Some(t212_) = it211_.next()? {
            name = t212_;
            attempt(
                {
                    let mut s214_ = String::new();
                    p::piece(&mut s214_, &name, ' ', "")?;
                    s214_.push_str(" ");
                    p::piece(&mut s214_, &p::attr(&t, S::__name__)?, ' ', "")?;
                    Val::str(s214_)
                },
                p::builtins::getattr(Args::from([np::funcs::module(), name.clone()]))?,
                Val::tuple(vec![
                    (if p::eq_str(&name, "exp")? {
                        p::div(&p::call(&__k(158), Args::from([a.get("a")?]))?, 10i64)?
                    } else {
                        p::call(&__k(158), Args::from([a.get("a")?]))?
                    }),
                ]),
                Val::dict(Default::default()),
            )?;
        }
        attempt(
            __k(169),
            {
                let a = a.clone();
                p::Func::closure(
                    &functions_lambda_215__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(Val::list(vec![
                            np::funcs::clip(Args::from([a.get("a")?, Val::Int(10i64), Val::Int(50i64)]))?,
                            p::call_method(&a.get("a")?, S::clip, Args::from([Val::Int(0i64), Val::None]))?,
                            p::call_method(&a.get("a")?, S::clip, Args::default().with(S::max, Val::Int(30i64)))?,
                            np::funcs::clip(Args::from([a.get("a")?, Val::Float(10.5f64), Val::Int(50i64)]))?,
                        ]))
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(170),
            {
                let a = a.clone();
                p::Func::closure(
                    &functions_lambda_216__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(Val::list(vec![
                            np::funcs::searchsorted(Args::from([
                                np::funcs::sort(Args::from([p::at(&a.get("a")?, 0i64)?]))?,
                                p::at(&a.get("a")?, 1i64)?,
                            ]))?,
                            np::funcs::searchsorted(
                                Args::from([
                                    np::funcs::sort(Args::from([p::at(&a.get("a")?, 0i64)?]))?,
                                    p::at(&a.get("a")?, 1i64)?,
                                ])
                                .with(S::side, __k(171)),
                            )?,
                            np::funcs::searchsorted(Args::from([
                                Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
                                Val::Int(2i64),
                            ]))?,
                        ]))
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        attempt(
            __k(172),
            {
                let a = a.clone();
                p::Func::closure(
                    &functions_lambda_217__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(Val::list(vec![
                            np::funcs::isin(Args::from([
                                a.get("a")?,
                                Val::list(vec![
                                    p::builtins::to_int(&p::at(&p::at(&a.get("a")?, 0i64)?, 0i64)?)?,
                                    Val::Int(5i64),
                                ]),
                            ]))?,
                            np::funcs::array_equal(Args::from([a.get("a")?, a.get("a")?]))?,
                            np::funcs::array_equal(Args::from([a.get("a")?, p::attr(&a.get("a")?, S::T)?]))?,
                            np::funcs::allclose(Args::from([a.get("a")?, p::add(&a.get("a")?, 1e-09f64)?]))?,
                            np::funcs::isclose(Args::from([a.get("a")?, p::add(&a.get("a")?, 0.001f64)?]))?,
                        ]))
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
    }
    f.set(np::funcs::array(Args::from([
        p::call_method(&r, S::floats, Args::from([Val::Int(400i64), Val::Float(90.0f64)]))?,
        __k(8),
    ]))?);
    attempt(__k(173), __k(174), Val::tuple(vec![f.get("f")?]), Val::dict(Default::default()))?;
    f.set(np::funcs::array(Args::from([
        p::call_method(&r, S::floats, Args::from([Val::Int(400i64), Val::Float(1.0f64)]))?,
        __k(8),
    ]))?);
    attempt(__k(173), __k(174), Val::tuple(vec![f.get("f")?]), Val::dict(Default::default()))?;
    attempt(
        __k(175),
        __k(174),
        Val::tuple(vec![p::mul(&p::call_method(&f.get("f")?, S::astype, Args::from([__k(9)]))?, 20i64)?]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(176),
        {
            let f = f.clone();
            p::Func::closure(
                &functions_lambda_218__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut f = f.clone();
                    Ok(Val::list(vec![
                        p::call(
                            &__k(177),
                            Args::from([p::mul(
                                &p::call_method(&f.get("f")?, S::astype, Args::from([__k(9)]))?,
                                20i64,
                            )?]),
                        )?,
                        p::call(
                            &__k(178),
                            Args::from([p::mul(
                                &p::call_method(&f.get("f")?, S::astype, Args::from([__k(9)]))?,
                                20i64,
                            )?]),
                        )?,
                        p::call(
                            &__k(179),
                            Args::from([
                                p::slice(&f.get("f")?, &Val::None, &Val::Int(200i64), &Val::None)?,
                                p::slice(&f.get("f")?, &Val::Int(200i64), &Val::None, &Val::None)?,
                            ]),
                        )?,
                        p::call(
                            &__k(179),
                            Args::from([
                                p::call_method(
                                    &p::slice(&f.get("f")?, &Val::None, &Val::Int(200i64), &Val::None)?,
                                    S::astype,
                                    Args::from([__k(79)]),
                                )?,
                                p::call_method(
                                    &p::slice(&f.get("f")?, &Val::Int(200i64), &Val::None, &Val::None)?,
                                    S::astype,
                                    Args::from([__k(79)]),
                                )?,
                            ]),
                        )?,
                        p::call(
                            &__k(180),
                            Args::from([p::call_method(&f.get("f")?, S::astype, Args::from([__k(79)]))?]),
                        )?,
                        p::call(
                            &__k(181),
                            Args::from([p::call_method(&f.get("f")?, S::astype, Args::from([__k(79)]))?]),
                        )?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(182),
        {
            let f = f.clone();
            p::Func::closure(
                &functions_lambda_219__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut f = f.clone();
                    Ok(Val::list(vec![
                        p::call(&__k(177), Args::from([p::mul(&f.get("f")?, 20i64)?]))?,
                        p::call(&__k(178), Args::from([p::mul(&f.get("f")?, 20i64)?]))?,
                        p::call(&__k(183), Args::from([p::call(&__k(158), Args::from([f.get("f")?]))?]))?,
                        p::call(&__k(184), Args::from([p::call(&__k(158), Args::from([f.get("f")?]))?]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(185),
        {
            let f = f.clone();
            p::Func::closure(
                &functions_lambda_220__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut f = f.clone();
                    Ok(Val::list(vec![
                        np::funcs::sinc(Args::from([p::mul(
                            &p::call_method(
                                &p::slice(&f.get("f")?, &Val::None, &Val::Int(50i64), &Val::None)?,
                                S::astype,
                                Args::from([__k(79)]),
                            )?,
                            3i64,
                        )?]))?,
                        np::funcs::sinc(Args::from([np::funcs::array(Args::from([Val::list(vec![
                            Val::Float(0.0f64),
                            Val::Float(0.5f64),
                            Val::Float(1.0f64),
                        ])]))?]))?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(42),
        {
            let f = f.clone();
            p::Func::closure(
                &functions_lambda_221__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut f = f.clone();
                    Ok(Val::list(vec![
                        p::call(
                            &__k(186),
                            Args::from([p::call(&__k(158), Args::from([f.get("f")?]))?, Val::Float(0.7f64)]),
                        )?,
                        p::call(
                            &__k(186),
                            Args::from([
                                p::call_method(
                                    &p::call(
                                        &__k(158),
                                        Args::from([p::slice(&f.get("f")?, &Val::None, &Val::Int(9i64), &Val::None)?]),
                                    )?,
                                    S::astype,
                                    Args::from([__k(79)]),
                                )?,
                                Val::Float(0.4166666666666667f64),
                            ]),
                        )?,
                        p::pow(&p::call(&__k(8), Args::from([Val::Float(2.0f64)]))?, 0.5f64)?,
                    ]))
                },
                vec![],
            )
        },
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(187),
        p::Func::plain(&functions_lambda_222__D, functions_lambda_222__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(189),
        p::Func::plain(&functions_lambda_223__D, functions_lambda_223__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(190),
        p::Func::plain(&functions_lambda_224__D, functions_lambda_224__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(192),
        p::Func::plain(&functions_lambda_225__D, functions_lambda_225__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(193),
        p::Func::plain(&functions_lambda_226__D, functions_lambda_226__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(130),
        p::Func::plain(&functions_lambda_227__D, functions_lambda_227__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    attempt(
        __k(199),
        p::Func::plain(&functions_lambda_231__D, functions_lambda_231__v, vec![]),
        Val::tuple([]),
        Val::dict(Default::default()),
    )?;
    p::builtins::print(Args::from([
        np::funcs::arange(Args::from([Val::Int(4i64)]))?,
        np::funcs::array(Args::from([Val::list(vec![
            Val::list(vec![Val::Float(1.5f64), Val::Int(2i64)]),
            Val::list(vec![Val::Int(3i64), Val::Int(4i64)]),
        ])]))?,
        Val::Str(p::repr(&np::funcs::array(Args::from([Val::list(vec![Val::Int(1i64), Val::Int(2i64)]), __k(1)]))?)?),
        Val::Str(p::repr(&np::funcs::array(Args::from([Val::list(vec![Val::Float(1.5f64), Val::Int(2i64)])]))?)?),
        np::funcs::array(Args::from([Val::list(vec![Val::Bool(true), Val::Bool(false)])]))?,
        Val::Str(p::repr(&np::funcs::zeros(Args::from([__k(38), __k(8)]))?)?),
    ]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn functions__v(a: &mut [Val]) -> R {
    functions(std::mem::take(&mut a[0]))
}
static functions__D: p::FnDef =
    p::FnDef { name: "functions", qualname: "functions", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn functions__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&functions__D, functions__v, vec![]))
}
static blas_lambda_241__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "blas.<locals>.<lambda>", module: __NAME, params: &[] };
static blas_lambda_243__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "blas.<locals>.<lambda>", module: __NAME, params: &[] };
static blas_lambda_253__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "blas.<locals>.<lambda>", module: __NAME, params: &[] };
static blas_lambda_255__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "blas.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn blas(mut r: Val) -> R {
    let mut t = Val::Unbound;
    let mut n = Val::Unbound;
    let a = p::Cell::empty();
    let b = p::Cell::empty();
    let mut __ = Val::Unbound;
    let m = p::Cell::empty();
    let p_ = p::Cell::empty();
    let mut it232_ = p::iter(&__g(1)?)?;
    'l234_: while let Some(t233_) = it232_.next()? {
        t = t233_;
        let mut it235_ = p::iter(&__k(201))?;
        'l237_: while let Some(t236_) = it235_.next()? {
            n = t236_;
            let t238_ =
                np::funcs::array(Args::from([p::call_method(&r, S::floats, Args::from([n.clone()]))?, t.clone()]))?;
            let t239_ =
                np::funcs::array(Args::from([p::call_method(&r, S::floats, Args::from([n.clone()]))?, t.clone()]))?;
            a.set(t238_);
            b.set(t239_);
            attempt(
                {
                    let mut s240_ = String::new();
                    s240_.push_str("dot ");
                    p::piece(&mut s240_, &p::attr(&t, S::__name__)?, ' ', "")?;
                    s240_.push_str(" ");
                    p::piece(&mut s240_, &n, ' ', "")?;
                    Val::str(s240_)
                },
                {
                    let a = a.clone();
                    let b = b.clone();
                    p::Func::closure(
                        &blas_lambda_241__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            let mut b = b.clone();
                            Ok(Val::list(vec![
                                np::funcs::dot(Args::from([a.get("a")?, b.get("b")?]))?,
                                np::linalg::norm(Args::from([a.get("a")?]))?,
                                np::linalg::norm(Args::from([p::sub(&a.get("a")?, &b.get("b")?)?]))?,
                            ]))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?;
        }
        a.set(p::call_method(
            &np::funcs::array(Args::from([p::call_method(&r, S::floats, Args::from([Val::Int(20i64)]))?, t.clone()]))?,
            S::reshape,
            Args::from([Val::Int(10i64), Val::Int(2i64)]),
        )?);
        attempt(
            {
                let mut s242_ = String::new();
                s242_.push_str("norm ");
                p::piece(&mut s242_, &p::attr(&t, S::__name__)?, ' ', "")?;
                Val::str(s242_)
            },
            {
                let a = a.clone();
                p::Func::closure(
                    &blas_lambda_243__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut a = a.clone();
                        Ok(Val::list(vec![
                            np::linalg::norm(Args::from([a.get("a")?]))?,
                            np::linalg::norm(Args::from([a.get("a")?]).with(S::axis, Val::Int(1i64)))?,
                            np::linalg::norm(Args::from([a.get("a")?]).with(S::axis, Val::Int(0i64)))?,
                        ]))
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?;
        let mut it244_ = p::iter(&__k(36))?;
        'l246_: while let Some(t245_) = it244_.next()? {
            n = t245_;
            let mut it247_ = p::range_iter(&[Val::Int(6i64)])?;
            'l249_: while let Some(t248_) = it247_.next()? {
                __ = t248_;
                let t250_ = p::call_method(
                    &np::funcs::array(Args::from([
                        p::call_method(&r, S::floats, Args::from([p::mul(&n, &n)?]))?,
                        t.clone(),
                    ]))?,
                    S::reshape,
                    Args::from([n.clone(), n.clone()]),
                )?;
                let t251_ = p::call_method(
                    &np::funcs::array(Args::from([
                        p::call_method(&r, S::floats, Args::from([p::mul(&n, 7i64)?]))?,
                        t.clone(),
                    ]))?,
                    S::reshape,
                    Args::from([Val::Int(7i64), n.clone()]),
                )?;
                m.set(t250_);
                p_.set(t251_);
                attempt(
                    {
                        let mut s252_ = String::new();
                        s252_.push_str("inv ");
                        p::piece(&mut s252_, &p::attr(&t, S::__name__)?, ' ', "")?;
                        s252_.push_str(" ");
                        p::piece(&mut s252_, &n, ' ', "")?;
                        Val::str(s252_)
                    },
                    {
                        let m = m.clone();
                        p::Func::closure(
                            &blas_lambda_253__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut m = m.clone();
                                Ok(np::linalg::inv(Args::from([m.get("m")?]))?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
                attempt(
                    {
                        let mut s254_ = String::new();
                        s254_.push_str("matmul ");
                        p::piece(&mut s254_, &p::attr(&t, S::__name__)?, ' ', "")?;
                        s254_.push_str(" ");
                        p::piece(&mut s254_, &n, ' ', "")?;
                        Val::str(s254_)
                    },
                    {
                        let m = m.clone();
                        let p_ = p_.clone();
                        p::Func::closure(
                            &blas_lambda_255__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut m = m.clone();
                                let mut p_ = p_.clone();
                                Ok(Val::list(vec![
                                    p::matmul(&p_.get("p")?, &m.get("m")?)?,
                                    np::funcs::dot(Args::from([p_.get("p")?, p::attr(&m.get("m")?, S::T)?]))?,
                                    p::matmul(&m.get("m")?, &p::at(&p_.get("p")?, 0i64)?)?,
                                    p::matmul(&p_.get("p")?, &p::at(&p_.get("p")?, 1i64)?)?,
                                    p::matmul(&p::attr(&p_.get("p")?, S::T)?, &p_.get("p")?)?,
                                ]))
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?;
            }
        }
    }
    attempt(
        __k(202),
        __k(203),
        Val::tuple(vec![np::funcs::ones(Args::from([__k(38)]))?]),
        Val::dict(Default::default()),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn blas__v(a: &mut [Val]) -> R {
    blas(std::mem::take(&mut a[0]))
}
static blas__D: p::FnDef =
    p::FnDef { name: "blas", qualname: "blas", module: __NAME, params: &[(S::r, p::Kind::Normal)] };
pub fn blas__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&blas__D, blas__v, vec![]))
}
pub fn run() -> R {
    let mut r = Val::Unbound;
    r = p::call(&__g(2)?, Args::from([Val::Int(7i64)]))?;
    operators(r.clone())?;
    scalars(r.clone())?;
    shapes(r.clone())?;
    indexing(r.clone())?;
    folds(r.clone())?;
    functions(r.clone())?;
    blas(r.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&run__D, run__v, vec![]))
}
