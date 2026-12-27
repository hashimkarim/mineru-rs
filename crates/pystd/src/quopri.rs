//! `quopri`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "quopri";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3)]));
    __set(1, __k(4));
    __set(2, Val::Int(76i64));
    __set(3, __k(5));
    __set(4, __k(6));
    let r2_: R<()> = 'try1_: {
        __set(5, __k(7));
        __set(6, __k(8));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(5, Val::None);
                __set(6, Val::None);
            } else {
                return Err(e3_);
            }
        }
    }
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
pub fn g____all__() -> R {
    __g(0)
}
pub fn g__ESCAPE() -> R {
    __g(1)
}
pub fn g__MAXLINESIZE() -> R {
    __g(2)
}
pub fn g__HEX() -> R {
    __g(3)
}
pub fn g__EMPTYSTRING() -> R {
    __g(4)
}
pub fn g__a2b_qp() -> R {
    __g(5)
}
pub fn g__b2a_qp() -> R {
    __g(6)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "needsquoting" => needsquoting__f(),
        "quote" => quote__f(),
        "encode" => encode__f(),
        "encodestring" => encodestring__f(),
        "decode" => decode__f(),
        "decodestring" => decodestring__f(),
        "ishex" => ishex__f(),
        "unhex" => unhex__f(),
        "main" => main__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(16); static __K: p::Globals = p::Globals::new(41); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("encode"),
    || Val::str("decode"),
    || Val::str("encodestring"),
    || Val::str("decodestring"),
    || Val::bytes(b"="),
    || Val::bytes(b"0123456789ABCDEF"),
    || Val::bytes(b""),
    || p::native_attr(&p::codecs::binascii::module(), S::a2b_qp),
    || p::native_attr(&p::codecs::binascii::module(), S::b2a_qp),
    || Val::bytes(b" \x09"),
    || Val::bytes(b"_"),
    || Val::bytes(b" "),
    || Val::bytes(b"~"),
    || Val::bytes(b"."),
    || Val::bytes(b"\x0a"),
    || Val::bytes(b"=\x0a"),
    || Val::bytes(b" \x09\x0d"),
    || Val::bytes(b"0"),
    || Val::bytes(b"9"),
    || Val::bytes(b"a"),
    || Val::bytes(b"f"),
    || Val::bytes(b"A"),
    || Val::bytes(b"F"),
    || Val::str("0"),
    || Val::str("a"),
    || Val::str("non-hex digit "),
    || p::stub("getopt.getopt"),
    || p::native_attr(&p::os::sys::module(), S::argv),
    || Val::str("td"),
    || p::stub("getopt.error"),
    || p::native_attr(&p::os::sys::module(), S::stderr),
    || Val::str("usage: quopri [-t | -d] [file] ..."),
    || Val::str("-t: quote tabs"),
    || Val::str("-d: decode; default encode"),
    || Val::str("-t and -d are mutually exclusive"),
    || Val::str("-"),
    || p::native_attr(&p::os::sys::module(), S::stdin),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("rb"),
    || Val::str("%s: can't open (%s)\n"),
    || p::native_attr(&p::os::sys::module(), S::stdout),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "ESCAPE",
    "MAXLINESIZE",
    "HEX",
    "EMPTYSTRING",
    "a2b_qp",
    "b2a_qp",
    "needsquoting",
    "quote",
    "encode",
    "encodestring",
    "decode",
    "decodestring",
    "ishex",
    "unhex",
    "main",
];
pub fn needsquoting(mut c: Val, mut quotetabs: Val, mut header: Val) -> R {
    if !p::is_a(&c, T::Bytes) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if p::contains(&__k(9), &c)? {
        return Ok(quotetabs.clone());
    }
    if p::eq(&c, &__k(10))? {
        return Ok(header.clone());
    }
    return Ok({
        let t6_ = p::eq_v(&c, &__g(1)?)?;
        if !p::truthy(&t6_)? {
            Val::Bool(
                !({
                    let t4_ = __k(11);
                    let t5_ = c.clone();
                    if !p::le(&t4_, &t5_)? { false } else { p::le(&t5_, &__k(12))? }
                }),
            )
        } else {
            t6_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn needsquoting__v(a: &mut [Val]) -> R {
    needsquoting(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static needsquoting__D: p::FnDef = p::FnDef {
    name: "needsquoting",
    qualname: "needsquoting",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal), (S::quotetabs, p::Kind::Normal), (S::header, p::Kind::Normal)],
};
pub fn needsquoting__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&needsquoting__D, needsquoting__v, vec![]))
}
pub fn quote(mut c: Val) -> R {
    if !(p::is_a(&c, T::Bytes) && p::eq(p::len(&c)?, 1i64)?) {
        return Err(p::exc(T::AssertionError, ""));
    }
    c = p::builtins::ord(&c)?;
    return Ok(p::add(
        &__g(1)?,
        &p::construct(
            T::Bytes,
            Args::from([Val::tuple([
                p::getitem(&__g(3)?, &p::floordiv(&c, 16i64)?)?,
                p::getitem(&__g(3)?, &p::modulo(&c, 16i64)?)?,
            ])]),
        )?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote__v(a: &mut [Val]) -> R {
    quote(std::mem::take(&mut a[0]))
}
static quote__D: p::FnDef =
    p::FnDef { name: "quote", qualname: "quote", module: __NAME, params: &[(S::c, p::Kind::Normal)] };
pub fn quote__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&quote__D, quote__v, vec![]))
}
pub fn encode_write_7(mut s: Val, mut output: Val, mut lineEnd: Val) -> R {
    if (p::truthy(&s)? && p::contains(&__k(9), &p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?)?) {
        p::call_method(
            &output,
            S::write,
            Args::from([p::add(
                &p::add(
                    &p::slice(&s, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                    &quote(p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?)?,
                )?,
                &lineEnd,
            )?]),
        )?;
    } else {
        if p::eq(&s, &__k(13))? {
            p::call_method(&output, S::write, Args::from([p::add(&quote(s.clone())?, &lineEnd)?]))?;
        } else {
            p::call_method(&output, S::write, Args::from([p::add(&s, &lineEnd)?]))?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_write_7__v(a: &mut [Val]) -> R {
    encode_write_7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static encode_write_7__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "encode.<locals>.write",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::output, p::Kind::Normal), (S::lineEnd, p::Kind::Normal)],
};
pub fn encode(mut input: Val, mut output: Val, mut quotetabs: Val, mut header: Val) -> R {
    let mut data = Val::Unbound;
    let mut odata = Val::Unbound;
    let mut write = Val::Unbound;
    let mut prevline = Val::Unbound;
    let mut line = Val::Unbound;
    let mut outline = Val::Unbound;
    let mut stripped = Val::Unbound;
    let mut c = Val::Unbound;
    let mut thisline = Val::Unbound;
    if !__g(6)?.is_none() {
        data = p::call_method(&input, S::read, Args::default())?;
        odata = p::call(
            &__g(6)?,
            Args::from([data.clone()]).with(S::quotetabs, quotetabs.clone()).with(S::header, header.clone()),
        )?;
        p::call_method(&output, S::write, Args::from([odata.clone()]))?;
        return Ok(Val::None);
    }
    write = p::Func::plain(&encode_write_7__D, encode_write_7__v, vec![Val::Unbound, output.clone(), __k(14)]);
    prevline = Val::None;
    'l9_: while p::truthy(&{
        let t8_ = p::call_method(&input.clone(), S::readline, Args::default())?;
        line = t8_.clone();
        t8_
    })? {
        outline = Val::list(vec![]);
        stripped = __k(6);
        if p::eq(&p::slice(&line, &Val::Int((-1i64)), &Val::None, &Val::None)?, &__k(14))? {
            line = p::slice(&line, &Val::None, &Val::Int((-1i64)), &Val::None)?;
            stripped = __k(14);
        }
        let mut it10_ = p::iter(&line)?;
        'l12_: while let Some(t11_) = it10_.next()? {
            c = t11_;
            c = p::construct(T::Bytes, Args::from([Val::tuple([c.clone()])]))?;
            if p::truthy(&needsquoting(c.clone(), quotetabs.clone(), header.clone())?)? {
                c = quote(c.clone())?;
            }
            if (p::truthy(&header)? && p::eq(&c, &__k(11))?) {
                p::call_method(&outline, S::append, Args::from([__k(10)]))?;
            } else {
                p::call_method(&outline, S::append, Args::from([c.clone()]))?;
            }
        }
        if !prevline.is_none() {
            p::call(&write, Args::from([prevline.clone()]))?;
        }
        thisline = p::call_method(&__g(4)?, S::join, Args::from([outline.clone()]))?;
        'l13_: while p::gt(p::len(&thisline)?, &__g(2)?)? {
            p::call(
                &write,
                Args::from([p::slice(&thisline, &Val::None, &p::sub(&__g(2)?, 1i64)?, &Val::None)?])
                    .with(S::lineEnd, __k(15)),
            )?;
            thisline = p::slice(&thisline, &p::sub(&__g(2)?, 1i64)?, &Val::None, &Val::None)?;
        }
        prevline = thisline.clone();
    }
    if !prevline.is_none() {
        p::call(&write, Args::from([prevline.clone()]).with(S::lineEnd, (*p::bound(&stripped, "stripped")?).clone()))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode__v(a: &mut [Val]) -> R {
    encode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static encode__D: p::FnDef = p::FnDef {
    name: "encode",
    qualname: "encode",
    module: __NAME,
    params: &[
        (S::input, p::Kind::Normal),
        (S::output, p::Kind::Normal),
        (S::quotetabs, p::Kind::Normal),
        (S::header, p::Kind::Normal),
    ],
};
pub fn encode__f() -> Val {
    p::cached(&__G, 9, || {
        p::Func::plain(&encode__D, encode__v, vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)])
    })
}
pub fn encodestring(mut s: Val, mut quotetabs: Val, mut header: Val) -> R {
    let mut infp = Val::Unbound;
    let mut outfp = Val::Unbound;
    if !__g(6)?.is_none() {
        return Ok(p::call(
            &__g(6)?,
            Args::from([s.clone()]).with(S::quotetabs, quotetabs.clone()).with(S::header, header.clone()),
        )?);
    }
    infp = p::io::BytesIO(Args::from([s.clone()]))?;
    outfp = p::io::BytesIO(Args::default())?;
    encode(infp.clone(), outfp.clone(), quotetabs.clone(), header.clone())?;
    return Ok(p::call_method(&outfp, S::getvalue, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encodestring__v(a: &mut [Val]) -> R {
    encodestring(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static encodestring__D: p::FnDef = p::FnDef {
    name: "encodestring",
    qualname: "encodestring",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::quotetabs, p::Kind::Normal), (S::header, p::Kind::Normal)],
};
pub fn encodestring__f() -> Val {
    p::cached(&__G, 10, || {
        p::Func::plain(&encodestring__D, encodestring__v, vec![Val::Unbound, Val::Bool(false), Val::Bool(false)])
    })
}
pub fn decode(mut input: Val, mut output: Val, mut header: Val) -> R {
    let mut data = Val::Unbound;
    let mut odata = Val::Unbound;
    let mut new = Val::Unbound;
    let mut line = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut partial = Val::Unbound;
    let mut c = Val::Unbound;
    if !__g(5)?.is_none() {
        data = p::call_method(&input, S::read, Args::default())?;
        odata = p::call(&__g(5)?, Args::from([data.clone()]).with(S::header, header.clone()))?;
        p::call_method(&output, S::write, Args::from([odata.clone()]))?;
        return Ok(Val::None);
    }
    new = __k(6);
    'l15_: while p::truthy(&{
        let t14_ = p::call_method(&input.clone(), S::readline, Args::default())?;
        line = t14_.clone();
        t14_
    })? {
        let t16_ = Val::Int(0i64);
        let t17_ = Val::Int(p::len(&line)?);
        i = t16_;
        n = t17_;
        if (p::gt(&n, 0i64)? && p::eq(&p::slice(&line, &p::sub(&n, 1i64)?, &n, &Val::None)?, &__k(14))?) {
            partial = Val::Int(0i64);
            n = p::sub(&n, 1i64)?;
            'l18_: while (p::gt(&n, 0i64)?
                && p::contains(&__k(16), &p::slice(&line, &p::sub(&n, 1i64)?, &n, &Val::None)?)?)
            {
                n = p::sub(&n, 1i64)?;
            }
        } else {
            partial = Val::Int(1i64);
        }
        'l19_: while p::lt(&i, &n)? {
            c = p::slice(&line, &i, &p::add(&i, 1i64)?, &Val::None)?;
            if (p::eq(&c, &__k(10))? && p::truthy(&header)?) {
                new = p::add(&new, &__k(11))?;
                i = p::add(&i, 1i64)?;
            } else {
                if p::ne(&c, &__g(1)?)? {
                    new = p::add(&new, &c)?;
                    i = p::add(&i, 1i64)?;
                } else {
                    if (p::eq(&p::add(&i, 1i64)?, &n)? && !p::truthy(&partial)?) {
                        partial = Val::Int(1i64);
                        break 'l19_;
                    } else {
                        if (p::lt(&p::add(&i, 1i64)?, &n)?
                            && p::eq(&p::slice(&line, &p::add(&i, 1i64)?, &p::add(&i, 2i64)?, &Val::None)?, &__g(1)?)?)
                        {
                            new = p::add(&new, &__g(1)?)?;
                            i = p::add(&i, 2i64)?;
                        } else {
                            if (p::lt(&p::add(&i, 2i64)?, &n)?
                                && p::truthy(&ishex(p::slice(
                                    &line,
                                    &p::add(&i, 1i64)?,
                                    &p::add(&i, 2i64)?,
                                    &Val::None,
                                )?)?)?
                                && p::truthy(&ishex(p::slice(
                                    &line,
                                    &p::add(&i, 2i64)?,
                                    &p::add(&i, 3i64)?,
                                    &Val::None,
                                )?)?)?)
                            {
                                new = p::add(
                                    &new,
                                    &p::construct(
                                        T::Bytes,
                                        Args::from([Val::tuple([unhex(p::slice(
                                            &line,
                                            &p::add(&i, 1i64)?,
                                            &p::add(&i, 3i64)?,
                                            &Val::None,
                                        )?)?])]),
                                    )?,
                                )?;
                                i = p::add(&i, 3i64)?;
                            } else {
                                new = p::add(&new, &c)?;
                                i = p::add(&i, 1i64)?;
                            }
                        }
                    }
                }
            }
        }
        if !p::truthy(&partial)? {
            p::call_method(&output, S::write, Args::from([p::add(&new, &__k(14))?]))?;
            new = __k(6);
        }
    }
    if p::truthy(&new)? {
        p::call_method(&output, S::write, Args::from([new.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode__v(a: &mut [Val]) -> R {
    decode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static decode__D: p::FnDef = p::FnDef {
    name: "decode",
    qualname: "decode",
    module: __NAME,
    params: &[(S::input, p::Kind::Normal), (S::output, p::Kind::Normal), (S::header, p::Kind::Normal)],
};
pub fn decode__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&decode__D, decode__v, vec![Val::Unbound, Val::Unbound, Val::Bool(false)]))
}
pub fn decodestring(mut s: Val, mut header: Val) -> R {
    let mut infp = Val::Unbound;
    let mut outfp = Val::Unbound;
    if !__g(5)?.is_none() {
        return Ok(p::call(&__g(5)?, Args::from([s.clone()]).with(S::header, header.clone()))?);
    }
    infp = p::io::BytesIO(Args::from([s.clone()]))?;
    outfp = p::io::BytesIO(Args::default())?;
    decode(infp.clone(), outfp.clone(), header.clone())?;
    return Ok(p::call_method(&outfp, S::getvalue, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decodestring__v(a: &mut [Val]) -> R {
    decodestring(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static decodestring__D: p::FnDef = p::FnDef {
    name: "decodestring",
    qualname: "decodestring",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::header, p::Kind::Normal)],
};
pub fn decodestring__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&decodestring__D, decodestring__v, vec![Val::Unbound, Val::Bool(false)]))
}
pub fn ishex(mut c: Val) -> R {
    if !p::is_a(&c, T::Bytes) {
        return Err(p::exc(T::AssertionError, ""));
    }
    return Ok(Val::Bool(
        (({
            let t20_ = __k(17);
            let t21_ = c.clone();
            if !p::le(&t20_, &t21_)? { false } else { p::le(&t21_, &__k(18))? }
        }) || ({
            let t22_ = __k(19);
            let t23_ = c.clone();
            if !p::le(&t22_, &t23_)? { false } else { p::le(&t23_, &__k(20))? }
        }) || ({
            let t24_ = __k(21);
            let t25_ = c.clone();
            if !p::le(&t24_, &t25_)? { false } else { p::le(&t25_, &__k(22))? }
        })),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ishex__v(a: &mut [Val]) -> R {
    ishex(std::mem::take(&mut a[0]))
}
static ishex__D: p::FnDef =
    p::FnDef { name: "ishex", qualname: "ishex", module: __NAME, params: &[(S::c, p::Kind::Normal)] };
pub fn ishex__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&ishex__D, ishex__v, vec![]))
}
pub fn unhex(mut s: Val) -> R {
    let mut bits = Val::Unbound;
    let mut c = Val::Unbound;
    let mut i = Val::Unbound;
    bits = Val::Int(0i64);
    let mut it26_ = p::iter(&s)?;
    'l28_: while let Some(t27_) = it26_.next()? {
        c = t27_;
        c = p::construct(T::Bytes, Args::from([Val::tuple([c.clone()])]))?;
        if ({
            let t29_ = __k(17);
            let t30_ = c.clone();
            if !p::le(&t29_, &t30_)? { false } else { p::le(&t30_, &__k(18))? }
        }) {
            i = p::builtins::ord(&__k(23))?;
        } else {
            if ({
                let t31_ = __k(19);
                let t32_ = c.clone();
                if !p::le(&t31_, &t32_)? { false } else { p::le(&t32_, &__k(20))? }
            }) {
                i = p::sub(&p::builtins::ord(&__k(24))?, 10i64)?;
            } else {
                if ({
                    let t33_ = __k(21);
                    let t34_ = c.clone();
                    if !p::le(&t33_, &t34_)? { false } else { p::le(&t34_, &__k(22))? }
                }) {
                    i = p::sub(&p::builtins::ord(&__k(21))?, 10i64)?;
                } else {
                    if !false {
                        return Err(p::raised(
                            p::construct(T::AssertionError, Args::from([p::add(&__k(25), &Val::Str(p::repr(&c)?))?]))
                                .unwrap_or_else(|e| e.val()),
                        ));
                    }
                }
            }
        }
        bits = p::add(&p::mul(&bits, 16i64)?, &p::sub(&p::builtins::ord(&c)?, &(*p::bound(&i, "i")?))?)?;
    }
    return Ok(bits.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unhex__v(a: &mut [Val]) -> R {
    unhex(std::mem::take(&mut a[0]))
}
static unhex__D: p::FnDef =
    p::FnDef { name: "unhex", qualname: "unhex", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn unhex__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&unhex__D, unhex__v, vec![]))
}
pub fn main() -> R {
    let mut opts = Val::Unbound;
    let mut args = Val::Unbound;
    let mut msg = Val::Unbound;
    let mut deco = Val::Unbound;
    let mut tabs = Val::Unbound;
    let mut o = Val::Unbound;
    let mut a = Val::Unbound;
    let mut sts = Val::Unbound;
    let mut file = Val::Unbound;
    let mut fp = Val::Unbound;
    let r36_: R<()> = 'try35_: {
        let t38_ = p::t!('try35_, p::call(&__k(26), Args::from([p::t!('try35_, p::slice(&__k(27), &Val::Int(1i64), &Val::None, &Val::None)), __k(28)])));
        let [t39_, t40_] = p::t!('try35_, p::unpack::<2>(&t38_));
        opts = t39_;
        args = t40_;
        #[allow(unreachable_code)]
        Ok(())
    };
    match r36_ {
        Ok(()) => {}
        Err(e37_) => {
            if e37_.matches(&__k(29))? {
                msg = e37_.val();
                let t41_ = __k(30);
                p::set_attr(&p::os::sys::module(), S::stdout, t41_)?;
                p::builtins::print(Args::from([msg.clone()]))?;
                p::builtins::print(Args::from([__k(31)]))?;
                p::builtins::print(Args::from([__k(32)]))?;
                p::builtins::print(Args::from([__k(33)]))?;
                p::os::sys::exit(Args::from([Val::Int(2i64)]))?;
                msg = Val::Unbound;
            } else {
                return Err(e37_);
            }
        }
    }
    deco = Val::Bool(false);
    tabs = Val::Bool(false);
    let mut it42_ = p::iter(&(*p::bound(&opts, "opts")?))?;
    'l44_: while let Some(t43_) = it42_.next()? {
        let [t45_, t46_] = p::unpack::<2>(&t43_)?;
        o = t45_;
        a = t46_;
        if p::eq_str(&o, "-t")? {
            tabs = Val::Bool(true);
        }
        if p::eq_str(&o, "-d")? {
            deco = Val::Bool(true);
        }
    }
    if (p::truthy(&tabs)? && p::truthy(&deco)?) {
        let t47_ = __k(30);
        p::set_attr(&p::os::sys::module(), S::stdout, t47_)?;
        p::builtins::print(Args::from([__k(34)]))?;
        p::os::sys::exit(Args::from([Val::Int(2i64)]))?;
    }
    if !p::truthy(&(*p::bound(&args, "args")?))? {
        args = Val::list(vec![__k(35)]);
    }
    sts = Val::Int(0i64);
    let mut it48_ = p::iter(&(*p::bound(&args, "args")?))?;
    'l50_: while let Some(t49_) = it48_.next()? {
        file = t49_;
        if p::eq_str(&file, "-")? {
            fp = p::attr(&__k(36), S::buffer)?;
        } else {
            let r52_: R<()> = 'try51_: {
                fp = p::t!('try51_, p::call(&__k(37), Args::from([file.clone(), __k(38)])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r52_ {
                Ok(()) => {}
                Err(e53_) => {
                    if e53_.is(T::OSError) {
                        msg = e53_.val();
                        p::call_method(
                            &__k(30),
                            S::write,
                            Args::from([p::modulo(&__k(39), &Val::tuple([file.clone(), msg.clone()]))?]),
                        )?;
                        sts = Val::Int(1i64);
                        continue 'l50_;
                    } else {
                        return Err(e53_);
                    }
                }
            }
        }
        let f55_ = 'fin54_: {
            if p::f!('fin54_, p::truthy(&deco)) {
                p::f!('fin54_, decode(fp.clone(), p::f!('fin54_, p::attr(&__k(40), S::buffer)), Val::Bool(false)));
            } else {
                p::f!('fin54_, encode(fp.clone(), p::f!('fin54_, p::attr(&__k(40), S::buffer)), tabs.clone(), Val::Bool(false)));
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        if !p::eq_str(&file, "-")? {
            p::call_method(&fp, S::close, Args::default())?;
        }
        match f55_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    if p::truthy(&sts)? {
        p::os::sys::exit(Args::from([sts.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn main__v(a: &mut [Val]) -> R {
    main()
}
static main__D: p::FnDef = p::FnDef { name: "main", qualname: "main", module: __NAME, params: &[] };
pub fn main__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&main__D, main__v, vec![]))
}
