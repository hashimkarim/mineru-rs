//! `colorsys`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "colorsys";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5)]));
    __set(1, Val::Float(0.3333333333333333f64));
    __set(2, Val::Float(0.16666666666666666f64));
    __set(3, Val::Float(0.6666666666666666f64));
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
pub fn g__ONE_THIRD() -> R {
    __g(1)
}
pub fn g__ONE_SIXTH() -> R {
    __g(2)
}
pub fn g__TWO_THIRD() -> R {
    __g(3)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "rgb_to_yiq" => rgb_to_yiq__f(),
        "yiq_to_rgb" => yiq_to_rgb__f(),
        "rgb_to_hls" => rgb_to_hls__f(),
        "hls_to_rgb" => hls_to_rgb__f(),
        "_v" => _v__f(),
        "rgb_to_hsv" => rgb_to_hsv__f(),
        "hsv_to_rgb" => hsv_to_rgb__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(11); static __K: p::Globals = p::Globals::new(6); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("rgb_to_yiq"),
    || Val::str("yiq_to_rgb"),
    || Val::str("rgb_to_hls"),
    || Val::str("hls_to_rgb"),
    || Val::str("rgb_to_hsv"),
    || Val::str("hsv_to_rgb"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "ONE_THIRD",
    "ONE_SIXTH",
    "TWO_THIRD",
    "rgb_to_yiq",
    "yiq_to_rgb",
    "rgb_to_hls",
    "hls_to_rgb",
    "_v",
    "rgb_to_hsv",
    "hsv_to_rgb",
];
pub fn rgb_to_yiq(mut r: Val, mut g: Val, mut b: Val) -> R {
    let mut y = Val::Unbound;
    let mut i = Val::Unbound;
    let mut q = Val::Unbound;
    y = p::add(&p::add(&p::mul(0.3f64, &r)?, &p::mul(0.59f64, &g)?)?, &p::mul(0.11f64, &b)?)?;
    i = p::sub(&p::mul(0.74f64, &p::sub(&r, &y)?)?, &p::mul(0.27f64, &p::sub(&b, &y)?)?)?;
    q = p::add(&p::mul(0.48f64, &p::sub(&r, &y)?)?, &p::mul(0.41f64, &p::sub(&b, &y)?)?)?;
    return Ok(Val::tuple([y.clone(), i.clone(), q.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rgb_to_yiq__v(a: &mut [Val]) -> R {
    rgb_to_yiq(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static rgb_to_yiq__D: p::FnDef = p::FnDef {
    name: "rgb_to_yiq",
    qualname: "rgb_to_yiq",
    module: __NAME,
    params: &[(S::r, p::Kind::Normal), (S::g, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn rgb_to_yiq__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&rgb_to_yiq__D, rgb_to_yiq__v, vec![]))
}
pub fn yiq_to_rgb(mut y: Val, mut i: Val, mut q: Val) -> R {
    let mut r = Val::Unbound;
    let mut g = Val::Unbound;
    let mut b = Val::Unbound;
    r = p::add(&p::add(&y, &p::mul(0.9468822170900693f64, &i)?)?, &p::mul(0.6235565819861433f64, &q)?)?;
    g = p::sub(&p::sub(&y, &p::mul(0.27478764629897834f64, &i)?)?, &p::mul(0.6356910791873801f64, &q)?)?;
    b = p::add(&p::sub(&y, &p::mul(1.1085450346420322f64, &i)?)?, &p::mul(1.7090069284064666f64, &q)?)?;
    if p::lt(&r, 0.0f64)? {
        r = Val::Float(0.0f64);
    }
    if p::lt(&g, 0.0f64)? {
        g = Val::Float(0.0f64);
    }
    if p::lt(&b, 0.0f64)? {
        b = Val::Float(0.0f64);
    }
    if p::gt(&r, 1.0f64)? {
        r = Val::Float(1.0f64);
    }
    if p::gt(&g, 1.0f64)? {
        g = Val::Float(1.0f64);
    }
    if p::gt(&b, 1.0f64)? {
        b = Val::Float(1.0f64);
    }
    return Ok(Val::tuple([r.clone(), g.clone(), b.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn yiq_to_rgb__v(a: &mut [Val]) -> R {
    yiq_to_rgb(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static yiq_to_rgb__D: p::FnDef = p::FnDef {
    name: "yiq_to_rgb",
    qualname: "yiq_to_rgb",
    module: __NAME,
    params: &[(S::y, p::Kind::Normal), (S::i, p::Kind::Normal), (S::q, p::Kind::Normal)],
};
pub fn yiq_to_rgb__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&yiq_to_rgb__D, yiq_to_rgb__v, vec![]))
}
pub fn rgb_to_hls(mut r: Val, mut g: Val, mut b: Val) -> R {
    let mut maxc = Val::Unbound;
    let mut minc = Val::Unbound;
    let mut sumc = Val::Unbound;
    let mut rangec = Val::Unbound;
    let mut l = Val::Unbound;
    let mut s = Val::Unbound;
    let mut rc = Val::Unbound;
    let mut gc = Val::Unbound;
    let mut bc = Val::Unbound;
    let mut h = Val::Unbound;
    maxc = p::builtins::max(Args::from([r.clone(), g.clone(), b.clone()]))?;
    minc = p::builtins::min(Args::from([r.clone(), g.clone(), b.clone()]))?;
    sumc = p::add(&maxc, &minc)?;
    rangec = p::sub(&maxc, &minc)?;
    l = p::div(&sumc, 2.0f64)?;
    if p::eq(&minc, &maxc)? {
        return Ok(Val::tuple([Val::Float(0.0f64), l.clone(), Val::Float(0.0f64)]));
    }
    if p::le(&l, 0.5f64)? {
        s = p::div(&rangec, &sumc)?;
    } else {
        s = p::div(&rangec, &p::sub(&p::sub(2.0f64, &maxc)?, &minc)?)?;
    }
    rc = p::div(&p::sub(&maxc, &r)?, &rangec)?;
    gc = p::div(&p::sub(&maxc, &g)?, &rangec)?;
    bc = p::div(&p::sub(&maxc, &b)?, &rangec)?;
    if p::eq(&r, &maxc)? {
        h = p::sub(&bc, &gc)?;
    } else {
        if p::eq(&g, &maxc)? {
            h = p::sub(&p::add(2.0f64, &rc)?, &bc)?;
        } else {
            h = p::sub(&p::add(4.0f64, &gc)?, &rc)?;
        }
    }
    h = p::modulo(&p::div(&h, 6.0f64)?, 1.0f64)?;
    return Ok(Val::tuple([h.clone(), l.clone(), s.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rgb_to_hls__v(a: &mut [Val]) -> R {
    rgb_to_hls(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static rgb_to_hls__D: p::FnDef = p::FnDef {
    name: "rgb_to_hls",
    qualname: "rgb_to_hls",
    module: __NAME,
    params: &[(S::r, p::Kind::Normal), (S::g, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn rgb_to_hls__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&rgb_to_hls__D, rgb_to_hls__v, vec![]))
}
pub fn hls_to_rgb(mut h: Val, mut l: Val, mut s: Val) -> R {
    let mut m2 = Val::Unbound;
    let mut m1 = Val::Unbound;
    if p::eq(&s, 0.0f64)? {
        return Ok(Val::tuple([l.clone(), l.clone(), l.clone()]));
    }
    if p::le(&l, 0.5f64)? {
        m2 = p::mul(&l, &p::add(1.0f64, &s)?)?;
    } else {
        m2 = p::sub(&p::add(&l, &s)?, &p::mul(&l, &s)?)?;
    }
    m1 = p::sub(&p::mul(2.0f64, &l)?, &m2)?;
    return Ok(Val::tuple([
        _v(m1.clone(), m2.clone(), p::add(&h, &__g(1)?)?)?,
        _v(m1.clone(), m2.clone(), h.clone())?,
        _v(m1.clone(), m2.clone(), p::sub(&h, &__g(1)?)?)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn hls_to_rgb__v(a: &mut [Val]) -> R {
    hls_to_rgb(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static hls_to_rgb__D: p::FnDef = p::FnDef {
    name: "hls_to_rgb",
    qualname: "hls_to_rgb",
    module: __NAME,
    params: &[(S::h, p::Kind::Normal), (S::l, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn hls_to_rgb__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&hls_to_rgb__D, hls_to_rgb__v, vec![]))
}
pub fn _v(mut m1: Val, mut m2: Val, mut hue: Val) -> R {
    hue = p::modulo(&hue, 1.0f64)?;
    if p::lt(&hue, &__g(2)?)? {
        return Ok(p::add(&m1, &p::mul(&p::mul(&p::sub(&m2, &m1)?, &hue)?, 6.0f64)?)?);
    }
    if p::lt(&hue, 0.5f64)? {
        return Ok(m2.clone());
    }
    if p::lt(&hue, &__g(3)?)? {
        return Ok(p::add(&m1, &p::mul(&p::mul(&p::sub(&m2, &m1)?, &p::sub(&__g(3)?, &hue)?)?, 6.0f64)?)?);
    }
    return Ok(m1.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _v__v(a: &mut [Val]) -> R {
    _v(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _v__D: p::FnDef = p::FnDef {
    name: "_v",
    qualname: "_v",
    module: __NAME,
    params: &[(S::m1, p::Kind::Normal), (S::m2, p::Kind::Normal), (S::hue, p::Kind::Normal)],
};
pub fn _v__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&_v__D, _v__v, vec![]))
}
pub fn rgb_to_hsv(mut r: Val, mut g: Val, mut b: Val) -> R {
    let mut maxc = Val::Unbound;
    let mut minc = Val::Unbound;
    let mut rangec = Val::Unbound;
    let mut v = Val::Unbound;
    let mut s = Val::Unbound;
    let mut rc = Val::Unbound;
    let mut gc = Val::Unbound;
    let mut bc = Val::Unbound;
    let mut h = Val::Unbound;
    maxc = p::builtins::max(Args::from([r.clone(), g.clone(), b.clone()]))?;
    minc = p::builtins::min(Args::from([r.clone(), g.clone(), b.clone()]))?;
    rangec = p::sub(&maxc, &minc)?;
    v = maxc.clone();
    if p::eq(&minc, &maxc)? {
        return Ok(Val::tuple([Val::Float(0.0f64), Val::Float(0.0f64), v.clone()]));
    }
    s = p::div(&rangec, &maxc)?;
    rc = p::div(&p::sub(&maxc, &r)?, &rangec)?;
    gc = p::div(&p::sub(&maxc, &g)?, &rangec)?;
    bc = p::div(&p::sub(&maxc, &b)?, &rangec)?;
    if p::eq(&r, &maxc)? {
        h = p::sub(&bc, &gc)?;
    } else {
        if p::eq(&g, &maxc)? {
            h = p::sub(&p::add(2.0f64, &rc)?, &bc)?;
        } else {
            h = p::sub(&p::add(4.0f64, &gc)?, &rc)?;
        }
    }
    h = p::modulo(&p::div(&h, 6.0f64)?, 1.0f64)?;
    return Ok(Val::tuple([h.clone(), s.clone(), v.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rgb_to_hsv__v(a: &mut [Val]) -> R {
    rgb_to_hsv(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static rgb_to_hsv__D: p::FnDef = p::FnDef {
    name: "rgb_to_hsv",
    qualname: "rgb_to_hsv",
    module: __NAME,
    params: &[(S::r, p::Kind::Normal), (S::g, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn rgb_to_hsv__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&rgb_to_hsv__D, rgb_to_hsv__v, vec![]))
}
pub fn hsv_to_rgb(mut h: Val, mut s: Val, mut v: Val) -> R {
    let mut i = Val::Unbound;
    let mut f = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut q = Val::Unbound;
    let mut t = Val::Unbound;
    if p::eq(&s, 0.0f64)? {
        return Ok(Val::tuple([v.clone(), v.clone(), v.clone()]));
    }
    i = p::builtins::to_int(&p::mul(&h, 6.0f64)?)?;
    f = p::sub(&p::mul(&h, 6.0f64)?, &i)?;
    p_ = p::mul(&v, &p::sub(1.0f64, &s)?)?;
    q = p::mul(&v, &p::sub(1.0f64, &p::mul(&s, &f)?)?)?;
    t = p::mul(&v, &p::sub(1.0f64, &p::mul(&s, &p::sub(1.0f64, &f)?)?)?)?;
    i = p::modulo(&i, 6i64)?;
    if p::eq(&i, 0i64)? {
        return Ok(Val::tuple([v.clone(), t.clone(), p_.clone()]));
    }
    if p::eq(&i, 1i64)? {
        return Ok(Val::tuple([q.clone(), v.clone(), p_.clone()]));
    }
    if p::eq(&i, 2i64)? {
        return Ok(Val::tuple([p_.clone(), v.clone(), t.clone()]));
    }
    if p::eq(&i, 3i64)? {
        return Ok(Val::tuple([p_.clone(), q.clone(), v.clone()]));
    }
    if p::eq(&i, 4i64)? {
        return Ok(Val::tuple([t.clone(), p_.clone(), v.clone()]));
    }
    if p::eq(&i, 5i64)? {
        return Ok(Val::tuple([v.clone(), p_.clone(), q.clone()]));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn hsv_to_rgb__v(a: &mut [Val]) -> R {
    hsv_to_rgb(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static hsv_to_rgb__D: p::FnDef = p::FnDef {
    name: "hsv_to_rgb",
    qualname: "hsv_to_rgb",
    module: __NAME,
    params: &[(S::h, p::Kind::Normal), (S::s, p::Kind::Normal), (S::v, p::Kind::Normal)],
};
pub fn hsv_to_rgb__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&hsv_to_rgb__D, hsv_to_rgb__v, vec![]))
}
