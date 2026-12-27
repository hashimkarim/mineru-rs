//! `email.mime.application`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.application";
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
                &MIMEApplication___init___1__D,
                MIMEApplication___init___1__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    __k(3),
                    crate::email::encoders::encode_base64__f(),
                    Val::None,
                    Val::Unbound,
                ],
            ),
        );
        let made = p::build_class(
            "MIMEApplication",
            "MIMEApplication",
            __NAME,
            vec![crate::email::mime::nonmultipart::g__MIMENonMultipart()?],
            ns,
        )?;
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
pub fn g____all__() -> R {
    __g(0)
}
pub fn g__MIMENonMultipart() -> R {
    __g(1)
}
pub fn g__MIMEApplication() -> R {
    __g(2)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "encoders" => crate::email::encoders::module(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(3); static __K: p::Globals = p::Globals::new(4); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("MIMEApplication"),
    || Val::str("Invalid application MIME subtype"),
    || Val::str("application"),
    || Val::str("octet-stream"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "MIMENonMultipart", "MIMEApplication"];
pub fn MIMEApplication___init___1(
    mut self_: Val,
    mut _data: Val,
    mut _subtype: Val,
    mut _encoder: Val,
    mut policy: Val,
    mut _params: Val,
) -> R {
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
    p::call_method(&self_, S::set_payload, Args::from([_data.clone()]))?;
    p::call(&_encoder, Args::from([self_.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEApplication___init___1__v(a: &mut [Val]) -> R {
    MIMEApplication___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static MIMEApplication___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEApplication.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_data, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::_encoder, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
        (S::_params, p::Kind::Keywords),
    ],
};
