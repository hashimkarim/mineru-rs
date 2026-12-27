//! `email.mime.multipart`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.multipart";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0)]));
    crate::email::__init()?;
    crate::email::mime::__init()?;
    crate::email::mime::base::__init()?;
    __set(1, crate::email::mime::base::g__MIMEBase()?);
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &MIMEMultipart___init___1__D,
                MIMEMultipart___init___1__v,
                vec![Val::Unbound, __k(2), Val::None, Val::None, Val::None, Val::Unbound],
            ),
        );
        let made = p::build_class(
            "MIMEMultipart",
            "MIMEMultipart",
            __NAME,
            vec![crate::email::mime::base::g__MIMEBase()?],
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
pub fn g__MIMEBase() -> R {
    __g(1)
}
pub fn g__MIMEMultipart() -> R {
    __g(2)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(3); static __K: p::Globals = p::Globals::new(3); }
static __CONSTS: &[fn() -> Val] = &[|| Val::str("MIMEMultipart"), || Val::str("multipart"), || Val::str("mixed")];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "MIMEBase", "MIMEMultipart"];
pub fn MIMEMultipart___init___1(
    mut self_: Val,
    mut _subtype: Val,
    mut boundary: Val,
    mut _subparts: Val,
    mut policy: Val,
    mut _params: Val,
) -> R {
    let mut p_ = Val::Unbound;
    p::call_method(&crate::email::mime::base::g__MIMEBase()?, S::__init__, {
        let mut a2_ = Args::default();
        a2_.push(self_.clone());
        a2_.push(__k(1));
        a2_.push(_subtype.clone());
        a2_ = a2_.with(S::policy, policy.clone());
        a2_.extend_kw(&_params)?;
        a2_
    })?;
    let t3_ = Val::list(vec![]);
    p::set_attr(&self_, S::_payload, t3_)?;
    if p::truthy(&_subparts)? {
        let mut it4_ = p::iter(&_subparts)?;
        'l6_: while let Some(t5_) = it4_.next()? {
            p_ = t5_;
            p::call_method(&self_, S::attach, Args::from([p_.clone()]))?;
        }
    }
    if p::truthy(&boundary)? {
        p::call_method(&self_, S::set_boundary, Args::from([boundary.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEMultipart___init___1__v(a: &mut [Val]) -> R {
    MIMEMultipart___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static MIMEMultipart___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEMultipart.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::boundary, p::Kind::Normal),
        (S::_subparts, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
        (S::_params, p::Kind::Keywords),
    ],
};
