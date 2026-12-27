//! `email.encoders`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.encoders";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3)]));
    crate::quopri::__init()?;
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
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_bencode" => __k(6),
        "_encodestring" => crate::quopri::encodestring__f(),
        "_qencode" => _qencode__f(),
        "encode_base64" => encode_base64__f(),
        "encode_quopri" => encode_quopri__f(),
        "encode_7or8bit" => encode_7or8bit__f(),
        "encode_noop" => encode_noop__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(6); static __K: p::Globals = p::Globals::new(13); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("encode_7or8bit"),
    || Val::str("encode_base64"),
    || Val::str("encode_noop"),
    || Val::str("encode_quopri"),
    || Val::bytes(b" "),
    || Val::bytes(b"=20"),
    || p::native_attr(&p::codecs::base64::module(), S::encodebytes),
    || Val::str("ascii"),
    || Val::str("base64"),
    || Val::str("Content-Transfer-Encoding"),
    || Val::str("quoted-printable"),
    || Val::str("7bit"),
    || Val::str("8bit"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "_qencode", "encode_base64", "encode_quopri", "encode_7or8bit", "encode_noop"];
pub fn _qencode(mut s: Val) -> R {
    let mut enc = Val::Unbound;
    enc = crate::quopri::encodestring(s.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&enc, S::replace, Args::from([__k(4), __k(5)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _qencode__v(a: &mut [Val]) -> R {
    _qencode(std::mem::take(&mut a[0]))
}
static _qencode__D: p::FnDef =
    p::FnDef { name: "_qencode", qualname: "_qencode", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn _qencode__f() -> Val {
    p::cached(&__G, 1, || p::Func::plain(&_qencode__D, _qencode__v, vec![]))
}
pub fn encode_base64(mut msg: Val) -> R {
    let mut orig = Val::Unbound;
    let mut encdata = Val::Unbound;
    orig = p::call_method(&msg, S::get_payload, Args::default().with(S::decode, Val::Bool(true)))?;
    encdata = p::construct(T::Str, Args::from([p::call(&__k(6), Args::from([orig.clone()]))?, __k(7)]))?;
    p::call_method(&msg, S::set_payload, Args::from([encdata.clone()]))?;
    let t1_ = __k(8);
    p::setitem(&msg, &__k(9), t1_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_base64__v(a: &mut [Val]) -> R {
    encode_base64(std::mem::take(&mut a[0]))
}
static encode_base64__D: p::FnDef =
    p::FnDef { name: "encode_base64", qualname: "encode_base64", module: __NAME, params: &[(S::msg, p::Kind::Normal)] };
pub fn encode_base64__f() -> Val {
    p::cached(&__G, 2, || p::Func::plain(&encode_base64__D, encode_base64__v, vec![]))
}
pub fn encode_quopri(mut msg: Val) -> R {
    let mut orig = Val::Unbound;
    let mut encdata = Val::Unbound;
    orig = p::call_method(&msg, S::get_payload, Args::default().with(S::decode, Val::Bool(true)))?;
    encdata = _qencode(orig.clone())?;
    p::call_method(&msg, S::set_payload, Args::from([encdata.clone()]))?;
    let t2_ = __k(10);
    p::setitem(&msg, &__k(9), t2_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_quopri__v(a: &mut [Val]) -> R {
    encode_quopri(std::mem::take(&mut a[0]))
}
static encode_quopri__D: p::FnDef =
    p::FnDef { name: "encode_quopri", qualname: "encode_quopri", module: __NAME, params: &[(S::msg, p::Kind::Normal)] };
pub fn encode_quopri__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&encode_quopri__D, encode_quopri__v, vec![]))
}
pub fn encode_7or8bit(mut msg: Val) -> R {
    let mut orig = Val::Unbound;
    orig = p::call_method(&msg, S::get_payload, Args::default().with(S::decode, Val::Bool(true)))?;
    if orig.is_none() {
        let t3_ = __k(11);
        p::setitem(&msg, &__k(9), t3_)?;
        return Ok(Val::None);
    }
    let r5_: R<()> = 'try4_: {
        p::t!('try4_, p::call_method(&orig, S::decode, Args::from([__k(7)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {
            let t7_ = __k(11);
            p::setitem(&msg, &__k(9), t7_)?;
        }
        Err(e6_) => {
            if e6_.is(T::UnicodeError) {
                let t8_ = __k(12);
                p::setitem(&msg, &__k(9), t8_)?;
            } else {
                return Err(e6_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_7or8bit__v(a: &mut [Val]) -> R {
    encode_7or8bit(std::mem::take(&mut a[0]))
}
static encode_7or8bit__D: p::FnDef = p::FnDef {
    name: "encode_7or8bit",
    qualname: "encode_7or8bit",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal)],
};
pub fn encode_7or8bit__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&encode_7or8bit__D, encode_7or8bit__v, vec![]))
}
pub fn encode_noop(mut msg: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_noop__v(a: &mut [Val]) -> R {
    encode_noop(std::mem::take(&mut a[0]))
}
static encode_noop__D: p::FnDef =
    p::FnDef { name: "encode_noop", qualname: "encode_noop", module: __NAME, params: &[(S::msg, p::Kind::Normal)] };
pub fn encode_noop__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&encode_noop__D, encode_noop__v, vec![]))
}
