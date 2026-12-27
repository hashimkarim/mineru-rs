//! `email.mime.audio`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.audio";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0)]));
    crate::email::__init()?;
    crate::email::encoders::__init()?;
    crate::email::__init()?;
    crate::email::mime::__init()?;
    crate::email::mime::nonmultipart::__init()?;
    __set(1, crate::email::mime::nonmultipart::g__MIMENonMultipart()?);
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &MIMEAudio___init___1__D,
                MIMEAudio___init___1__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::None,
                    crate::email::encoders::encode_base64__f(),
                    Val::None,
                    Val::Unbound,
                ],
            ),
        );
        let made = p::build_class(
            "MIMEAudio",
            "MIMEAudio",
            __NAME,
            vec![crate::email::mime::nonmultipart::g__MIMENonMultipart()?],
            ns,
        )?;
        made
    });
    __set(3, Val::list(vec![]));
    __set(4, p::call1(&rule__f(), p::Func::plain(&_aiff_8__D, _aiff_8__v, vec![]))?);
    __set(5, p::call1(&rule__f(), p::Func::plain(&_au_9__D, _au_9__v, vec![]))?);
    __set(6, p::call1(&rule__f(), p::Func::plain(&_wav_10__D, _wav_10__v, vec![]))?);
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
pub fn g__MIMENonMultipart() -> R {
    __g(1)
}
pub fn g__MIMEAudio() -> R {
    __g(2)
}
pub fn g___rules() -> R {
    __g(3)
}
pub fn g___aiff() -> R {
    __g(4)
}
pub fn g___au() -> R {
    __g(5)
}
pub fn g___wav() -> R {
    __g(6)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "BytesIO" => __k(13),
        "encoders" => crate::email::encoders::module(),
        "_what" => _what__f(),
        "rule" => rule__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(9); static __K: p::Globals = p::Globals::new(14); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("MIMEAudio"),
    || Val::str("Could not find audio MIME subtype"),
    || Val::str("audio"),
    || Val::bytes(b"FORM"),
    || Val::bytes(b"AIFC"),
    || Val::bytes(b"AIFF"),
    || Val::str("x-aiff"),
    || Val::bytes(b".snd"),
    || Val::str("basic"),
    || Val::bytes(b"RIFF"),
    || Val::bytes(b"WAVE"),
    || Val::bytes(b"fmt "),
    || Val::str("x-wav"),
    || p::native_attr(&p::io::module(), S::BytesIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] =
    &["__all__", "MIMENonMultipart", "MIMEAudio", "_rules", "_aiff", "_au", "_wav", "_what", "rule"];
pub fn MIMEAudio___init___1(
    mut self_: Val,
    mut _audiodata: Val,
    mut _subtype: Val,
    mut _encoder: Val,
    mut policy: Val,
    mut _params: Val,
) -> R {
    if _subtype.is_none() {
        _subtype = _what(_audiodata.clone())?;
    }
    if _subtype.is_none() {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(1)]))?);
            return Err(e);
        }
    }
    p::call_method(&crate::email::mime::nonmultipart::g__MIMENonMultipart()?, S::__init__, {
        let mut a2_ = Args::default();
        a2_.push(self_.clone());
        a2_.push(__k(2));
        a2_.push(_subtype.clone());
        a2_ = a2_.with(S::policy, policy.clone());
        a2_.extend_kw(&_params)?;
        a2_
    })?;
    p::call_method(&self_, S::set_payload, Args::from([_audiodata.clone()]))?;
    p::call(&_encoder, Args::from([self_.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEAudio___init___1__v(a: &mut [Val]) -> R {
    MIMEAudio___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static MIMEAudio___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEAudio.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_audiodata, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::_encoder, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
        (S::_params, p::Kind::Keywords),
    ],
};
pub fn _what(mut data: Val) -> R {
    let mut hdr = Val::Unbound;
    let mut fakefile = Val::Unbound;
    let mut testfn = Val::Unbound;
    let mut res = Val::Unbound;
    hdr = p::slice(&data, &Val::None, &Val::Int(512i64), &Val::None)?;
    fakefile = p::io::BytesIO(Args::from([hdr.clone()]))?;
    let mut it3_ = p::iter(&__g(3)?)?;
    'e6_: {
        'l5_: while let Some(t4_) = it3_.next()? {
            testfn = t4_;
            if p::truthy(&{
                let t7_ = p::call(&testfn.clone(), Args::from([hdr.clone(), fakefile.clone()]))?;
                res = t7_.clone();
                t7_
            })? {
                return Ok(res.clone());
            }
        }
        return Ok(Val::None);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _what__v(a: &mut [Val]) -> R {
    _what(std::mem::take(&mut a[0]))
}
static _what__D: p::FnDef =
    p::FnDef { name: "_what", qualname: "_what", module: __NAME, params: &[(S::data, p::Kind::Normal)] };
pub fn _what__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&_what__D, _what__v, vec![]))
}
pub fn rule(mut rulefunc: Val) -> R {
    p::call_method(&__g(3)?, S::append, Args::from([rulefunc.clone()]))?;
    return Ok(rulefunc.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rule__v(a: &mut [Val]) -> R {
    rule(std::mem::take(&mut a[0]))
}
static rule__D: p::FnDef =
    p::FnDef { name: "rule", qualname: "rule", module: __NAME, params: &[(S::rulefunc, p::Kind::Normal)] };
pub fn rule__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&rule__D, rule__v, vec![]))
}
pub fn _aiff_8(mut h: Val, mut f: Val) -> R {
    if !p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(3)]))?)? {
        return Ok(Val::None);
    }
    if p::contains(&p::set_of(vec![__k(4), __k(5)])?, &p::slice(&h, &Val::Int(8i64), &Val::Int(12i64), &Val::None)?)? {
        return Ok(__k(6));
    } else {
        return Ok(Val::None);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _aiff_8__v(a: &mut [Val]) -> R {
    _aiff_8(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _aiff_8__D: p::FnDef = p::FnDef {
    name: "_aiff",
    qualname: "_aiff",
    module: __NAME,
    params: &[(S::h, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn _au_9(mut h: Val, mut f: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(7)]))?)? {
        return Ok(__k(8));
    } else {
        return Ok(Val::None);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _au_9__v(a: &mut [Val]) -> R {
    _au_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _au_9__D: p::FnDef = p::FnDef {
    name: "_au",
    qualname: "_au",
    module: __NAME,
    params: &[(S::h, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn _wav_10(mut h: Val, mut f: Val) -> R {
    if (!p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(9)]))?)?
        || p::ne(&p::slice(&h, &Val::Int(8i64), &Val::Int(12i64), &Val::None)?, &__k(10))?
        || p::ne(&p::slice(&h, &Val::Int(12i64), &Val::Int(16i64), &Val::None)?, &__k(11))?)
    {
        return Ok(Val::None);
    } else {
        return Ok(__k(12));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _wav_10__v(a: &mut [Val]) -> R {
    _wav_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _wav_10__D: p::FnDef = p::FnDef {
    name: "_wav",
    qualname: "_wav",
    module: __NAME,
    params: &[(S::h, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
