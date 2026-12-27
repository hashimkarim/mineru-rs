//! `checks.values`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.values";
fn __part0() -> R<()> {
    __set(
        0,
        Val::list(vec![
            Val::Int(0i64),
            Val::Int(1i64),
            Val::Int((-1i64)),
            Val::Int(2i64),
            Val::Int(7i64),
            Val::Int((-7i64)),
            p::pow(10i64, 20i64)?,
            p::neg(&p::pow(10i64, 20i64)?)?,
            p::pow(2i64, 63i64)?,
            p::neg(&p::pow(2i64, 63i64)?)?,
            Val::Float(0.0f64),
            Val::Float((-0.0f64)),
            Val::Float(0.5f64),
            Val::Float(1.5f64),
            Val::Float(2.5f64),
            Val::Float((-2.5f64)),
            Val::Float(1e+16f64),
            Val::Float(1e-05f64),
            Val::Float(123456.789f64),
            Val::Float(1e+300f64),
            p::builtins::float(&__k(0))?,
            p::builtins::float(&__k(1))?,
            Val::Bool(true),
            Val::Int(3i64),
            Val::Float(0.1f64),
        ]),
    );
    __set(
        1,
        Val::list(vec![
            __k(2),
            __k(3),
            __k(4),
            __k(5),
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            p::mul(&__k(12), 5i64)?,
            __k(13),
            __k(14),
            __k(15),
            __k(16),
        ]),
    );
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
pub fn g__NUMBERS() -> R {
    __g(0)
}
pub fn g__STRINGS() -> R {
    __g(1)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "bisect" => p::math::bisect::module(),
        "copy" => p::copy::module(),
        "itertools" => p::itertools::module(),
        "json" => p::json::module(),
        "math" => p::math::module(),
        "statistics" => p::math::statistics::module(),
        "attempt" => attempt__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(4); static __K: p::Globals = p::Globals::new(167); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("inf"),
    || Val::str("nan"),
    || Val::str(""),
    || Val::str("a"),
    || Val::str("Hello World"),
    || Val::str(" padded\t"),
    || Val::str("a,b,,c"),
    || Val::str("ÀÉîß straße"),
    || Val::str("ıİΣς"),
    || Val::str("x\ny\r\nz\u{b}q"),
    || Val::str("12"),
    || Val::str("\u{663}\u{664}"),
    || Val::str("ab"),
    || Val::str("\u{10f800}x"),
    || Val::str("汉字 kanji"),
    || Val::str("ﬁ ligature ǅ"),
    || Val::str("a\u{301}b"),
    || p::tval(T::Int),
    || p::builtins::function(S::round).unwrap_or_default(),
    || p::builtins::function(S::hash).unwrap_or_default(),
    || p::native_attr(&p::math::module(), S::floor),
    || p::builtins::function(S::abs).unwrap_or_default(),
    || p::native_attr(&p::math::module(), S::sqrt),
    || p::native_attr(&p::math::module(), S::hypot),
    || p::native_attr(&p::math::module(), S::fmod),
    || {
        Val::tuple([
            Val::Int(0i64),
            Val::Int(1i64),
            Val::Int(2i64),
            Val::Int(3i64),
            Val::Int((-1i64)),
            Val::Float(0.5f64),
            Val::Int((-2i64)),
        ])
    },
    || Val::str("d"),
    || Val::str("5d"),
    || Val::str("05d"),
    || Val::str(","),
    || Val::str("_"),
    || Val::str("x"),
    || Val::str("#x"),
    || Val::str("b"),
    || Val::str("o"),
    || Val::str("+d"),
    || Val::str(" d"),
    || Val::str("<8"),
    || Val::str(">8"),
    || Val::str("^8"),
    || Val::str("*^9"),
    || Val::str("=+8"),
    || Val::str(".2f"),
    || Val::str(".0f"),
    || Val::str("10.3f"),
    || Val::str("010.3f"),
    || Val::str(",.2f"),
    || Val::str("e"),
    || Val::str(".3e"),
    || Val::str("g"),
    || Val::str(".3g"),
    || Val::str("G"),
    || Val::str("%"),
    || Val::str(".1%"),
    || Val::str(".3"),
    || Val::str("n"),
    || Val::str("c"),
    || Val::str("s"),
    || Val::str("X"),
    || Val::str("08.2f"),
    || Val::str("z.1f"),
    || Val::str("+.1f"),
    || Val::str("-10"),
    || Val::str("#.3g"),
    || Val::str("text"),
    || p::builtins::function(S::format).unwrap_or_default(),
    || Val::str(" | "),
    || Val::str("%d"),
    || Val::str("%5d"),
    || Val::str("%-5d|"),
    || Val::str("%05d"),
    || Val::str("%s"),
    || Val::str("%r"),
    || Val::str("%.2f"),
    || Val::str("%x"),
    || Val::str("%#x"),
    || Val::str("%e"),
    || Val::str("%g"),
    || Val::str("%5.1f"),
    || Val::str("%c"),
    || Val::str("%%"),
    || Val::str("%+d"),
    || Val::str("%i"),
    || Val::str("%.3s"),
    || Val::str("%(a)s-%(b)02d"),
    || Val::str("{} {} {0}"),
    || Val::str("{1} {0} {x!r:>5} {y[k]} {z.real}"),
    || Val::str("q"),
    || Val::str("k"),
    || Val::str("{:>{w}}"),
    || p::builtins::function(S::ascii).unwrap_or_default(),
    || {
        Val::str(
            "lower upper title capitalize casefold swapcase strip lstrip rstrip split splitlines isalpha isdigit isdecimal isnumeric isalnum isspace isupper islower istitle isascii isprintable isidentifier",
        )
    },
    || p::tval(T::Float),
    || Val::str(" "),
    || Val::str("[]"),
    || Val::str("-"),
    || Val::tuple([Val::str("a"), Val::str("H")]),
    || Val::str("*"),
    || Val::str("|"),
    || {
        Val::tuple([
            Val::str("utf-8"),
            Val::str("ascii"),
            Val::str("latin-1"),
            Val::str("utf-16"),
            Val::str("cp1252"),
            Val::str("utf-8-sig"),
        ])
    },
    || {
        Val::tuple([
            Val::str("strict"),
            Val::str("ignore"),
            Val::str("replace"),
            Val::str("backslashreplace"),
            Val::str("xmlcharrefreplace"),
        ])
    },
    || Val::bytes(b""),
    || Val::bytes(b"abc"),
    || Val::bytes(b"\xff\xfe\x00"),
    || Val::bytes(b"\xe6\xb1\x89\xe6"),
    || Val::bytes(b"\xc3("),
    || Val::bytes(b"a,b\x0d\x0ac"),
    || Val::str("utf-8"),
    || Val::str("replace"),
    || Val::str("latin-1"),
    || Val::str("cp1252"),
    || Val::str("utf-16"),
    || Val::bytes(b","),
    || Val::bytes(b"b"),
    || Val::str("C"),
    || Val::tuple([Val::Int(2i64), Val::str("x")]),
    || Val::tuple([Val::Int(1i64), Val::str("y")]),
    || Val::tuple([Val::Int(2i64), Val::str("a")]),
    || p::builtins::function(S::min).unwrap_or_default(),
    || p::builtins::function(S::max).unwrap_or_default(),
    || p::builtins::function(S::sum).unwrap_or_default(),
    || {
        p::const_set([
            Val::Int(1i64),
            Val::Int(2i64),
            Val::Int(5i64),
            Val::Int(9i64),
            Val::Int(17i64),
            Val::Int(33i64),
            Val::Int(64i64),
        ])
    },
    || p::const_set([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64), Val::Int(100i64)]),
    || Val::str("hello world"),
    || {
        p::const_set([
            Val::str("x"),
            Val::str("yy"),
            Val::str("zzz"),
            Val::str("beta"),
            Val::str("alpha"),
            Val::str("delta"),
            Val::str("gamma"),
        ])
    },
    || Val::str("zz"),
    || Val::str("é\n\"\\\u{1}\u{2028}😀"),
    || Val::str("l"),
    || Val::str("1"),
    || Val::str("2"),
    || Val::str("indent"),
    || Val::str("ensure_ascii"),
    || Val::str("separators"),
    || Val::tuple([Val::str(","), Val::str(":")]),
    || Val::str("sort_keys"),
    || Val::str("\t"),
    || Val::str("{\"a\": [1, 2.5e3, -0, \"x\\u00e9\\ud83d\\ude00\"], \"b\": null}"),
    || Val::str("[1,]"),
    || Val::str("{\"a\" 1}"),
    || Val::str("nul"),
    || Val::str("\"abc"),
    || Val::str("[1] x"),
    || Val::str("{\"a\":1,\"a\":2}"),
    || Val::str("NaN"),
    || Val::str("\"\u{1}\""),
    || Val::str("123456789012345678901234567890"),
    || Val::str("["),
    || p::native_attr(&p::json::module(), S::loads),
    || Val::tuple([Val::Int(1i64), Val::str("a")]),
    || Val::tuple([Val::Int(3i64), Val::str("b")]),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
    || Val::tuple([Val::Int(4i64), Val::Float(5.5f64), Val::Int(6i64)]),
    || Val::str("0x1f"),
    || Val::str("-1_000"),
    || Val::str("z"),
    || p::builtins::function(S::hex).unwrap_or_default(),
    || p::builtins::function(S::bin).unwrap_or_default(),
    || p::builtins::function(S::oct).unwrap_or_default(),
    || Val::str("é"),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || p::builtins::function(S::pow).unwrap_or_default(),
    || Val::str("big"),
    || Val::bytes(b"\x01\x02"),
    || Val::str("little"),
    || Val::str("1e5"),
    || Val::str(" -inf "),
    || Val::str("0x1.8p1"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["NUMBERS", "STRINGS", "attempt", "run"];
pub fn attempt(mut f: Val, mut args: Val, mut kw: Val) -> R {
    let mut e = Val::Unbound;
    let r2_: R<()> = 'try1_: {
        return Ok(Val::Str(
            p::t!('try1_, p::repr(&p::t!('try1_, p::call(&f, { let mut a4_ = Args::default(); p::t!('try1_, a4_.extend(&args)); p::t!('try1_, a4_.extend_kw(&kw)); a4_ })))),
        ));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::Exception) {
                e = e3_.val();
                return Ok({
                    let mut s5_ = String::new();
                    p::piece(&mut s5_, &p::attr(&Val::Class(p::class_of(&e)), S::__name__)?, ' ', "")?;
                    s5_.push_str(": ");
                    p::piece(&mut s5_, &e, ' ', "")?;
                    Val::str(s5_)
                });
            } else {
                return Err(e3_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn attempt__v(a: &mut [Val]) -> R {
    attempt(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static attempt__D: p::FnDef = p::FnDef {
    name: "attempt",
    qualname: "attempt",
    module: __NAME,
    params: &[(S::f, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn attempt__f() -> Val {
    p::cached(&__G, 2, || p::Func::plain(&attempt__D, attempt__v, vec![]))
}
static run_lambda_12__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_13__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_14__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_15__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_16__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_17__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_21__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_22__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_23__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_24__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_25__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_26__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_39__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_60__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_71__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_72__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_86(mut p_: Val) -> R {
    Ok(p::at(&p_, 0i64)?)
}
fn run_lambda_86__v(a: &mut [Val]) -> R {
    run_lambda_86(std::mem::take(&mut a[0]))
}
static run_lambda_86__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "run.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::p, p::Kind::Normal)],
};
pub fn run() -> R {
    let a = p::Cell::empty();
    let b = p::Cell::empty();
    let mut spec = Val::Unbound;
    let v = p::Cell::empty();
    let t = p::Cell::empty();
    let mut s = Val::Unbound;
    let mut enc = Val::Unbound;
    let mut err = Val::Unbound;
    let mut lists = Val::Unbound;
    let mut w = Val::Unbound;
    let mut seed = Val::Unbound;
    let mut size = Val::Unbound;
    let mut q = Val::Unbound;
    let mut i = Val::Unbound;
    let mut k = Val::Unbound;
    let mut d = Val::Unbound;
    let mut data = Val::Unbound;
    let mut kw = Val::Unbound;
    let mut j = Val::Unbound;
    let mut fl = Val::Unbound;
    let mut it6_ = p::iter(&__g(0)?)?;
    'l8_: while let Some(t7_) = it6_.next()? {
        a.set(t7_);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&a.get("a")?)?),
            Val::Str(p::str(&a.get("a")?)?),
            attempt(__k(17), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?,
            attempt(__k(18), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?,
            attempt(__k(18), Val::tuple(vec![a.get("a")?, Val::Int(1i64)]), Val::dict(Default::default()))?,
            (if p::eq(&a.get("a")?, &a.get("a")?)? {
                attempt(__k(19), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?
            } else {
                __k(2)
            }),
            attempt(__k(20), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?,
            attempt(__k(21), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?,
            Val::Bool(p::truthy(&a.get("a")?)?),
            attempt(__k(22), Val::tuple(vec![a.get("a")?]), Val::dict(Default::default()))?,
        ]))?;
        let mut it9_ = p::iter(&__g(0)?)?;
        'l11_: while let Some(t10_) = it9_.next()? {
            b.set(t10_);
            p::builtins::print(Args::from([
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_12__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::add(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_13__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::sub(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_14__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::mul(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_15__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::div(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_16__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::floordiv(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_17__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::modulo(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                p::lt_v(&a.get("a")?, &b.get("b")?)?,
                p::le_v(&a.get("a")?, &b.get("b")?)?,
                p::eq_v(&a.get("a")?, &b.get("b")?)?,
                p::ne_v(&a.get("a")?, &b.get("b")?)?,
                attempt(__k(23), Val::tuple(vec![a.get("a")?, b.get("b")?]), Val::dict(Default::default()))?,
                attempt(__k(24), Val::tuple(vec![a.get("a")?, b.get("b")?]), Val::dict(Default::default()))?,
            ]))?;
        }
        let mut it18_ = p::iter(&__k(25))?;
        'l20_: while let Some(t19_) = it18_.next()? {
            b.set(t19_);
            p::builtins::print(Args::from([
                (if (p::lt(&p::builtins::abs(&a.get("a")?)?, 1e+30f64)?
                    && (p::ge(&a.get("a")?, 0i64)? || p::eq(&b.get("b")?, &p::builtins::to_int(&b.get("b")?)?)?))
                {
                    attempt(
                        {
                            let a = a.clone();
                            let b = b.clone();
                            p::Func::closure(
                                &run_lambda_21__D,
                                move |this__: &Val, a__: &mut [Val]| -> R {
                                    let mut a = a.clone();
                                    let mut b = b.clone();
                                    Ok(p::pow(&a.get("a")?, &b.get("b")?)?)
                                },
                                vec![],
                            )
                        },
                        Val::tuple([]),
                        Val::dict(Default::default()),
                    )?
                } else {
                    __k(2)
                }),
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_22__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::bitand(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_23__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::bitor(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_24__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::bitxor(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_25__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::shl(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
                attempt(
                    {
                        let a = a.clone();
                        let b = b.clone();
                        p::Func::closure(
                            &run_lambda_26__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut b = b.clone();
                                Ok(p::shr(&a.get("a")?, &b.get("b")?)?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?,
            ]))?;
        }
    }
    let mut it27_ = p::iter(&Val::list(vec![
        __k(2),
        __k(26),
        __k(27),
        __k(28),
        __k(29),
        __k(30),
        __k(31),
        __k(32),
        __k(33),
        __k(34),
        __k(35),
        __k(36),
        __k(37),
        __k(38),
        __k(39),
        __k(40),
        __k(41),
        __k(42),
        __k(43),
        __k(44),
        __k(45),
        __k(46),
        __k(47),
        __k(48),
        __k(49),
        __k(50),
        __k(51),
        __k(52),
        __k(53),
        __k(54),
        __k(55),
        __k(56),
        __k(57),
        __k(58),
        __k(59),
        __k(60),
        __k(61),
        __k(62),
        __k(63),
    ]))?;
    'l29_: while let Some(t28_) = it27_.next()? {
        spec = t28_;
        let mut it30_ = p::iter(&Val::list(vec![
            Val::Int(0i64),
            Val::Int(5i64),
            Val::Int((-42i64)),
            Val::Int(1234567i64),
            p::pow(10i64, 20i64)?,
            Val::Float(0.0f64),
            Val::Float(1.5f64),
            Val::Float((-2.675f64)),
            Val::Float(1234567.891f64),
            Val::Float(1e-07f64),
            Val::Float(1e+22f64),
            Val::Float(0.00012345f64),
            p::builtins::float(&__k(0))?,
            p::builtins::float(&__k(1))?,
            Val::Bool(true),
            __k(64),
        ]))?;
        'l32_: while let Some(t31_) = it30_.next()? {
            v.set(t31_);
            p::builtins::print(
                Args::from([
                    spec.clone(),
                    attempt(__k(65), Val::tuple(vec![v.get("v")?, spec.clone()]), Val::dict(Default::default()))?,
                ])
                .with(S::end, __k(66)),
            )?;
        }
        p::builtins::print(Args::default())?;
    }
    let mut it33_ = p::iter(&Val::list(vec![
        __k(67),
        __k(68),
        __k(69),
        __k(70),
        __k(71),
        __k(72),
        __k(73),
        __k(74),
        __k(75),
        __k(76),
        __k(77),
        __k(78),
        __k(79),
        __k(80),
        __k(81),
        __k(82),
        __k(83),
    ]))?;
    'l35_: while let Some(t34_) = it33_.next()? {
        t.set(t34_);
        let mut it36_ = p::iter(&Val::list(vec![
            Val::Int(5i64),
            Val::Int((-3i64)),
            Val::Float(2.5f64),
            __k(12),
            Val::None,
            Val::Int(65i64),
        ]))?;
        'l38_: while let Some(t37_) = it36_.next()? {
            v.set(t37_);
            p::builtins::print(
                Args::from([attempt(
                    {
                        let t = t.clone();
                        let v = v.clone();
                        p::Func::closure(
                            &run_lambda_39__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut t = t.clone();
                                let mut v = v.clone();
                                Ok(p::modulo(&t.get("t")?, &Val::tuple([v.get("v")?]))?)
                            },
                            vec![],
                        )
                    },
                    Val::tuple([]),
                    Val::dict(Default::default()),
                )?])
                .with(S::end, __k(66)),
            )?;
        }
        p::builtins::print(Args::default())?;
    }
    p::builtins::print(Args::from([
        p::modulo(&__k(84), &{
            let mut d40_ = p::Dict::with_capacity(2);
            d40_.insert(__k(3), Val::Int(1i64))?;
            d40_.insert(__k(33), Val::Int(2i64))?;
            Val::dict(d40_)
        })?,
        (if false {
            p::call_method(&__k(85), S::format, Args::from([Val::Int(1i64), Val::Int(2i64)]))?
        } else {
            p::call_method(
                &__k(86),
                S::format,
                Args::from([Val::Int(1i64), Val::Int(2i64)])
                    .with(S::x, __k(87))
                    .with(S::y, {
                        let mut d41_ = p::Dict::with_capacity(1);
                        d41_.insert(__k(88), Val::Int(3i64))?;
                        Val::dict(d41_)
                    })
                    .with(S::z, Val::Int(4i64)),
            )?
        }),
        p::call_method(&__k(89), S::format, Args::from([__k(3)]).with(S::w, Val::Int(4i64)))?,
    ]))?;
    let mut it42_ = p::iter(&__g(1)?)?;
    'l44_: while let Some(t43_) = it42_.next()? {
        s = t43_;
        p::builtins::print(Args::from([
            Val::Str(p::repr(&s)?),
            Val::Int(p::len(&s)?),
            p::call(&__k(90), Args::from([s.clone()]))?,
            attempt(__k(19), Val::tuple(vec![s.clone()]), Val::dict(Default::default()))?,
        ]))?;
        p::builtins::print(Args::from([{
            let mut v45_: Vec<Val> = vec![];
            let mut it46_ = p::iter(&p::call_method(&__k(91), S::split, Args::default())?)?;
            while let Some(t47_) = it46_.next()? {
                let mut m = Val::Unbound;
                m = t47_;
                v45_.push(p::call(&p::builtins::getattr(Args::from([s.clone(), m.clone()]))?, Args::default())?);
            }
            Val::list(v45_)
        }]))?;
        p::builtins::print(Args::from([Val::list(vec![
            attempt(__k(17), Val::tuple(vec![s.clone()]), Val::dict(Default::default()))?,
            attempt(__k(92), Val::tuple(vec![s.clone()]), Val::dict(Default::default()))?,
            p::slice(&s, &Val::None, &Val::None, &Val::Int((-1i64)))?,
            p::slice(&s, &Val::Int(1i64), &Val::Int(3i64), &Val::None)?,
            p::slice(&s, &Val::Int((-2i64)), &Val::None, &Val::None)?,
            p::mul(&s, 2i64)?,
            p::call_method(&s, S::split, Args::from([__k(29)]))?,
            p::call_method(&s, S::rsplit, Args::from([Val::None, Val::Int(1i64)]))?,
            p::call_method(&s, S::split, Args::from([__k(93), Val::Int(1i64)]))?,
            p::call_method(&s, S::partition, Args::from([__k(3)]))?,
            p::call_method(&s, S::rpartition, Args::from([__k(3)]))?,
            p::call_method(&s, S::replace, Args::from([__k(3), __k(94)]))?,
            p::call_method(&s, S::replace, Args::from([__k(2), __k(95), Val::Int(3i64)]))?,
            p::call_method(&s, S::find, Args::from([__k(3)]))?,
            p::call_method(&s, S::rfind, Args::from([__k(3)]))?,
            p::call_method(&s, S::count, Args::from([__k(3)]))?,
            p::call_method(&s, S::startswith, Args::from([__k(96)]))?,
            p::call_method(&s, S::endswith, Args::from([__k(56)]))?,
            p::call_method(&s, S::center, Args::from([Val::Int(9i64), __k(97)]))?,
            p::add(&p::call_method(&s, S::ljust, Args::from([Val::Int(7i64)]))?, &__k(98))?,
            p::call_method(&s, S::rjust, Args::from([Val::Int(7i64)]))?,
            p::call_method(&s, S::zfill, Args::from([Val::Int(6i64)]))?,
            p::call_method(&s, S::expandtabs, Args::from([Val::Int(4i64)]))?,
            Val::Bool(p::contains(&s, &__k(3))?),
            p::lt_v(&s, &__k(33))?,
            p::call_method(&s, S::removeprefix, Args::from([__k(3)]))?,
            p::call_method(&s, S::splitlines, Args::from([Val::Bool(true)]))?,
        ])]))?;
        let mut it48_ = p::iter(&__k(99))?;
        'l50_: while let Some(t49_) = it48_.next()? {
            enc = t49_;
            let mut it51_ = p::iter(&__k(100))?;
            'l53_: while let Some(t52_) = it51_.next()? {
                err = t52_;
                p::builtins::print(
                    Args::from([attempt(
                        p::attr(&s, S::encode)?,
                        Val::tuple(vec![enc.clone(), err.clone()]),
                        Val::dict(Default::default()),
                    )?])
                    .with(S::end, __k(93)),
                )?;
            }
        }
        p::builtins::print(Args::default())?;
    }
    let mut it54_ = p::iter(&Val::list(vec![
        __k(101),
        __k(102),
        __k(103),
        __k(104),
        __k(105),
        __k(106),
        p::construct(T::Bytes, Args::from([p::construct(T::Range, Args::from([Val::Int(20i64)]))?]))?,
    ]))?;
    'l56_: while let Some(t55_) = it54_.next()? {
        b.set(t55_);
        p::builtins::print(Args::from([
            b.get("b")?,
            p::call_method(&b.get("b")?, S::hex, Args::default())?,
            attempt(p::attr(&b.get("b")?, S::decode)?, Val::tuple([]), Val::dict(Default::default()))?,
            attempt(
                p::attr(&b.get("b")?, S::decode)?,
                Val::tuple(vec![__k(107), __k(108)]),
                Val::dict(Default::default()),
            )?,
            attempt(p::attr(&b.get("b")?, S::decode)?, Val::tuple(vec![__k(109)]), Val::dict(Default::default()))?,
            attempt(
                p::attr(&b.get("b")?, S::decode)?,
                Val::tuple(vec![__k(110), __k(108)]),
                Val::dict(Default::default()),
            )?,
            attempt(
                p::attr(&b.get("b")?, S::decode)?,
                Val::tuple(vec![__k(111), __k(108)]),
                Val::dict(Default::default()),
            )?,
            p::call_method(&b.get("b")?, S::split, Args::from([__k(112)]))?,
            p::slice(&b.get("b")?, &Val::Int(1i64), &Val::None, &Val::None)?,
            p::slice(&b.get("b")?, &Val::None, &Val::None, &Val::Int((-1i64)))?,
            Val::list(p::to_vec(&p::slice(&b.get("b")?, &Val::None, &Val::Int(3i64), &Val::None)?)?),
            Val::Int(p::hash_of(&b.get("b")?)?),
            p::call_method(&b.get("b")?, S::find, Args::from([__k(113)]))?,
            p::call_method(&b.get("b")?, S::upper, Args::default())?,
        ]))?;
    }
    lists = Val::list(vec![
        Val::list(vec![Val::Int(3i64), Val::Int(1i64), Val::Int(2i64)]),
        Val::list(vec![]),
        Val::list(vec![Val::Float(1.5f64), Val::Int(1i64), Val::Bool(true)]),
        Val::list(vec![__k(33), __k(3), __k(114)]),
        Val::list(vec![__k(115), __k(116), __k(117)]),
        Val::list(vec![
            Val::list(vec![Val::Int(2i64)]),
            Val::list(vec![Val::Int(1i64), Val::Int(5i64)]),
            Val::list(vec![Val::Int(1i64)]),
        ]),
    ]);
    let mut it57_ = p::iter(&lists)?;
    'l59_: while let Some(t58_) = it57_.next()? {
        v.set(t58_);
        p::builtins::print(Args::from([
            p::builtins::sorted(Args::from([v.get("v")?]))?,
            p::builtins::sorted(Args::from([v.get("v")?]).with(S::reverse, Val::Bool(true)))?,
            attempt(__k(118), Val::tuple(vec![v.get("v")?]), Val::dict(Default::default()))?,
            attempt(__k(119), Val::tuple(vec![v.get("v")?]), Val::dict(Default::default()))?,
            attempt(__k(120), Val::tuple(vec![v.get("v")?]), Val::dict(Default::default()))?,
            p::add(&v.get("v")?, &v.get("v")?)?,
            p::mul(&v.get("v")?, 2i64)?,
            p::slice(&v.get("v")?, &Val::Int(1i64), &Val::None, &Val::None)?,
            attempt(p::attr(&v.get("v")?, S::index)?, Val::tuple(vec![Val::Int(1i64)]), Val::dict(Default::default()))?,
            p::call_method(&v.get("v")?, S::count, Args::from([Val::Int(1i64)]))?,
            attempt(
                {
                    let v = v.clone();
                    p::Func::closure(
                        &run_lambda_60__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut v = v.clone();
                            Ok(p::math::statistics::median(Args::from([v.get("v")?]))?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            p::eq_v(&v.get("v")?, &p::builtins::sorted(Args::from([v.get("v")?]))?)?,
        ]))?;
        w = p::copy::deepcopy(Args::from([v.get("v")?]))?;
        p::call_method(&w, S::insert, Args::from([Val::Int(1i64), Val::Int(0i64)]))?;
        p::call_method(&w, S::reverse, Args::default())?;
        p::builtins::print(Args::from([
            w.clone(),
            attempt(p::attr(&w, S::pop)?, Val::tuple([]), Val::dict(Default::default()))?,
            attempt(p::attr(&w, S::pop)?, Val::tuple(vec![Val::Int(10i64)]), Val::dict(Default::default()))?,
            attempt(p::attr(&w, S::remove)?, Val::tuple(vec![Val::Int(99i64)]), Val::dict(Default::default()))?,
            Val::Int(p::len(&w)?),
            Val::list(p::to_vec(&p::itertools::combinations(Args::from([v.get("v")?, Val::Int(2i64)]))?)?),
            Val::list(p::to_vec(&p::itertools::pairwise(Args::from([v.get("v")?]))?)?),
            Val::list(p::to_vec(&p::itertools::accumulate(Args::from([p::construct(
                T::Range,
                Args::from([Val::Int(4i64)]),
            )?]))?)?),
        ]))?;
    }
    seed = Val::Int(1i64);
    let mut it61_ =
        p::iter(&Val::tuple([Val::Int(10i64), Val::Int(40i64), Val::Int(1000i64), Val::Int(1000000000i64)]))?;
    'l63_: while let Some(t62_) = it61_.next()? {
        size = t62_;
        q = Val::set(Default::default());
        let mut it64_ = p::range_iter(&[Val::Int(300i64)])?;
        'l66_: while let Some(t65_) = it64_.next()? {
            i = t65_;
            seed = p::modulo(&p::add(&p::mul(&seed, 1103515245i64)?, 12345i64)?, 2147483648i64)?;
            k = p::modulo(&p::shr(&seed, 8i64)?, &size)?;
            if (p::lt(&p::modulo(&seed, 5i64)?, 3i64)? || !p::truthy(&q)?) {
                p::call_method(&q, S::add, Args::from([k.clone()]))?;
            } else {
                p::call_method(
                    &q,
                    S::discard,
                    Args::from([p::getitem(
                        &p::builtins::sorted(Args::from([q.clone()]))?,
                        &p::modulo(&k, p::len(&q)?)?,
                    )?]),
                )?;
            }
            if p::eq(&p::modulo(&i, 25i64)?, 0i64)? {
                p::builtins::print(Args::from([q.clone()]))?;
            }
        }
    }
    s = p::literal_set(&__k(121))?;
    t.set(p::literal_set(&__k(122))?);
    p::builtins::print(Args::from([
        s.clone(),
        t.get("t")?,
        p::bitand(&s, &t.get("t")?)?,
        p::bitor(&s, &t.get("t")?)?,
        p::sub(&s, &t.get("t")?)?,
        p::bitxor(&s, &t.get("t")?)?,
        p::le_v(&s, &t.get("t")?)?,
        p::lt_v(&p::set_of(vec![Val::Int(1i64)])?, &t.get("t")?)?,
        p::construct(T::Set, Args::from([__k(123)]))?,
        p::construct(T::FrozenSet, Args::from([Val::list(vec![Val::Int(3i64), Val::Int(1i64)])]))?,
        p::sub(
            &p::construct(T::Set, Args::from([p::construct(T::Range, Args::from([Val::Int(40i64)]))?]))?,
            &p::construct(
                T::Set,
                Args::from([p::construct(T::Range, Args::from([Val::Int(3i64), Val::Int(37i64)]))?]),
            )?,
        )?,
        p::literal_set(&__k(124))?,
    ]))?;
    d = {
        let mut d67_ = p::Dict::with_capacity(4);
        d67_.insert(__k(33), Val::Int(1i64))?;
        d67_.insert(__k(3), Val::Int(2i64))?;
        d67_.insert(Val::Int(3i64), Val::list(vec![Val::Int(1i64)]))?;
        d67_.insert(Val::None, {
            let mut d68_ = p::Dict::with_capacity(1);
            d68_.insert(__k(31), Val::Float(1.0f64))?;
            Val::dict(d68_)
        })?;
        Val::dict(d67_)
    };
    p::builtins::print(Args::from([
        d.clone(),
        Val::list(p::to_vec(&d)?),
        p::call_method(&d, S::get, Args::from([__k(125)]))?,
        p::call_method(&d, S::get, Args::from([__k(125), Val::Int(5i64)]))?,
        p::call_method(&d, S::pop, Args::from([__k(33)]))?,
        d.clone(),
        p::call_method(&d, S::setdefault, Args::from([__k(55), Val::Int(7i64)]))?,
        Val::list(p::to_vec(&p::call_method(&d, S::items, Args::default())?)?),
        p::bitand(&p::call_method(&d, S::keys, Args::default())?, &p::set_of(vec![__k(3), Val::Int(3i64)])?)?,
        p::eq_v(&d, &{
            let mut d69_ = p::Dict::with_capacity(4);
            d69_.insert(Val::Int(3i64), Val::list(vec![Val::Int(1i64)]))?;
            d69_.insert(__k(3), Val::Int(2i64))?;
            d69_.insert(Val::None, {
                let mut d70_ = p::Dict::with_capacity(1);
                d70_.insert(__k(31), Val::Float(1.0f64))?;
                Val::dict(d70_)
            })?;
            d69_.insert(__k(55), Val::Int(7i64))?;
            Val::dict(d69_)
        })?,
        attempt(
            {
                let d = d.clone();
                p::Func::closure(
                    &run_lambda_71__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut d = d.clone();
                        Ok(p::getitem(&d, &__k(87))?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?,
        attempt(
            {
                let d = d.clone();
                p::Func::closure(
                    &run_lambda_72__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut d = d.clone();
                        Ok(p::getitem(&d, &Val::list(vec![]))?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?,
    ]))?;
    data = {
        let mut d73_ = p::Dict::with_capacity(4);
        d73_.insert(
            __k(88),
            Val::list(vec![Val::Int(1i64), Val::Float(2.5f64), Val::None, Val::Bool(true), __k(126)]),
        )?;
        d73_.insert(__k(47), Val::dict(Default::default()))?;
        d73_.insert(__k(127), Val::list(vec![]))?;
        d73_.insert(__k(55), {
            let mut d74_ = p::Dict::with_capacity(3);
            d74_.insert(__k(128), Val::Float(1e+100f64))?;
            d74_.insert(__k(129), Val::Float((-0.0f64)))?;
            d74_.insert(Val::Int(5i64), Val::Int(1i64))?;
            Val::dict(d74_)
        })?;
        Val::dict(d73_)
    };
    let mut it75_ = p::iter(&Val::tuple([
        Val::dict(Default::default()),
        {
            let mut d77_ = p::Dict::with_capacity(1);
            d77_.insert(__k(130), Val::Int(2i64))?;
            Val::dict(d77_)
        },
        {
            let mut d78_ = p::Dict::with_capacity(1);
            d78_.insert(__k(131), Val::Bool(false))?;
            Val::dict(d78_)
        },
        {
            let mut d79_ = p::Dict::with_capacity(1);
            d79_.insert(__k(132), __k(133))?;
            Val::dict(d79_)
        },
        {
            let mut d80_ = p::Dict::with_capacity(2);
            d80_.insert(__k(134), Val::Bool(false))?;
            d80_.insert(__k(130), __k(135))?;
            Val::dict(d80_)
        },
    ]))?;
    'l81_: while let Some(t76_) = it75_.next()? {
        kw = t76_;
        p::builtins::print(Args::from([p::json::dumps({
            let mut a82_ = Args::default();
            a82_.push(data.clone());
            a82_.extend_kw(&kw)?;
            a82_
        })?]))?;
    }
    let mut it83_ = p::iter(&Val::list(vec![
        __k(136),
        __k(137),
        __k(138),
        __k(2),
        __k(139),
        __k(140),
        __k(141),
        __k(142),
        __k(143),
        __k(144),
        __k(145),
        p::mul(&__k(146), 3i64)?,
    ]))?;
    'l85_: while let Some(t84_) = it83_.next()? {
        j = t84_;
        p::builtins::print(Args::from([attempt(
            __k(147),
            Val::tuple(vec![j.clone()]),
            Val::dict(Default::default()),
        )?]))?;
    }
    p::builtins::print(Args::from([
        p::math::bisect::bisect_left(Args::from([
            Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(2i64), Val::Int(3i64)]),
            Val::Int(2i64),
        ]))?,
        p::math::bisect::bisect_right(Args::from([
            Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(2i64), Val::Int(3i64)]),
            Val::Int(2i64),
        ]))?,
        p::math::bisect::bisect_left(
            Args::from([Val::list(vec![__k(148), __k(149)]), Val::Int(2i64)])
                .with(S::key, p::Func::plain(&run_lambda_86__D, run_lambda_86__v, vec![])),
        )?,
    ]))?;
    fl = Val::list(vec![
        Val::Float(0.1f64),
        Val::Float(0.2f64),
        Val::Float(0.3f64),
        Val::Float(1e+16f64),
        Val::Float(1.0f64),
        Val::Float((-1e+16f64)),
        Val::Float(0.7f64),
        Val::Float(3.3333f64),
        Val::Float(2.2f64),
    ]);
    p::builtins::print(Args::from([
        p::builtins::sum(p::iter(&fl)?, Val::Int(0))?,
        p::math::fsum(Args::from([fl.clone()]))?,
        p::math::statistics::fmean(Args::from([fl.clone()]))?,
        p::math::statistics::mean(Args::from([fl.clone()]))?,
        p::math::statistics::median(Args::from([fl.clone()]))?,
        p::math::statistics::pstdev(Args::from([fl.clone()]))?,
        p::math::statistics::stdev(Args::from([fl.clone()]))?,
        p::math::statistics::quantiles(Args::from([fl.clone()]).with(S::n, Val::Int(4i64)))?,
        p::builtins::sum(p::iter(&Val::list(vec![Val::Int(1i64), Val::Float(2.5f64), Val::Int(3i64)]))?, Val::Int(0))?,
        p::call(
            &__k(120),
            Args::from([
                Val::list(vec![Val::list(vec![Val::Int(1i64)]), Val::list(vec![Val::Int(2i64)])]),
                Val::list(vec![]),
            ]),
        )?,
    ]))?;
    p::builtins::print(Args::from([
        p::math::dist(Args::from([__k(150), __k(151)]))?,
        p::math::isclose(Args::from([Val::Int(1i64), Val::Float(1.0000000001f64)]))?,
        p::math::log(Args::from([Val::Int(10i64)]))?,
        p::math::log(Args::from([Val::Int(8i64), Val::Int(2i64)]))?,
        p::math::log10(Args::from([Val::Int(1000i64)]))?,
        p::math::atan2(Args::from([Val::Int(1i64), Val::Int((-1i64))]))?,
        p::math::degrees(Args::from([Val::Int(1i64)]))?,
        p::math::gcd(Args::from([Val::Int(12i64), Val::Int(18i64)]))?,
        p::math::prod(Args::from([Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Float(3.5f64)])]))?,
        p::math::nextafter(Args::from([Val::Int(1i64), Val::Int(2i64)]))?,
        p::math::trunc(Args::from([Val::Float((-2.5f64))]))?,
        p::math::ldexp(Args::from([Val::Float(0.5f64), Val::Int(3i64)]))?,
        p::math::frexp(Args::from([Val::Int(10i64)]))?,
        p::math::remainder(Args::from([Val::Int(7i64), Val::Int(4i64)]))?,
        p::math::exp(Args::from([Val::Int(1i64)]))?,
        p::math::modf(Args::from([Val::Float((-2.25f64))]))?,
    ]))?;
    p::builtins::print(Args::from([
        p::construct(T::Int, Args::from([__k(152), Val::Int(16i64)]))?,
        p::builtins::to_int(&__k(153))?,
        p::construct(T::Int, Args::from([__k(154), Val::Int(36i64)]))?,
        p::builtins::to_int(&Val::Float(2.9f64))?,
        p::builtins::to_int(&Val::Float((-2.9f64)))?,
        p::call(&__k(155), Args::from([Val::Int(255i64)]))?,
        p::call(&__k(156), Args::from([Val::Int((-5i64))]))?,
        p::call(&__k(157), Args::from([Val::Int(8i64)]))?,
        p::builtins::chr(&Val::Int(97i64))?,
        p::builtins::ord(&__k(158))?,
        p::call(&__k(159), Args::from([Val::Int((-7i64)), Val::Int(2i64)]))?,
        p::call(&__k(159), Args::from([Val::Float(7.5f64), Val::Int(2i64)]))?,
        p::call(&__k(160), Args::from([Val::Int(3i64), Val::Int(4i64), Val::Int(5i64)]))?,
        p::call_method(&Val::Int(255i64), S::to_bytes, Args::from([Val::Int(2i64), __k(161)]))?,
        p::call_method(&__k(17), S::from_bytes, Args::from([__k(162), __k(163)]))?,
        p::call_method(&Val::Int(5i64), S::bit_length, Args::default())?,
        p::call_method(&Val::Float(0.1f64), S::as_integer_ratio, Args::default())?,
        p::call_method(&Val::Float(2.0f64), S::is_integer, Args::default())?,
        p::builtins::float(&__k(164))?,
        p::builtins::float(&__k(165))?,
        p::call_method(&__k(92), S::fromhex, Args::from([__k(166)]))?,
        p::call_method(&Val::Float(0.1f64), S::hex, Args::default())?,
    ]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&run__D, run__v, vec![]))
}
