//! `email.mime.text`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.mime.text";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0)]));
    crate::email::__init()?;
    crate::email::mime::__init()?;
    crate::email::mime::nonmultipart::__init()?;
    __set(1, crate::email::mime::nonmultipart::g__MIMENonMultipart()?);
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &MIMEText___init___1__D,
                MIMEText___init___1__v,
                vec![Val::Unbound, Val::Unbound, __k(4), Val::None, Val::None],
            ),
        );
        let made = p::build_class(
            "MIMEText",
            "MIMEText",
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
pub fn g__MIMEText() -> R {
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
thread_local! { static __G: p::Globals = p::Globals::new(3); static __K: p::Globals = p::Globals::new(5); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("MIMEText"),
    || Val::str("us-ascii"),
    || Val::str("utf-8"),
    || Val::str("text"),
    || Val::str("plain"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "MIMENonMultipart", "MIMEText"];
pub fn MIMEText___init___1(mut self_: Val, mut _text: Val, mut _subtype: Val, mut _charset: Val, mut policy: Val) -> R {
    if _charset.is_none() {
        let r3_: R<()> = 'try2_: {
            p::t!('try2_, p::call_method(&_text, S::encode, Args::from([__k(1)])));
            _charset = __k(1);
            #[allow(unreachable_code)]
            Ok(())
        };
        match r3_ {
            Ok(()) => {}
            Err(e4_) => {
                if e4_.is(T::UnicodeEncodeError) {
                    _charset = __k(2);
                } else {
                    return Err(e4_);
                }
            }
        }
    }
    p::call_method(
        &crate::email::mime::nonmultipart::g__MIMENonMultipart()?,
        S::__init__,
        Args::from([self_.clone(), __k(3), _subtype.clone()])
            .with(S::policy, policy.clone())
            .with(S::charset, Val::Str(p::str(&_charset)?)),
    )?;
    p::call_method(&self_, S::set_payload, Args::from([_text.clone(), _charset.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEText___init___1__v(a: &mut [Val]) -> R {
    MIMEText___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static MIMEText___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MIMEText.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::_text, p::Kind::Normal),
        (S::_subtype, p::Kind::Normal),
        (S::_charset, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
    ],
};
