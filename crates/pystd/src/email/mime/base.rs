//! `email.mime.base`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.base";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0)]));
    crate::email::__init()?;
    crate::email::policy::__init()?;
    crate::email::__init()?;
    crate::email::message::__init()?;
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &MIMEBase___init___1__D,
                MIMEBase___init___1__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        let made = p::build_class("MIMEBase", "MIMEBase", __NAME, vec![crate::email::message::g__Message()?], ns)?;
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
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "email" => crate::email::module(),
        "message" => crate::email::message::module(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(2); static __K: p::Globals = p::Globals::new(5); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("MIMEBase"),
    || Val::str("%s/%s"),
    || Val::str("Content-Type"),
    || Val::str("1.0"),
    || Val::str("MIME-Version"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "MIMEBase"];
pub fn MIMEBase___init___1(
    mut self_: Val,
    mut _maintype: Val,
    mut _subtype: Val,
    mut policy: Val,
    mut _params: Val,
) -> R {
    let mut ctype = Val::Unbound;
    if policy.is_none() {
        policy = crate::email::_policybase::g__compat32()?;
    }
    p::call_method(
        &crate::email::message::g__Message()?,
        S::__init__,
        Args::from([self_.clone()]).with(S::policy, policy.clone()),
    )?;
    ctype = p::modulo(&__k(1), &Val::tuple([_maintype.clone(), _subtype.clone()]))?;
    p::call_method(&self_, S::add_header, {
        let mut a2_ = Args::default();
        a2_.push(__k(2));
        a2_.push(ctype.clone());
        a2_.extend_kw(&_params)?;
        a2_
    })?;
    let t3_ = __k(3);
    p::setitem(&self_, &__k(4), t3_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEBase___init___1__v(a: &mut [Val]) -> R {
    MIMEBase___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static MIMEBase___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEBase.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_maintype, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
        (S::_params, p::Kind::Keywords),
    ],
};
