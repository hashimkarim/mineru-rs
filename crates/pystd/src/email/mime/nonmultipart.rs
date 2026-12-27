//! `email.mime.nonmultipart`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.nonmultipart";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0)]));
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::mime::__init()?;
    crate::email::mime::base::__init()?;
    __set(1, crate::email::mime::base::g__MIMEBase()?);
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::attach, p::Func::plain(&MIMENonMultipart_attach_1__D, MIMENonMultipart_attach_1__v, vec![]));
        let made = p::build_class(
            "MIMENonMultipart",
            "MIMENonMultipart",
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
pub fn g__MIMENonMultipart() -> R {
    __g(2)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "errors" => crate::email::errors::module(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(3); static __K: p::Globals = p::Globals::new(2); }
static __CONSTS: &[fn() -> Val] =
    &[|| Val::str("MIMENonMultipart"), || Val::str("Cannot attach additional subparts to non-multipart/*")];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "MIMEBase", "MIMENonMultipart"];
pub fn MIMENonMultipart_attach_1(mut self_: Val, mut payload: Val) -> R {
    {
        let e = p::raised(p::call(&crate::email::errors::g__MultipartConversionError()?, Args::from([__k(1)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMENonMultipart_attach_1__v(a: &mut [Val]) -> R {
    MIMENonMultipart_attach_1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MIMENonMultipart_attach_1__D: p::FnDef = p::FnDef {
    name: "attach",
    qualname: "MIMENonMultipart.attach",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::payload, p::Kind::Normal)],
};
