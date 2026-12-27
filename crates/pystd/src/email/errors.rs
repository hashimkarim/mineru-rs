//! `email.errors`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.errors";
fn __part0() -> R<()> {
    __set(0, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("MessageError", "MessageError", __NAME, vec![__k(0)], ns)?;
        made
    });
    __set(1, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("MessageParseError", "MessageParseError", __NAME, vec![__g(0)?], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("HeaderParseError", "HeaderParseError", __NAME, vec![__g(1)?], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("BoundaryError", "BoundaryError", __NAME, vec![__g(1)?], ns)?;
        made
    });
    __set(4, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("MultipartConversionError", "MultipartConversionError", __NAME, vec![__g(0)?, __k(1)], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("CharsetError", "CharsetError", __NAME, vec![__g(0)?], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("HeaderWriteError", "HeaderWriteError", __NAME, vec![__g(0)?], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&MessageDefect___init___1__D, MessageDefect___init___1__v, vec![Val::Unbound, Val::None]),
        );
        let made = p::build_class("MessageDefect", "MessageDefect", __NAME, vec![__k(2)], ns)?;
        made
    });
    __set(8, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("NoBoundaryInMultipartDefect", "NoBoundaryInMultipartDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(9, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("StartBoundaryNotFoundDefect", "StartBoundaryNotFoundDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(10, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("CloseBoundaryNotFoundDefect", "CloseBoundaryNotFoundDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(11, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "FirstHeaderLineIsContinuationDefect",
            "FirstHeaderLineIsContinuationDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "MisplacedEnvelopeHeaderDefect",
            "MisplacedEnvelopeHeaderDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "MissingHeaderBodySeparatorDefect",
            "MissingHeaderBodySeparatorDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(14, __g(13)?);
    __set(15, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "MultipartInvariantViolationDefect",
            "MultipartInvariantViolationDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "InvalidMultipartContentTransferEncodingDefect",
            "InvalidMultipartContentTransferEncodingDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("UndecodableBytesDefect", "UndecodableBytesDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("InvalidBase64PaddingDefect", "InvalidBase64PaddingDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        let made = p::build_class(
            "InvalidBase64CharactersDefect",
            "InvalidBase64CharactersDefect",
            __NAME,
            vec![__g(7)?],
            ns,
        )?;
        made
    });
    __set(20, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("InvalidBase64LengthDefect", "InvalidBase64LengthDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&HeaderDefect___init___3__D, HeaderDefect___init___3__v, vec![]));
        let made = p::build_class("HeaderDefect", "HeaderDefect", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(22, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("InvalidHeaderDefect", "InvalidHeaderDefect", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(23, {
        let mut ns = p::Namespace::default();
        let made =
            p::build_class("HeaderMissingRequiredValue", "HeaderMissingRequiredValue", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&NonPrintableDefect___init___5__D, NonPrintableDefect___init___5__v, vec![]),
        );
        ns.set(S::__str__, p::Func::plain(&NonPrintableDefect___str___7__D, NonPrintableDefect___str___7__v, vec![]));
        let made = p::build_class("NonPrintableDefect", "NonPrintableDefect", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(25, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("ObsoleteHeaderDefect", "ObsoleteHeaderDefect", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(26, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("NonASCIILocalPartDefect", "NonASCIILocalPartDefect", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(27, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("InvalidDateDefect", "InvalidDateDefect", __NAME, vec![__g(21)?], ns)?;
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
pub fn g__MessageError() -> R {
    __g(0)
}
pub fn g__MessageParseError() -> R {
    __g(1)
}
pub fn g__HeaderParseError() -> R {
    __g(2)
}
pub fn g__BoundaryError() -> R {
    __g(3)
}
pub fn g__MultipartConversionError() -> R {
    __g(4)
}
pub fn g__CharsetError() -> R {
    __g(5)
}
pub fn g__HeaderWriteError() -> R {
    __g(6)
}
pub fn g__MessageDefect() -> R {
    __g(7)
}
pub fn g__NoBoundaryInMultipartDefect() -> R {
    __g(8)
}
pub fn g__StartBoundaryNotFoundDefect() -> R {
    __g(9)
}
pub fn g__CloseBoundaryNotFoundDefect() -> R {
    __g(10)
}
pub fn g__FirstHeaderLineIsContinuationDefect() -> R {
    __g(11)
}
pub fn g__MisplacedEnvelopeHeaderDefect() -> R {
    __g(12)
}
pub fn g__MissingHeaderBodySeparatorDefect() -> R {
    __g(13)
}
pub fn g__MalformedHeaderDefect() -> R {
    __g(14)
}
pub fn g__MultipartInvariantViolationDefect() -> R {
    __g(15)
}
pub fn g__InvalidMultipartContentTransferEncodingDefect() -> R {
    __g(16)
}
pub fn g__UndecodableBytesDefect() -> R {
    __g(17)
}
pub fn g__InvalidBase64PaddingDefect() -> R {
    __g(18)
}
pub fn g__InvalidBase64CharactersDefect() -> R {
    __g(19)
}
pub fn g__InvalidBase64LengthDefect() -> R {
    __g(20)
}
pub fn g__HeaderDefect() -> R {
    __g(21)
}
pub fn g__InvalidHeaderDefect() -> R {
    __g(22)
}
pub fn g__HeaderMissingRequiredValue() -> R {
    __g(23)
}
pub fn g__NonPrintableDefect() -> R {
    __g(24)
}
pub fn g__ObsoleteHeaderDefect() -> R {
    __g(25)
}
pub fn g__NonASCIILocalPartDefect() -> R {
    __g(26)
}
pub fn g__InvalidDateDefect() -> R {
    __g(27)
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
thread_local! { static __G: p::Globals = p::Globals::new(28); static __K: p::Globals = p::Globals::new(4); }
static __CONSTS: &[fn() -> Val] = &[
    || p::tval(T::Exception),
    || p::tval(T::TypeError),
    || p::tval(T::ValueError),
    || Val::str("the following ASCII non-printables found in header: {}"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "MessageError",
    "MessageParseError",
    "HeaderParseError",
    "BoundaryError",
    "MultipartConversionError",
    "CharsetError",
    "HeaderWriteError",
    "MessageDefect",
    "NoBoundaryInMultipartDefect",
    "StartBoundaryNotFoundDefect",
    "CloseBoundaryNotFoundDefect",
    "FirstHeaderLineIsContinuationDefect",
    "MisplacedEnvelopeHeaderDefect",
    "MissingHeaderBodySeparatorDefect",
    "MalformedHeaderDefect",
    "MultipartInvariantViolationDefect",
    "InvalidMultipartContentTransferEncodingDefect",
    "UndecodableBytesDefect",
    "InvalidBase64PaddingDefect",
    "InvalidBase64CharactersDefect",
    "InvalidBase64LengthDefect",
    "HeaderDefect",
    "InvalidHeaderDefect",
    "HeaderMissingRequiredValue",
    "NonPrintableDefect",
    "ObsoleteHeaderDefect",
    "NonASCIILocalPartDefect",
    "InvalidDateDefect",
];
pub fn MessageDefect___init___1(mut self_: Val, mut line: Val) -> R {
    if !line.is_none() {
        p::super_call(&__g(7)?, &self_, S::__init__, Args::from([line.clone()]))?;
    }
    let t2_ = line.clone();
    p::set_attr(&self_, S::line, t2_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MessageDefect___init___1__v(a: &mut [Val]) -> R {
    MessageDefect___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static MessageDefect___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "MessageDefect.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::line, p::Kind::Normal)],
};
pub fn HeaderDefect___init___3(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::super_call(&__g(21)?, &self_, S::__init__, {
        let mut a4_ = Args::default();
        a4_.extend(&args)?;
        a4_.extend_kw(&kw)?;
        a4_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderDefect___init___3__v(a: &mut [Val]) -> R {
    HeaderDefect___init___3(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HeaderDefect___init___3__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "HeaderDefect.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn NonPrintableDefect___init___5(mut self_: Val, mut non_printables: Val) -> R {
    p::super_call(&__g(24)?, &self_, S::__init__, Args::from([non_printables.clone()]))?;
    let t6_ = non_printables.clone();
    p::set_attr(&self_, S::non_printables, t6_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NonPrintableDefect___init___5__v(a: &mut [Val]) -> R {
    NonPrintableDefect___init___5(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static NonPrintableDefect___init___5__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "NonPrintableDefect.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::non_printables, p::Kind::Normal)],
};
pub fn NonPrintableDefect___str___7(mut self_: Val) -> R {
    return Ok(p::call_method(&__k(3), S::format, Args::from([p::attr(&self_, S::non_printables)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NonPrintableDefect___str___7__v(a: &mut [Val]) -> R {
    NonPrintableDefect___str___7(std::mem::take(&mut a[0]))
}
static NonPrintableDefect___str___7__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "NonPrintableDefect.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
