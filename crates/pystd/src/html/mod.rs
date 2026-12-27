//! `html`
pub mod entities;
pub mod parser;

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "html";
fn __part0() -> R<()> {
    crate::html::entities::__init()?;
    __set(0, crate::html::entities::g__html5()?);
    __set(1, Val::list(vec![__k(0), __k(1)]));
    __set(2, {
        let mut d1_ = p::Dict::with_capacity(34);
        d1_.insert(Val::Int(0i64), __k(12))?;
        d1_.insert(Val::Int(13i64), __k(13))?;
        d1_.insert(Val::Int(128i64), __k(14))?;
        d1_.insert(Val::Int(129i64), __k(15))?;
        d1_.insert(Val::Int(130i64), __k(16))?;
        d1_.insert(Val::Int(131i64), __k(17))?;
        d1_.insert(Val::Int(132i64), __k(18))?;
        d1_.insert(Val::Int(133i64), __k(19))?;
        d1_.insert(Val::Int(134i64), __k(20))?;
        d1_.insert(Val::Int(135i64), __k(21))?;
        d1_.insert(Val::Int(136i64), __k(22))?;
        d1_.insert(Val::Int(137i64), __k(23))?;
        d1_.insert(Val::Int(138i64), __k(24))?;
        d1_.insert(Val::Int(139i64), __k(25))?;
        d1_.insert(Val::Int(140i64), __k(26))?;
        d1_.insert(Val::Int(141i64), __k(27))?;
        d1_.insert(Val::Int(142i64), __k(28))?;
        d1_.insert(Val::Int(143i64), __k(29))?;
        d1_.insert(Val::Int(144i64), __k(30))?;
        d1_.insert(Val::Int(145i64), __k(31))?;
        d1_.insert(Val::Int(146i64), __k(32))?;
        d1_.insert(Val::Int(147i64), __k(33))?;
        d1_.insert(Val::Int(148i64), __k(34))?;
        d1_.insert(Val::Int(149i64), __k(35))?;
        d1_.insert(Val::Int(150i64), __k(36))?;
        d1_.insert(Val::Int(151i64), __k(37))?;
        d1_.insert(Val::Int(152i64), __k(38))?;
        d1_.insert(Val::Int(153i64), __k(39))?;
        d1_.insert(Val::Int(154i64), __k(40))?;
        d1_.insert(Val::Int(155i64), __k(41))?;
        d1_.insert(Val::Int(156i64), __k(42))?;
        d1_.insert(Val::Int(157i64), __k(43))?;
        d1_.insert(Val::Int(158i64), __k(44))?;
        d1_.insert(Val::Int(159i64), __k(45))?;
        Val::dict(d1_)
    });
    __set(3, p::literal_set(&__k(46))?);
    __set(4, p::re::compile(Args::from([__k(50)]))?);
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
pub fn g___html5() -> R {
    __g(0)
}
pub fn g____all__() -> R {
    __g(1)
}
pub fn g___invalid_charrefs() -> R {
    __g(2)
}
pub fn g___invalid_codepoints() -> R {
    __g(3)
}
pub fn g___charref() -> R {
    __g(4)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_re" => p::re::module(),
        "escape" => escape__f(),
        "_replace_charref" => _replace_charref__f(),
        "unescape" => unescape__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(8); static __K: p::Globals = p::Globals::new(51); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("escape"),
    || Val::str("unescape"),
    || Val::str("&"),
    || Val::str("&amp;"),
    || Val::str("<"),
    || Val::str("&lt;"),
    || Val::str(">"),
    || Val::str("&gt;"),
    || Val::str("\""),
    || Val::str("&quot;"),
    || Val::str("'"),
    || Val::str("&#x27;"),
    || Val::str("�"),
    || Val::str("\r"),
    || Val::str("€"),
    || Val::str("\u{81}"),
    || Val::str("‚"),
    || Val::str("ƒ"),
    || Val::str("„"),
    || Val::str("…"),
    || Val::str("†"),
    || Val::str("‡"),
    || Val::str("ˆ"),
    || Val::str("‰"),
    || Val::str("Š"),
    || Val::str("‹"),
    || Val::str("Œ"),
    || Val::str("\u{8d}"),
    || Val::str("Ž"),
    || Val::str("\u{8f}"),
    || Val::str("\u{90}"),
    || Val::str("‘"),
    || Val::str("’"),
    || Val::str("“"),
    || Val::str("”"),
    || Val::str("•"),
    || Val::str("–"),
    || Val::str("—"),
    || Val::str("˜"),
    || Val::str("™"),
    || Val::str("š"),
    || Val::str("›"),
    || Val::str("œ"),
    || Val::str("\u{9d}"),
    || Val::str("ž"),
    || Val::str("Ÿ"),
    || {
        p::const_set([
            Val::Int(64976i64),
            Val::Int(64977i64),
            Val::Int(64978i64),
            Val::Int(64979i64),
            Val::Int(64980i64),
            Val::Int(64981i64),
            Val::Int(64982i64),
            Val::Int(64983i64),
            Val::Int(64984i64),
            Val::Int(64985i64),
            Val::Int(64986i64),
            Val::Int(64987i64),
            Val::Int(64988i64),
            Val::Int(64989i64),
            Val::Int(64990i64),
            Val::Int(64991i64),
            Val::Int(64992i64),
            Val::Int(64993i64),
            Val::Int(64994i64),
            Val::Int(64995i64),
            Val::Int(64996i64),
            Val::Int(64997i64),
            Val::Int(64998i64),
            Val::Int(64999i64),
            Val::Int(65000i64),
            Val::Int(65001i64),
            Val::Int(65002i64),
            Val::Int(65003i64),
            Val::Int(65004i64),
            Val::Int(65005i64),
            Val::Int(65006i64),
            Val::Int(65007i64),
            Val::Int(65534i64),
            Val::Int(131070i64),
            Val::Int(196606i64),
            Val::Int(262142i64),
            Val::Int(327678i64),
            Val::Int(393214i64),
            Val::Int(458750i64),
            Val::Int(524286i64),
            Val::Int(589822i64),
            Val::Int(655358i64),
            Val::Int(720894i64),
            Val::Int(786430i64),
            Val::Int(851966i64),
            Val::Int(917502i64),
            Val::Int(983038i64),
            Val::Int(1048574i64),
            Val::Int(1114110i64),
            Val::Int(65535i64),
            Val::Int(131071i64),
            Val::Int(196607i64),
            Val::Int(262143i64),
            Val::Int(327679i64),
            Val::Int(393215i64),
            Val::Int(458751i64),
            Val::Int(524287i64),
            Val::Int(589823i64),
            Val::Int(655359i64),
            Val::Int(720895i64),
            Val::Int(786431i64),
            Val::Int(851967i64),
            Val::Int(917503i64),
            Val::Int(983039i64),
            Val::Int(1048575i64),
            Val::Int(1i64),
            Val::Int(2i64),
            Val::Int(3i64),
            Val::Int(4i64),
            Val::Int(5i64),
            Val::Int(6i64),
            Val::Int(7i64),
            Val::Int(8i64),
            Val::Int(11i64),
            Val::Int(14i64),
            Val::Int(15i64),
            Val::Int(16i64),
            Val::Int(17i64),
            Val::Int(18i64),
            Val::Int(19i64),
            Val::Int(20i64),
            Val::Int(21i64),
            Val::Int(22i64),
            Val::Int(23i64),
            Val::Int(24i64),
            Val::Int(25i64),
            Val::Int(26i64),
            Val::Int(27i64),
            Val::Int(28i64),
            Val::Int(29i64),
            Val::Int(30i64),
            Val::Int(31i64),
            Val::Int(127i64),
            Val::Int(128i64),
            Val::Int(129i64),
            Val::Int(130i64),
            Val::Int(131i64),
            Val::Int(132i64),
            Val::Int(133i64),
            Val::Int(134i64),
            Val::Int(135i64),
            Val::Int(136i64),
            Val::Int(137i64),
            Val::Int(138i64),
            Val::Int(139i64),
            Val::Int(140i64),
            Val::Int(141i64),
            Val::Int(142i64),
            Val::Int(143i64),
            Val::Int(144i64),
            Val::Int(145i64),
            Val::Int(146i64),
            Val::Int(147i64),
            Val::Int(148i64),
            Val::Int(149i64),
            Val::Int(150i64),
            Val::Int(151i64),
            Val::Int(152i64),
            Val::Int(153i64),
            Val::Int(154i64),
            Val::Int(155i64),
            Val::Int(156i64),
            Val::Int(157i64),
            Val::Int(158i64),
            Val::Int(159i64),
            Val::Int(1114111i64),
        ])
    },
    || Val::str("xX"),
    || Val::str(";"),
    || Val::str(""),
    || Val::str("&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\\t\\n\\f <&#;]{1,32};?)"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "_html5",
    "__all__",
    "_invalid_charrefs",
    "_invalid_codepoints",
    "_charref",
    "escape",
    "_replace_charref",
    "unescape",
];
pub fn escape(mut s: Val, mut quote: Val) -> R {
    s = p::call_method(&s, S::replace, Args::from([__k(2), __k(3)]))?;
    s = p::call_method(&s, S::replace, Args::from([__k(4), __k(5)]))?;
    s = p::call_method(&s, S::replace, Args::from([__k(6), __k(7)]))?;
    if p::truthy(&quote)? {
        s = p::call_method(&s, S::replace, Args::from([__k(8), __k(9)]))?;
        s = p::call_method(&s, S::replace, Args::from([__k(10), __k(11)]))?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn escape__v(a: &mut [Val]) -> R {
    escape(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static escape__D: p::FnDef = p::FnDef {
    name: "escape",
    qualname: "escape",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::quote, p::Kind::Normal)],
};
pub fn escape__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&escape__D, escape__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn _replace_charref(mut s: Val) -> R {
    let mut num = Val::Unbound;
    let mut x = Val::Unbound;
    s = p::call_method(&s, S::group, Args::from([Val::Int(1i64)]))?;
    if p::eq_str(&p::at(&s, 0i64)?, "#")? {
        if p::contains(&__k(47), &p::at(&s, 1i64)?)? {
            num = p::construct(
                T::Int,
                Args::from([
                    p::call_method(
                        &p::slice(&s, &Val::Int(2i64), &Val::None, &Val::None)?,
                        S::rstrip,
                        Args::from([__k(48)]),
                    )?,
                    Val::Int(16i64),
                ]),
            )?;
        } else {
            num = p::builtins::to_int(&p::call_method(
                &p::slice(&s, &Val::Int(1i64), &Val::None, &Val::None)?,
                S::rstrip,
                Args::from([__k(48)]),
            )?)?;
        }
        if p::contains(&__g(2)?, &num)? {
            return Ok(p::getitem(&__g(2)?, &num)?);
        }
        if (({
            let t2_ = 55296i64;
            let t3_ = num.clone();
            if !p::le(t2_, &t3_)? { false } else { p::le(&t3_, 57343i64)? }
        }) || p::gt(&num, 1114111i64)?)
        {
            return Ok(__k(12));
        }
        if p::contains(&__g(3)?, &num)? {
            return Ok(__k(49));
        }
        return Ok(p::builtins::chr(&num)?);
    } else {
        if p::contains(&crate::html::entities::g__html5()?, &s)? {
            return Ok(p::getitem(&crate::html::entities::g__html5()?, &s)?);
        }
        let mut it4_ = p::range_iter(&[p::sub(p::len(&s)?, 1i64)?, Val::Int(1i64), Val::Int((-1i64))])?;
        'e7_: {
            'l6_: while let Some(t5_) = it4_.next()? {
                x = t5_;
                if p::contains(&crate::html::entities::g__html5()?, &p::slice(&s, &Val::None, &x, &Val::None)?)? {
                    return Ok(p::add(
                        &p::getitem(&crate::html::entities::g__html5()?, &p::slice(&s, &Val::None, &x, &Val::None)?)?,
                        &p::slice(&s, &x, &Val::None, &Val::None)?,
                    )?);
                }
            }
            return Ok(p::add(&__k(2), &s)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _replace_charref__v(a: &mut [Val]) -> R {
    _replace_charref(std::mem::take(&mut a[0]))
}
static _replace_charref__D: p::FnDef = p::FnDef {
    name: "_replace_charref",
    qualname: "_replace_charref",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal)],
};
pub fn _replace_charref__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&_replace_charref__D, _replace_charref__v, vec![]))
}
pub fn unescape(mut s: Val) -> R {
    if !p::contains(&s, &__k(2))? {
        return Ok(s.clone());
    }
    return Ok(p::call_method(&__g(4)?, S::sub, Args::from([_replace_charref__f(), s.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unescape__v(a: &mut [Val]) -> R {
    unescape(std::mem::take(&mut a[0]))
}
static unescape__D: p::FnDef =
    p::FnDef { name: "unescape", qualname: "unescape", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn unescape__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&unescape__D, unescape__v, vec![]))
}
