//! `string`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "string";
fn __part0() -> R<()> {
    __set(
        0,
        Val::list(vec![
            __k(0),
            __k(1),
            __k(2),
            __k(3),
            __k(4),
            __k(5),
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
        ]),
    );
    __set(1, __k(12));
    __set(2, __k(13));
    __set(3, __k(14));
    __set(4, p::add(&__g(2)?, &__g(3)?)?);
    __set(5, __k(15));
    __set(6, p::add(&p::add(&__g(5)?, &__k(16))?, &__k(17))?);
    __set(7, __k(18));
    __set(8, __k(19));
    __set(9, p::add(&p::add(&p::add(&__g(5)?, &__g(4)?)?, &__g(8)?)?, &__g(1)?)?);
    __set(10, Val::dict(Default::default()));
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::delimiter, __k(23));
        ns.set(S::idpattern, __k(24));
        ns.set(S::braceidpattern, Val::None);
        ns.set(S::flags, __k(25));
        ns.set(
            S::__init_subclass__,
            p::Func::plain(&Template___init_subclass___2__D, Template___init_subclass___2__v, vec![]),
        );
        ns.set(S::__init__, p::Func::plain(&Template___init___6__D, Template___init___6__v, vec![]));
        ns.set(S::_invalid, p::Func::plain(&Template__invalid_8__D, Template__invalid_8__v, vec![]));
        ns.set(
            S::substitute,
            p::Func::plain(
                &Template_substitute_9__D,
                Template_substitute_9__v,
                vec![Val::Unbound, __g(10)?, Val::Unbound],
            ),
        );
        ns.set(
            S::safe_substitute,
            p::Func::plain(
                &Template_safe_substitute_12__D,
                Template_safe_substitute_12__v,
                vec![Val::Unbound, __g(10)?, Val::Unbound],
            ),
        );
        ns.set(S::is_valid, p::Func::plain(&Template_is_valid_18__D, Template_is_valid_18__v, vec![]));
        ns.set(
            S::get_identifiers,
            p::Func::plain(&Template_get_identifiers_22__D, Template_get_identifiers_22__v, vec![]),
        );
        let made = p::build_class("Template", "Template", __NAME, vec![], ns)?;
        made
    });
    p::call_method(&__g(11)?, S::__init_subclass__, Args::default())?;
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::format, p::Func::plain(&Formatter_format_27__D, Formatter_format_27__v, vec![]));
        ns.set(S::vformat, p::Func::plain(&Formatter_vformat_28__D, Formatter_vformat_28__v, vec![]));
        ns.set(
            S::_vformat,
            p::Func::plain(
                &Formatter__vformat_32__D,
                Formatter__vformat_32__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    Val::Int(0i64),
                ],
            ),
        );
        ns.set(S::get_value, p::Func::plain(&Formatter_get_value_46__D, Formatter_get_value_46__v, vec![]));
        ns.set(
            S::check_unused_args,
            p::Func::plain(&Formatter_check_unused_args_47__D, Formatter_check_unused_args_47__v, vec![]),
        );
        ns.set(S::format_field, p::Func::plain(&Formatter_format_field_48__D, Formatter_format_field_48__v, vec![]));
        ns.set(S::convert_field, p::Func::plain(&Formatter_convert_field_49__D, Formatter_convert_field_49__v, vec![]));
        ns.set(S::parse, p::Func::plain(&Formatter_parse_50__D, Formatter_parse_50__v, vec![]));
        ns.set(S::get_field, p::Func::plain(&Formatter_get_field_51__D, Formatter_get_field_51__v, vec![]));
        let made = p::build_class("Formatter", "Formatter", __NAME, vec![], ns)?;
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
pub fn g__whitespace() -> R {
    __g(1)
}
pub fn g__ascii_lowercase() -> R {
    __g(2)
}
pub fn g__ascii_uppercase() -> R {
    __g(3)
}
pub fn g__ascii_letters() -> R {
    __g(4)
}
pub fn g__digits() -> R {
    __g(5)
}
pub fn g__hexdigits() -> R {
    __g(6)
}
pub fn g__octdigits() -> R {
    __g(7)
}
pub fn g__punctuation() -> R {
    __g(8)
}
pub fn g__printable() -> R {
    __g(9)
}
pub fn g___sentinel_dict() -> R {
    __g(10)
}
pub fn g__Template() -> R {
    __g(11)
}
pub fn g__Formatter() -> R {
    __g(12)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_string" => __k(42),
        "capwords" => capwords__f(),
        "_re" => p::re::module(),
        "_ChainMap" => __k(30),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(14); static __K: p::Globals = p::Globals::new(43); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("ascii_letters"),
    || Val::str("ascii_lowercase"),
    || Val::str("ascii_uppercase"),
    || Val::str("capwords"),
    || Val::str("digits"),
    || Val::str("hexdigits"),
    || Val::str("octdigits"),
    || Val::str("printable"),
    || Val::str("punctuation"),
    || Val::str("whitespace"),
    || Val::str("Formatter"),
    || Val::str("Template"),
    || Val::str(" \t\n\r\u{b}\u{c}"),
    || Val::str("abcdefghijklmnopqrstuvwxyz"),
    || Val::str("ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    || Val::str("0123456789"),
    || Val::str("abcdef"),
    || Val::str("ABCDEF"),
    || Val::str("01234567"),
    || Val::str("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~"),
    || Val::str(" "),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::tval(T::Str),
    || Val::str("$"),
    || Val::str("(?a:[_a-z][_a-z0-9]*)"),
    || p::native_attr(&p::re::module(), S::IGNORECASE),
    || Val::str("pattern"),
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || Val::str("invalid"),
    || Val::str("Invalid placeholder in string: line %d, col %d"),
    || p::native_attr(&p::collections::module(), S::ChainMap),
    || Val::str("named"),
    || Val::str("braced"),
    || Val::str("escaped"),
    || Val::str("Unrecognized named group in pattern"),
    || Val::str("Max string recursion exceeded"),
    || Val::str("cannot switch from manual field specification to automatic field numbering"),
    || p::builtins::function(S::format).unwrap_or_default(),
    || p::builtins::function(S::ascii).unwrap_or_default(),
    || Val::str("Unknown conversion specifier {0!s}"),
    || p::stub("_string.formatter_parser"),
    || p::stub("_string.formatter_field_name_split"),
    || p::stub("_string"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "whitespace",
    "ascii_lowercase",
    "ascii_uppercase",
    "ascii_letters",
    "digits",
    "hexdigits",
    "octdigits",
    "punctuation",
    "printable",
    "_sentinel_dict",
    "Template",
    "Formatter",
    "capwords",
];
pub fn capwords(mut s: Val, mut sep: Val) -> R {
    return Ok(p::call_method(
        &{
            let t1_ = sep.clone();
            if !p::truthy(&t1_)? { __k(20) } else { t1_ }
        },
        S::join,
        Args::from([p::call(
            &__k(21),
            Args::from([p::attr(&__k(22), S::capitalize)?, p::call_method(&s, S::split, Args::from([sep.clone()]))?]),
        )?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn capwords__v(a: &mut [Val]) -> R {
    capwords(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static capwords__D: p::FnDef = p::FnDef {
    name: "capwords",
    qualname: "capwords",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::sep, p::Kind::Normal)],
};
pub fn capwords__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&capwords__D, capwords__v, vec![Val::Unbound, Val::None]))
}
pub fn Template___init_subclass___2(mut cls: Val) -> R {
    let mut pattern = Val::Unbound;
    let mut delim = Val::Unbound;
    let mut id = Val::Unbound;
    let mut bid = Val::Unbound;
    p::super_call(&__g(11)?, &cls, S::__init_subclass__, Args::default())?;
    if p::contains(&p::attr(&cls, S::__dict__)?, &__k(26))? {
        pattern = p::attr(&cls, S::pattern)?;
    } else {
        delim = p::re::escape(Args::from([p::attr(&cls, S::delimiter)?]))?;
        id = p::attr(&cls, S::idpattern)?;
        bid = {
            let t3_ = p::attr(&cls, S::braceidpattern)?;
            if !p::truthy(&t3_)? { p::attr(&cls, S::idpattern)? } else { t3_ }
        };
        pattern = {
            let mut s4_ = String::new();
            s4_.push_str("\n            ");
            p::piece(&mut s4_, &delim, ' ', "")?;
            s4_.push_str("(?:\n              (?P<escaped>");
            p::piece(&mut s4_, &delim, ' ', "")?;
            s4_.push_str(")  |   # Escape sequence of two delimiters\n              (?P<named>");
            p::piece(&mut s4_, &id, ' ', "")?;
            s4_.push_str(")       |   # delimiter and a Python identifier\n              {(?P<braced>");
            p::piece(&mut s4_, &bid, ' ', "")?;
            s4_.push_str(")} |   # delimiter and a braced identifier\n              (?P<invalid>)             # Other ill-formed delimiter exprs\n            )\n            ");
            Val::str(s4_)
        };
    }
    let t5_ = p::re::compile(Args::from([pattern.clone(), p::bitor(&p::attr(&cls, S::flags)?, &__k(27))?]))?;
    p::set_attr(&cls, S::pattern, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template___init_subclass___2__v(a: &mut [Val]) -> R {
    Template___init_subclass___2(std::mem::take(&mut a[0]))
}
static Template___init_subclass___2__D: p::FnDef = p::FnDef {
    name: "__init_subclass__",
    qualname: "Template.__init_subclass__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal)],
};
pub fn Template___init___6(mut self_: Val, mut template: Val) -> R {
    let t7_ = template.clone();
    p::set_attr(&self_, S::template, t7_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template___init___6__v(a: &mut [Val]) -> R {
    Template___init___6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Template___init___6__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Template.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::template, p::Kind::Normal)],
};
pub fn Template__invalid_8(mut self_: Val, mut mo: Val) -> R {
    let mut i = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut colno = Val::Unbound;
    let mut lineno = Val::Unbound;
    i = p::call_method(&mo, S::start, Args::from([__k(28)]))?;
    lines = p::call_method(
        &p::slice(&p::attr(&self_, S::template)?, &Val::None, &i, &Val::None)?,
        S::splitlines,
        Args::default().with(S::keepends, Val::Bool(true)),
    )?;
    if !p::truthy(&lines)? {
        colno = Val::Int(1i64);
        lineno = Val::Int(1i64);
    } else {
        colno =
            p::sub(&i, p::len(&p::strs::join("", &p::slice(&lines, &Val::None, &Val::Int((-1i64)), &Val::None)?)?)?)?;
        lineno = Val::Int(p::len(&lines)?);
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([p::modulo(&__k(29), &Val::tuple([lineno.clone(), colno.clone()]))?]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template__invalid_8__v(a: &mut [Val]) -> R {
    Template__invalid_8(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Template__invalid_8__D: p::FnDef = p::FnDef {
    name: "_invalid",
    qualname: "Template._invalid",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::mo, p::Kind::Normal)],
};
static Template_substitute_convert_10__D: p::FnDef = p::FnDef {
    name: "convert",
    qualname: "Template.substitute.<locals>.convert",
    module: __NAME,
    params: &[(S::mo, p::Kind::Normal)],
};
pub fn Template_substitute_9(mut self_: Val, mut mapping: Val, mut kws: Val) -> R {
    let mapping = p::Cell::new(mapping);
    let mut convert = Val::Unbound;
    if p::same(&mapping.get("mapping")?, &__g(10)?) {
        mapping.set(kws.clone());
    } else {
        if p::truthy(&kws)? {
            mapping.set(p::call(&__k(30), Args::from([kws.clone(), mapping.get("mapping")?]))?);
        }
    }
    convert = {
        let mapping = mapping.clone();
        let self_ = self_.clone();
        p::Func::closure(
            &Template_substitute_convert_10__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut mapping = mapping.clone();
                let mut self_ = self_.clone();
                let mut mo = std::mem::take(&mut a__[0]);
                let mut named = Val::Unbound;
                named = {
                    let t11_ = p::call_method(&mo, S::group, Args::from([__k(31)]))?;
                    if !p::truthy(&t11_)? { p::call_method(&mo, S::group, Args::from([__k(32)]))? } else { t11_ }
                };
                if !named.is_none() {
                    return Ok(Val::Str(p::str(&p::getitem(&mapping.get("mapping")?, &named)?)?));
                }
                if !p::call_method(&mo, S::group, Args::from([__k(33)]))?.is_none() {
                    return Ok(p::attr(&self_, S::delimiter)?);
                }
                if !p::call_method(&mo, S::group, Args::from([__k(28)]))?.is_none() {
                    p::call_method(&self_, S::_invalid, Args::from([mo.clone()]))?;
                }
                {
                    let e =
                        p::raised(p::construct(T::ValueError, Args::from([__k(34), p::attr(&self_, S::pattern)?]))?);
                    return Err(e);
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(p::call_method(
        &p::attr(&self_, S::pattern)?,
        S::sub,
        Args::from([convert.clone(), p::attr(&self_, S::template)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template_substitute_9__v(a: &mut [Val]) -> R {
    Template_substitute_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Template_substitute_9__D: p::FnDef = p::FnDef {
    name: "substitute",
    qualname: "Template.substitute",
    module: __NAME,
    params: &[(S::self_, p::Kind::PositionalOnly), (S::mapping, p::Kind::PositionalOnly), (S::kws, p::Kind::Keywords)],
};
static Template_safe_substitute_convert_13__D: p::FnDef = p::FnDef {
    name: "convert",
    qualname: "Template.safe_substitute.<locals>.convert",
    module: __NAME,
    params: &[(S::mo, p::Kind::Normal)],
};
pub fn Template_safe_substitute_12(mut self_: Val, mut mapping: Val, mut kws: Val) -> R {
    let mapping = p::Cell::new(mapping);
    let mut convert = Val::Unbound;
    if p::same(&mapping.get("mapping")?, &__g(10)?) {
        mapping.set(kws.clone());
    } else {
        if p::truthy(&kws)? {
            mapping.set(p::call(&__k(30), Args::from([kws.clone(), mapping.get("mapping")?]))?);
        }
    }
    convert = {
        let mapping = mapping.clone();
        let self_ = self_.clone();
        p::Func::closure(
            &Template_safe_substitute_convert_13__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut mapping = mapping.clone();
                let mut self_ = self_.clone();
                let mut mo = std::mem::take(&mut a__[0]);
                let mut named = Val::Unbound;
                named = {
                    let t14_ = p::call_method(&mo, S::group, Args::from([__k(31)]))?;
                    if !p::truthy(&t14_)? { p::call_method(&mo, S::group, Args::from([__k(32)]))? } else { t14_ }
                };
                if !named.is_none() {
                    let r16_: R<()> = 'try15_: {
                        return Ok(Val::Str(
                            p::t!('try15_, p::str(&p::t!('try15_, p::getitem(&p::t!('try15_, mapping.get("mapping")), &named)))),
                        ));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r16_ {
                        Ok(()) => {}
                        Err(e17_) => {
                            if e17_.is(T::KeyError) {
                                return Ok(p::call_method(&mo, S::group, Args::default())?);
                            } else {
                                return Err(e17_);
                            }
                        }
                    }
                }
                if !p::call_method(&mo, S::group, Args::from([__k(33)]))?.is_none() {
                    return Ok(p::attr(&self_, S::delimiter)?);
                }
                if !p::call_method(&mo, S::group, Args::from([__k(28)]))?.is_none() {
                    return Ok(p::call_method(&mo, S::group, Args::default())?);
                }
                {
                    let e =
                        p::raised(p::construct(T::ValueError, Args::from([__k(34), p::attr(&self_, S::pattern)?]))?);
                    return Err(e);
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(p::call_method(
        &p::attr(&self_, S::pattern)?,
        S::sub,
        Args::from([convert.clone(), p::attr(&self_, S::template)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template_safe_substitute_12__v(a: &mut [Val]) -> R {
    Template_safe_substitute_12(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Template_safe_substitute_12__D: p::FnDef = p::FnDef {
    name: "safe_substitute",
    qualname: "Template.safe_substitute",
    module: __NAME,
    params: &[(S::self_, p::Kind::PositionalOnly), (S::mapping, p::Kind::PositionalOnly), (S::kws, p::Kind::Keywords)],
};
pub fn Template_is_valid_18(mut self_: Val) -> R {
    let mut mo = Val::Unbound;
    let mut it19_ = p::iter(&p::call_method(
        &p::attr(&self_, S::pattern)?,
        S::finditer,
        Args::from([p::attr(&self_, S::template)?]),
    )?)?;
    'l21_: while let Some(t20_) = it19_.next()? {
        mo = t20_;
        if !p::call_method(&mo, S::group, Args::from([__k(28)]))?.is_none() {
            return Ok(Val::Bool(false));
        }
        if (p::call_method(&mo, S::group, Args::from([__k(31)]))?.is_none()
            && p::call_method(&mo, S::group, Args::from([__k(32)]))?.is_none()
            && p::call_method(&mo, S::group, Args::from([__k(33)]))?.is_none())
        {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(34), p::attr(&self_, S::pattern)?]))?);
                return Err(e);
            }
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template_is_valid_18__v(a: &mut [Val]) -> R {
    Template_is_valid_18(std::mem::take(&mut a[0]))
}
static Template_is_valid_18__D: p::FnDef = p::FnDef {
    name: "is_valid",
    qualname: "Template.is_valid",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Template_get_identifiers_22(mut self_: Val) -> R {
    let mut ids = Val::Unbound;
    let mut mo = Val::Unbound;
    let mut named = Val::Unbound;
    ids = Val::list(vec![]);
    let mut it23_ = p::iter(&p::call_method(
        &p::attr(&self_, S::pattern)?,
        S::finditer,
        Args::from([p::attr(&self_, S::template)?]),
    )?)?;
    'l25_: while let Some(t24_) = it23_.next()? {
        mo = t24_;
        named = {
            let t26_ = p::call_method(&mo, S::group, Args::from([__k(31)]))?;
            if !p::truthy(&t26_)? { p::call_method(&mo, S::group, Args::from([__k(32)]))? } else { t26_ }
        };
        if (!named.is_none() && !p::contains(&ids, &named)?) {
            p::call_method(&ids, S::append, Args::from([named.clone()]))?;
        } else {
            if (named.is_none()
                && p::call_method(&mo, S::group, Args::from([__k(28)]))?.is_none()
                && p::call_method(&mo, S::group, Args::from([__k(33)]))?.is_none())
            {
                {
                    let e =
                        p::raised(p::construct(T::ValueError, Args::from([__k(34), p::attr(&self_, S::pattern)?]))?);
                    return Err(e);
                }
            }
        }
    }
    return Ok(ids.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Template_get_identifiers_22__v(a: &mut [Val]) -> R {
    Template_get_identifiers_22(std::mem::take(&mut a[0]))
}
static Template_get_identifiers_22__D: p::FnDef = p::FnDef {
    name: "get_identifiers",
    qualname: "Template.get_identifiers",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Formatter_format_27(mut self_: Val, mut format_string: Val, mut args: Val, mut kwargs: Val) -> R {
    return Ok(p::call_method(&self_, S::vformat, Args::from([format_string.clone(), args.clone(), kwargs.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_format_27__v(a: &mut [Val]) -> R {
    Formatter_format_27(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Formatter_format_27__D: p::FnDef = p::FnDef {
    name: "format",
    qualname: "Formatter.format",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::PositionalOnly),
        (S::format_string, p::Kind::PositionalOnly),
        (S::args, p::Kind::Rest),
        (S::kwargs, p::Kind::Keywords),
    ],
};
pub fn Formatter_vformat_28(mut self_: Val, mut format_string: Val, mut args: Val, mut kwargs: Val) -> R {
    let mut used_args = Val::Unbound;
    let mut result = Val::Unbound;
    let mut __ = Val::Unbound;
    used_args = Val::set(Default::default());
    let t29_ = p::call_method(
        &self_,
        S::_vformat,
        Args::from([format_string.clone(), args.clone(), kwargs.clone(), used_args.clone(), Val::Int(2i64)]),
    )?;
    let [t30_, t31_] = p::unpack::<2>(&t29_)?;
    result = t30_;
    __ = t31_;
    p::call_method(&self_, S::check_unused_args, Args::from([used_args.clone(), args.clone(), kwargs.clone()]))?;
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_vformat_28__v(a: &mut [Val]) -> R {
    Formatter_vformat_28(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Formatter_vformat_28__D: p::FnDef = p::FnDef {
    name: "vformat",
    qualname: "Formatter.vformat",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::format_string, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::kwargs, p::Kind::Normal),
    ],
};
pub fn Formatter__vformat_32(
    mut self_: Val,
    mut format_string: Val,
    mut args: Val,
    mut kwargs: Val,
    mut used_args: Val,
    mut recursion_depth: Val,
    mut auto_arg_index: Val,
) -> R {
    let mut result = Val::Unbound;
    let mut literal_text = Val::Unbound;
    let mut field_name = Val::Unbound;
    let mut format_spec = Val::Unbound;
    let mut conversion = Val::Unbound;
    let mut obj = Val::Unbound;
    let mut arg_used = Val::Unbound;
    if p::lt(&recursion_depth, 0i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(35)]))?);
            return Err(e);
        }
    }
    result = Val::list(vec![]);
    let mut it33_ = p::iter(&p::call_method(&self_, S::parse, Args::from([format_string.clone()]))?)?;
    'l35_: while let Some(t34_) = it33_.next()? {
        let [t36_, t37_, t38_, t39_] = p::unpack::<4>(&t34_)?;
        literal_text = t36_;
        field_name = t37_;
        format_spec = t38_;
        conversion = t39_;
        if p::truthy(&literal_text)? {
            p::call_method(&result, S::append, Args::from([literal_text.clone()]))?;
        }
        if !field_name.is_none() {
            if p::eq_str(&field_name, "")? {
                if p::same(&auto_arg_index, &Val::Bool(false)) {
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([__k(36)]))?);
                        return Err(e);
                    }
                }
                field_name = Val::Str(p::str(&auto_arg_index)?);
                p::augment(p::Op::Add, Val::Int(1i64), &mut auto_arg_index)?;
            } else {
                if p::truthy(&p::call_method(&field_name, S::isdigit, Args::default())?)? {
                    if p::truthy(&auto_arg_index)? {
                        {
                            let e = p::raised(p::construct(T::ValueError, Args::from([__k(36)]))?);
                            return Err(e);
                        }
                    }
                    auto_arg_index = Val::Bool(false);
                }
            }
            let t40_ =
                p::call_method(&self_, S::get_field, Args::from([field_name.clone(), args.clone(), kwargs.clone()]))?;
            let [t41_, t42_] = p::unpack::<2>(&t40_)?;
            obj = t41_;
            arg_used = t42_;
            p::call_method(&used_args, S::add, Args::from([arg_used.clone()]))?;
            obj = p::call_method(&self_, S::convert_field, Args::from([obj.clone(), conversion.clone()]))?;
            let t43_ = p::call_method(
                &self_,
                S::_vformat,
                Args::from([
                    format_spec.clone(),
                    args.clone(),
                    kwargs.clone(),
                    used_args.clone(),
                    p::sub(&recursion_depth, 1i64)?,
                ])
                .with(S::auto_arg_index, auto_arg_index.clone()),
            )?;
            let [t44_, t45_] = p::unpack::<2>(&t43_)?;
            format_spec = t44_;
            auto_arg_index = t45_;
            p::call_method(
                &result,
                S::append,
                Args::from([p::call_method(&self_, S::format_field, Args::from([obj.clone(), format_spec.clone()]))?]),
            )?;
        }
    }
    return Ok(Val::tuple([p::strs::join("", &result)?, auto_arg_index.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter__vformat_32__v(a: &mut [Val]) -> R {
    Formatter__vformat_32(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static Formatter__vformat_32__D: p::FnDef = p::FnDef {
    name: "_vformat",
    qualname: "Formatter._vformat",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::format_string, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::kwargs, p::Kind::Normal),
        (S::used_args, p::Kind::Normal),
        (S::recursion_depth, p::Kind::Normal),
        (S::auto_arg_index, p::Kind::Normal),
    ],
};
pub fn Formatter_get_value_46(mut self_: Val, mut key: Val, mut args: Val, mut kwargs: Val) -> R {
    if p::is_a(&key, T::Int) {
        return Ok(p::getitem(&args, &key)?);
    } else {
        return Ok(p::getitem(&kwargs, &key)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_get_value_46__v(a: &mut [Val]) -> R {
    Formatter_get_value_46(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Formatter_get_value_46__D: p::FnDef = p::FnDef {
    name: "get_value",
    qualname: "Formatter.get_value",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::key, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::kwargs, p::Kind::Normal),
    ],
};
pub fn Formatter_check_unused_args_47(mut self_: Val, mut used_args: Val, mut args: Val, mut kwargs: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_check_unused_args_47__v(a: &mut [Val]) -> R {
    Formatter_check_unused_args_47(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Formatter_check_unused_args_47__D: p::FnDef = p::FnDef {
    name: "check_unused_args",
    qualname: "Formatter.check_unused_args",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::used_args, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::kwargs, p::Kind::Normal),
    ],
};
pub fn Formatter_format_field_48(mut self_: Val, mut value: Val, mut format_spec: Val) -> R {
    return Ok(p::call(&__k(37), Args::from([value.clone(), format_spec.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_format_field_48__v(a: &mut [Val]) -> R {
    Formatter_format_field_48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Formatter_format_field_48__D: p::FnDef = p::FnDef {
    name: "format_field",
    qualname: "Formatter.format_field",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal), (S::format_spec, p::Kind::Normal)],
};
pub fn Formatter_convert_field_49(mut self_: Val, mut value: Val, mut conversion: Val) -> R {
    if conversion.is_none() {
        return Ok(value.clone());
    } else {
        if p::eq_str(&conversion, "s")? {
            return Ok(Val::Str(p::str(&value)?));
        } else {
            if p::eq_str(&conversion, "r")? {
                return Ok(Val::Str(p::repr(&value)?));
            } else {
                if p::eq_str(&conversion, "a")? {
                    return Ok(p::call(&__k(38), Args::from([value.clone()]))?);
                }
            }
        }
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([p::call_method(&__k(39), S::format, Args::from([conversion.clone()]))?]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_convert_field_49__v(a: &mut [Val]) -> R {
    Formatter_convert_field_49(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Formatter_convert_field_49__D: p::FnDef = p::FnDef {
    name: "convert_field",
    qualname: "Formatter.convert_field",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal), (S::conversion, p::Kind::Normal)],
};
pub fn Formatter_parse_50(mut self_: Val, mut format_string: Val) -> R {
    return Ok(p::call(&__k(40), Args::from([format_string.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_parse_50__v(a: &mut [Val]) -> R {
    Formatter_parse_50(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Formatter_parse_50__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "Formatter.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::format_string, p::Kind::Normal)],
};
pub fn Formatter_get_field_51(mut self_: Val, mut field_name: Val, mut args: Val, mut kwargs: Val) -> R {
    let mut first = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut obj = Val::Unbound;
    let mut is_attr = Val::Unbound;
    let mut i = Val::Unbound;
    let t52_ = p::call(&__k(41), Args::from([field_name.clone()]))?;
    let [t53_, t54_] = p::unpack::<2>(&t52_)?;
    first = t53_;
    rest = t54_;
    obj = p::call_method(&self_, S::get_value, Args::from([first.clone(), args.clone(), kwargs.clone()]))?;
    let mut it55_ = p::iter(&rest)?;
    'l57_: while let Some(t56_) = it55_.next()? {
        let [t58_, t59_] = p::unpack::<2>(&t56_)?;
        is_attr = t58_;
        i = t59_;
        if p::truthy(&is_attr)? {
            obj = p::builtins::getattr(Args::from([obj.clone(), i.clone()]))?;
        } else {
            obj = p::getitem(&obj, &i)?;
        }
    }
    return Ok(Val::tuple([obj.clone(), first.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Formatter_get_field_51__v(a: &mut [Val]) -> R {
    Formatter_get_field_51(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Formatter_get_field_51__D: p::FnDef = p::FnDef {
    name: "get_field",
    qualname: "Formatter.get_field",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::field_name, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::kwargs, p::Kind::Normal),
    ],
};
