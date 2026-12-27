//! `email.mime.image`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.image";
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
                &MIMEImage___init___1__D,
                MIMEImage___init___1__v,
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
            "MIMEImage",
            "MIMEImage",
            __NAME,
            vec![crate::email::mime::nonmultipart::g__MIMENonMultipart()?],
            ns,
        )?;
        made
    });
    __set(3, Val::list(vec![]));
    __set(4, p::call1(&rule__f(), p::Func::plain(&_jpeg_8__D, _jpeg_8__v, vec![]))?);
    __set(5, p::call1(&rule__f(), p::Func::plain(&_png_9__D, _png_9__v, vec![]))?);
    __set(6, p::call1(&rule__f(), p::Func::plain(&_gif_10__D, _gif_10__v, vec![]))?);
    __set(7, p::call1(&rule__f(), p::Func::plain(&_tiff_11__D, _tiff_11__v, vec![]))?);
    __set(8, p::call1(&rule__f(), p::Func::plain(&_rgb_12__D, _rgb_12__v, vec![]))?);
    __set(9, p::call1(&rule__f(), p::Func::plain(&_pbm_13__D, _pbm_13__v, vec![]))?);
    __set(10, p::call1(&rule__f(), p::Func::plain(&_pgm_14__D, _pgm_14__v, vec![]))?);
    __set(11, p::call1(&rule__f(), p::Func::plain(&_ppm_15__D, _ppm_15__v, vec![]))?);
    __set(12, p::call1(&rule__f(), p::Func::plain(&_rast_16__D, _rast_16__v, vec![]))?);
    __set(13, p::call1(&rule__f(), p::Func::plain(&_xbm_17__D, _xbm_17__v, vec![]))?);
    __set(14, p::call1(&rule__f(), p::Func::plain(&_bmp_18__D, _bmp_18__v, vec![]))?);
    __set(15, p::call1(&rule__f(), p::Func::plain(&_webp_19__D, _webp_19__v, vec![]))?);
    __set(16, p::call1(&rule__f(), p::Func::plain(&_exr_20__D, _exr_20__v, vec![]))?);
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
pub fn g__MIMEImage() -> R {
    __g(2)
}
pub fn g___rules() -> R {
    __g(3)
}
pub fn g___jpeg() -> R {
    __g(4)
}
pub fn g___png() -> R {
    __g(5)
}
pub fn g___gif() -> R {
    __g(6)
}
pub fn g___tiff() -> R {
    __g(7)
}
pub fn g___rgb() -> R {
    __g(8)
}
pub fn g___pbm() -> R {
    __g(9)
}
pub fn g___pgm() -> R {
    __g(10)
}
pub fn g___ppm() -> R {
    __g(11)
}
pub fn g___rast() -> R {
    __g(12)
}
pub fn g___xbm() -> R {
    __g(13)
}
pub fn g___bmp() -> R {
    __g(14)
}
pub fn g___webp() -> R {
    __g(15)
}
pub fn g___exr() -> R {
    __g(16)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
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
thread_local! { static __G: p::Globals = p::Globals::new(19); static __K: p::Globals = p::Globals::new(36); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("MIMEImage"),
    || Val::str("Could not guess image MIME subtype"),
    || Val::str("image"),
    || Val::bytes(b"JFIF"),
    || Val::bytes(b"Exif"),
    || Val::str("jpeg"),
    || Val::bytes(b"\xff\xd8\xff\xdb"),
    || Val::bytes(b"\x89PNG\x0d\x0a\x1a\x0a"),
    || Val::str("png"),
    || Val::bytes(b"GIF87a"),
    || Val::bytes(b"GIF89a"),
    || Val::str("gif"),
    || Val::bytes(b"MM"),
    || Val::bytes(b"II"),
    || Val::str("tiff"),
    || Val::bytes(b"\x01\xda"),
    || Val::str("rgb"),
    || Val::bytes(b"P"),
    || Val::bytes(b"14"),
    || Val::bytes(b" \x09\x0a\x0d"),
    || Val::str("pbm"),
    || Val::bytes(b"25"),
    || Val::str("pgm"),
    || Val::bytes(b"36"),
    || Val::str("ppm"),
    || Val::bytes(b"Y\xa6j\x95"),
    || Val::str("rast"),
    || Val::bytes(b"#define "),
    || Val::str("xbm"),
    || Val::bytes(b"BM"),
    || Val::str("bmp"),
    || Val::bytes(b"RIFF"),
    || Val::bytes(b"WEBP"),
    || Val::str("webp"),
    || Val::bytes(b"v/1\x01"),
    || Val::str("exr"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "MIMENonMultipart",
    "MIMEImage",
    "_rules",
    "_jpeg",
    "_png",
    "_gif",
    "_tiff",
    "_rgb",
    "_pbm",
    "_pgm",
    "_ppm",
    "_rast",
    "_xbm",
    "_bmp",
    "_webp",
    "_exr",
    "_what",
    "rule",
];
pub fn MIMEImage___init___1(
    mut self_: Val,
    mut _imagedata: Val,
    mut _subtype: Val,
    mut _encoder: Val,
    mut policy: Val,
    mut _params: Val,
) -> R {
    _subtype = (if _subtype.is_none() { _what(_imagedata.clone())? } else { _subtype.clone() });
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
    p::call_method(&self_, S::set_payload, Args::from([_imagedata.clone()]))?;
    p::call(&_encoder, Args::from([self_.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEImage___init___1__v(a: &mut [Val]) -> R {
    MIMEImage___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static MIMEImage___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEImage.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_imagedata, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::_encoder, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
        (S::_params, p::Kind::Keywords),
    ],
};
pub fn _what(mut data: Val) -> R {
    let mut rule = Val::Unbound;
    let mut res = Val::Unbound;
    let mut it3_ = p::iter(&__g(3)?)?;
    'e6_: {
        'l5_: while let Some(t4_) = it3_.next()? {
            rule = t4_;
            if p::truthy(&{
                let t7_ = p::call(&rule.clone(), Args::from([data.clone()]))?;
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
    p::cached(&__G, 17, || p::Func::plain(&_what__D, _what__v, vec![]))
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
    p::cached(&__G, 18, || p::Func::plain(&rule__D, rule__v, vec![]))
}
pub fn _jpeg_8(mut h: Val) -> R {
    if p::contains(&Val::tuple([__k(3), __k(4)]), &p::slice(&h, &Val::Int(6i64), &Val::Int(10i64), &Val::None)?)? {
        return Ok(__k(5));
    } else {
        if p::eq(&p::slice(&h, &Val::None, &Val::Int(4i64), &Val::None)?, &__k(6))? {
            return Ok(__k(5));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _jpeg_8__v(a: &mut [Val]) -> R {
    _jpeg_8(std::mem::take(&mut a[0]))
}
static _jpeg_8__D: p::FnDef =
    p::FnDef { name: "_jpeg", qualname: "_jpeg", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _png_9(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(7)]))?)? {
        return Ok(__k(8));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _png_9__v(a: &mut [Val]) -> R {
    _png_9(std::mem::take(&mut a[0]))
}
static _png_9__D: p::FnDef =
    p::FnDef { name: "_png", qualname: "_png", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _gif_10(mut h: Val) -> R {
    if p::contains(&Val::tuple([__k(9), __k(10)]), &p::slice(&h, &Val::None, &Val::Int(6i64), &Val::None)?)? {
        return Ok(__k(11));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _gif_10__v(a: &mut [Val]) -> R {
    _gif_10(std::mem::take(&mut a[0]))
}
static _gif_10__D: p::FnDef =
    p::FnDef { name: "_gif", qualname: "_gif", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _tiff_11(mut h: Val) -> R {
    if p::contains(&Val::tuple([__k(12), __k(13)]), &p::slice(&h, &Val::None, &Val::Int(2i64), &Val::None)?)? {
        return Ok(__k(14));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _tiff_11__v(a: &mut [Val]) -> R {
    _tiff_11(std::mem::take(&mut a[0]))
}
static _tiff_11__D: p::FnDef =
    p::FnDef { name: "_tiff", qualname: "_tiff", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _rgb_12(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(15)]))?)? {
        return Ok(__k(16));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rgb_12__v(a: &mut [Val]) -> R {
    _rgb_12(std::mem::take(&mut a[0]))
}
static _rgb_12__D: p::FnDef =
    p::FnDef { name: "_rgb", qualname: "_rgb", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _pbm_13(mut h: Val) -> R {
    if (p::ge(p::len(&h)?, 3i64)?
        && p::eq(&p::at(&h, 0i64)?, &p::builtins::ord(&__k(17))?)?
        && p::contains(&__k(18), &p::at(&h, 1i64)?)?
        && p::contains(&__k(19), &p::at(&h, 2i64)?)?)
    {
        return Ok(__k(20));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _pbm_13__v(a: &mut [Val]) -> R {
    _pbm_13(std::mem::take(&mut a[0]))
}
static _pbm_13__D: p::FnDef =
    p::FnDef { name: "_pbm", qualname: "_pbm", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _pgm_14(mut h: Val) -> R {
    if (p::ge(p::len(&h)?, 3i64)?
        && p::eq(&p::at(&h, 0i64)?, &p::builtins::ord(&__k(17))?)?
        && p::contains(&__k(21), &p::at(&h, 1i64)?)?
        && p::contains(&__k(19), &p::at(&h, 2i64)?)?)
    {
        return Ok(__k(22));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _pgm_14__v(a: &mut [Val]) -> R {
    _pgm_14(std::mem::take(&mut a[0]))
}
static _pgm_14__D: p::FnDef =
    p::FnDef { name: "_pgm", qualname: "_pgm", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _ppm_15(mut h: Val) -> R {
    if (p::ge(p::len(&h)?, 3i64)?
        && p::eq(&p::at(&h, 0i64)?, &p::builtins::ord(&__k(17))?)?
        && p::contains(&__k(23), &p::at(&h, 1i64)?)?
        && p::contains(&__k(19), &p::at(&h, 2i64)?)?)
    {
        return Ok(__k(24));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ppm_15__v(a: &mut [Val]) -> R {
    _ppm_15(std::mem::take(&mut a[0]))
}
static _ppm_15__D: p::FnDef =
    p::FnDef { name: "_ppm", qualname: "_ppm", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _rast_16(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(25)]))?)? {
        return Ok(__k(26));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rast_16__v(a: &mut [Val]) -> R {
    _rast_16(std::mem::take(&mut a[0]))
}
static _rast_16__D: p::FnDef =
    p::FnDef { name: "_rast", qualname: "_rast", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _xbm_17(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(27)]))?)? {
        return Ok(__k(28));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _xbm_17__v(a: &mut [Val]) -> R {
    _xbm_17(std::mem::take(&mut a[0]))
}
static _xbm_17__D: p::FnDef =
    p::FnDef { name: "_xbm", qualname: "_xbm", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _bmp_18(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(29)]))?)? {
        return Ok(__k(30));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _bmp_18__v(a: &mut [Val]) -> R {
    _bmp_18(std::mem::take(&mut a[0]))
}
static _bmp_18__D: p::FnDef =
    p::FnDef { name: "_bmp", qualname: "_bmp", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _webp_19(mut h: Val) -> R {
    if (p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(31)]))?)?
        && p::eq(&p::slice(&h, &Val::Int(8i64), &Val::Int(12i64), &Val::None)?, &__k(32))?)
    {
        return Ok(__k(33));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _webp_19__v(a: &mut [Val]) -> R {
    _webp_19(std::mem::take(&mut a[0]))
}
static _webp_19__D: p::FnDef =
    p::FnDef { name: "_webp", qualname: "_webp", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
pub fn _exr_20(mut h: Val) -> R {
    if p::truthy(&p::call_method(&h, S::startswith, Args::from([__k(34)]))?)? {
        return Ok(__k(35));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _exr_20__v(a: &mut [Val]) -> R {
    _exr_20(std::mem::take(&mut a[0]))
}
static _exr_20__D: p::FnDef =
    p::FnDef { name: "_exr", qualname: "_exr", module: __NAME, params: &[(S::h, p::Kind::Normal)] };
