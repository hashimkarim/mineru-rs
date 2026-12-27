//! `email.iterators`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.iterators";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2)]));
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
        "sys" => p::os::sys::module(),
        "StringIO" => __k(7),
        "walk" => walk__f(),
        "body_line_iterator" => body_line_iterator__f(),
        "typed_subpart_iterator" => typed_subpart_iterator__f(),
        "_structure" => _structure__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(5); static __K: p::Globals = p::Globals::new(8); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("body_line_iterator"),
    || Val::str("typed_subpart_iterator"),
    || Val::str("walk"),
    || p::native_attr(&p::os::sys::module(), S::stdout),
    || Val::str(" "),
    || Val::str(""),
    || Val::str(" [%s]"),
    || p::native_attr(&p::io::module(), S::StringIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "walk", "body_line_iterator", "typed_subpart_iterator", "_structure"];
pub fn walk(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut subpart = Val::Unbound;
        y__.give(self_.clone()).await?;
        if p::truthy(&p::call_method(&self_, S::is_multipart, Args::default())?)? {
            let mut it1_ = p::iter(&p::call_method(&self_, S::get_payload, Args::default())?)?;
            'l3_: while let Some(t2_) = it1_.next()? {
                subpart = t2_;
                y__.from(&p::call_method(&subpart, S::walk, Args::default())?).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn walk__v(a: &mut [Val]) -> R {
    walk(std::mem::take(&mut a[0]))
}
static walk__D: p::FnDef =
    p::FnDef { name: "walk", qualname: "walk", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn walk__f() -> Val {
    p::cached(&__G, 1, || p::Func::plain(&walk__D, walk__v, vec![]))
}
pub fn body_line_iterator(mut msg: Val, mut decode: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut subpart = Val::Unbound;
        let mut payload = Val::Unbound;
        let mut it4_ = p::iter(&p::call_method(&msg, S::walk, Args::default())?)?;
        'l6_: while let Some(t5_) = it4_.next()? {
            subpart = t5_;
            payload = p::call_method(&subpart, S::get_payload, Args::default().with(S::decode, decode.clone()))?;
            if p::is_a(&payload, T::Str) {
                y__.from(&p::io::StringIO(Args::from([payload.clone()]))?).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn body_line_iterator__v(a: &mut [Val]) -> R {
    body_line_iterator(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static body_line_iterator__D: p::FnDef = p::FnDef {
    name: "body_line_iterator",
    qualname: "body_line_iterator",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal), (S::decode, p::Kind::Normal)],
};
pub fn body_line_iterator__f() -> Val {
    p::cached(&__G, 2, || {
        p::Func::plain(&body_line_iterator__D, body_line_iterator__v, vec![Val::Unbound, Val::Bool(false)])
    })
}
pub fn typed_subpart_iterator(mut msg: Val, mut maintype: Val, mut subtype: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut subpart = Val::Unbound;
        let mut it7_ = p::iter(&p::call_method(&msg, S::walk, Args::default())?)?;
        'l9_: while let Some(t8_) = it7_.next()? {
            subpart = t8_;
            if p::eq(&p::call_method(&subpart, S::get_content_maintype, Args::default())?, &maintype)? {
                if (subtype.is_none()
                    || p::eq(&p::call_method(&subpart, S::get_content_subtype, Args::default())?, &subtype)?)
                {
                    y__.give(subpart.clone()).await?;
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn typed_subpart_iterator__v(a: &mut [Val]) -> R {
    typed_subpart_iterator(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static typed_subpart_iterator__D: p::FnDef = p::FnDef {
    name: "typed_subpart_iterator",
    qualname: "typed_subpart_iterator",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal), (S::maintype, p::Kind::Normal), (S::subtype, p::Kind::Normal)],
};
pub fn typed_subpart_iterator__f() -> Val {
    p::cached(&__G, 3, || {
        p::Func::plain(
            &typed_subpart_iterator__D,
            typed_subpart_iterator__v,
            vec![Val::Unbound, Val::str("text"), Val::None],
        )
    })
}
pub fn _structure(mut msg: Val, mut fp: Val, mut level: Val, mut include_default: Val) -> R {
    let mut tab = Val::Unbound;
    let mut subpart = Val::Unbound;
    if fp.is_none() {
        fp = __k(3);
    }
    tab = p::mul(&__k(4), &p::mul(&level, 4i64)?)?;
    p::builtins::print(
        Args::from([p::add(&tab, &p::call_method(&msg, S::get_content_type, Args::default())?)?])
            .with(S::end, __k(5))
            .with(S::file, fp.clone()),
    )?;
    if p::truthy(&include_default)? {
        p::builtins::print(
            Args::from([p::modulo(&__k(6), &p::call_method(&msg, S::get_default_type, Args::default())?)?])
                .with(S::file, fp.clone()),
        )?;
    } else {
        p::builtins::print(Args::default().with(S::file, fp.clone()))?;
    }
    if p::truthy(&p::call_method(&msg, S::is_multipart, Args::default())?)? {
        let mut it10_ = p::iter(&p::call_method(&msg, S::get_payload, Args::default())?)?;
        'l12_: while let Some(t11_) = it10_.next()? {
            subpart = t11_;
            _structure(subpart.clone(), fp.clone(), p::add(&level, 1i64)?, include_default.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _structure__v(a: &mut [Val]) -> R {
    _structure(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _structure__D: p::FnDef = p::FnDef {
    name: "_structure",
    qualname: "_structure",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::fp, p::Kind::Normal),
        (S::level, p::Kind::Normal),
        (S::include_default, p::Kind::Normal),
    ],
};
pub fn _structure__f() -> Val {
    p::cached(&__G, 4, || {
        p::Func::plain(&_structure__D, _structure__v, vec![Val::Unbound, Val::None, Val::Int(0i64), Val::Bool(false)])
    })
}
