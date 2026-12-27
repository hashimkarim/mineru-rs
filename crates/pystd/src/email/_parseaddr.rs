//! `email._parseaddr`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email._parseaddr";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3)]));
    __set(1, __k(4));
    __set(2, __k(5));
    __set(3, __k(6));
    __set(
        4,
        Val::list(vec![
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            __k(12),
            __k(13),
            __k(14),
            __k(15),
            __k(16),
            __k(17),
            __k(18),
            __k(19),
            __k(20),
            __k(21),
            __k(22),
            __k(11),
            __k(23),
            __k(24),
            __k(25),
            __k(26),
            __k(27),
            __k(28),
            __k(29),
        ]),
    );
    __set(5, Val::list(vec![__k(30), __k(31), __k(32), __k(33), __k(34), __k(35), __k(36)]));
    __set(6, {
        let mut d1_ = p::Dict::with_capacity(14);
        d1_.insert(__k(37), Val::Int(0i64))?;
        d1_.insert(__k(38), Val::Int(0i64))?;
        d1_.insert(__k(39), Val::Int(0i64))?;
        d1_.insert(__k(40), Val::Int(0i64))?;
        d1_.insert(__k(41), Val::Int((-400i64)))?;
        d1_.insert(__k(42), Val::Int((-300i64)))?;
        d1_.insert(__k(43), Val::Int((-500i64)))?;
        d1_.insert(__k(44), Val::Int((-400i64)))?;
        d1_.insert(__k(45), Val::Int((-600i64)))?;
        d1_.insert(__k(46), Val::Int((-500i64)))?;
        d1_.insert(__k(47), Val::Int((-700i64)))?;
        d1_.insert(__k(48), Val::Int((-600i64)))?;
        d1_.insert(__k(49), Val::Int((-800i64)))?;
        d1_.insert(__k(50), Val::Int((-700i64)))?;
        Val::dict(d1_)
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&AddrlistClass___init___37__D, AddrlistClass___init___37__v, vec![]));
        ns.set(S::gotonext, p::Func::plain(&AddrlistClass_gotonext_47__D, AddrlistClass_gotonext_47__v, vec![]));
        ns.set(
            S::getaddrlist,
            p::Func::plain(&AddrlistClass_getaddrlist_51__D, AddrlistClass_getaddrlist_51__v, vec![]),
        );
        ns.set(S::getaddress, p::Func::plain(&AddrlistClass_getaddress_53__D, AddrlistClass_getaddress_53__v, vec![]));
        ns.set(
            S::getrouteaddr,
            p::Func::plain(&AddrlistClass_getrouteaddr_66__D, AddrlistClass_getrouteaddr_66__v, vec![]),
        );
        ns.set(
            S::getaddrspec,
            p::Func::plain(&AddrlistClass_getaddrspec_78__D, AddrlistClass_getaddrspec_78__v, vec![]),
        );
        ns.set(S::getdomain, p::Func::plain(&AddrlistClass_getdomain_84__D, AddrlistClass_getdomain_84__v, vec![]));
        ns.set(
            S::getdelimited,
            p::Func::plain(
                &AddrlistClass_getdelimited_90__D,
                AddrlistClass_getdelimited_90__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(S::getquote, p::Func::plain(&AddrlistClass_getquote_98__D, AddrlistClass_getquote_98__v, vec![]));
        ns.set(S::getcomment, p::Func::plain(&AddrlistClass_getcomment_99__D, AddrlistClass_getcomment_99__v, vec![]));
        ns.set(
            S::getdomainliteral,
            p::Func::plain(&AddrlistClass_getdomainliteral_100__D, AddrlistClass_getdomainliteral_100__v, vec![]),
        );
        ns.set(
            S::getatom,
            p::Func::plain(&AddrlistClass_getatom_101__D, AddrlistClass_getatom_101__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::getphraselist,
            p::Func::plain(&AddrlistClass_getphraselist_105__D, AddrlistClass_getphraselist_105__v, vec![]),
        );
        let made = p::build_class("AddrlistClass", "AddrlistClass", __NAME, vec![], ns)?;
        made
    });
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&AddressList___init___109__D, AddressList___init___109__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&AddressList___len___112__D, AddressList___len___112__v, vec![]));
        ns.set(S::__add__, p::Func::plain(&AddressList___add___113__D, AddressList___add___113__v, vec![]));
        ns.set(S::__iadd__, p::Func::plain(&AddressList___iadd___118__D, AddressList___iadd___118__v, vec![]));
        ns.set(S::__sub__, p::Func::plain(&AddressList___sub___122__D, AddressList___sub___122__v, vec![]));
        ns.set(S::__isub__, p::Func::plain(&AddressList___isub___126__D, AddressList___isub___126__v, vec![]));
        ns.set(S::__getitem__, p::Func::plain(&AddressList___getitem___130__D, AddressList___getitem___130__v, vec![]));
        let made = p::build_class("AddressList", "AddressList", __NAME, vec![__g(7)?], ns)?;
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
pub fn g__SPACE() -> R {
    __g(1)
}
pub fn g__EMPTYSTRING() -> R {
    __g(2)
}
pub fn g__COMMASPACE() -> R {
    __g(3)
}
pub fn g___monthnames() -> R {
    __g(4)
}
pub fn g___daynames() -> R {
    __g(5)
}
pub fn g___timezones() -> R {
    __g(6)
}
pub fn g__AddrlistClass() -> R {
    __g(7)
}
pub fn g__AddressList() -> R {
    __g(8)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "time" => p::time::module(),
        "calendar" => p::time::calendar::module(),
        "parsedate_tz" => parsedate_tz__f(),
        "_parsedate_tz" => _parsedate_tz__f(),
        "parsedate" => parsedate__f(),
        "mktime_tz" => mktime_tz__f(),
        "quote" => quote__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(14); static __K: p::Globals = p::Globals::new(78); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("mktime_tz"),
    || Val::str("parsedate"),
    || Val::str("parsedate_tz"),
    || Val::str("quote"),
    || Val::str(" "),
    || Val::str(""),
    || Val::str(", "),
    || Val::str("jan"),
    || Val::str("feb"),
    || Val::str("mar"),
    || Val::str("apr"),
    || Val::str("may"),
    || Val::str("jun"),
    || Val::str("jul"),
    || Val::str("aug"),
    || Val::str("sep"),
    || Val::str("oct"),
    || Val::str("nov"),
    || Val::str("dec"),
    || Val::str("january"),
    || Val::str("february"),
    || Val::str("march"),
    || Val::str("april"),
    || Val::str("june"),
    || Val::str("july"),
    || Val::str("august"),
    || Val::str("september"),
    || Val::str("october"),
    || Val::str("november"),
    || Val::str("december"),
    || Val::str("mon"),
    || Val::str("tue"),
    || Val::str("wed"),
    || Val::str("thu"),
    || Val::str("fri"),
    || Val::str("sat"),
    || Val::str("sun"),
    || Val::str("UT"),
    || Val::str("UTC"),
    || Val::str("GMT"),
    || Val::str("Z"),
    || Val::str("AST"),
    || Val::str("ADT"),
    || Val::str("EST"),
    || Val::str("EDT"),
    || Val::str("CST"),
    || Val::str("CDT"),
    || Val::str("MST"),
    || Val::str("MDT"),
    || Val::str("PST"),
    || Val::str("PDT"),
    || Val::str(","),
    || Val::str("-"),
    || Val::str("+"),
    || Val::str(":"),
    || Val::str("0"),
    || Val::str("."),
    || Val::tuple([Val::Int((-1i64))]),
    || Val::str("\\"),
    || Val::str("\\\\"),
    || Val::str("\""),
    || Val::str("\\\""),
    || Val::str("()<>@,:;.\"[]"),
    || Val::str(" \t"),
    || Val::str("\r\n"),
    || Val::str("\n\r"),
    || Val::tuple([Val::str(""), Val::str("")]),
    || Val::str(".@"),
    || Val::str(" ("),
    || Val::str(")"),
    || Val::str("\"%s\""),
    || Val::str("@"),
    || Val::str("\"\r"),
    || Val::str("("),
    || Val::str(")\r"),
    || Val::str("["),
    || Val::str("]\r"),
    || Val::str("[%s]"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "SPACE",
    "EMPTYSTRING",
    "COMMASPACE",
    "_monthnames",
    "_daynames",
    "_timezones",
    "AddrlistClass",
    "AddressList",
    "parsedate_tz",
    "_parsedate_tz",
    "parsedate",
    "mktime_tz",
    "quote",
];
pub fn parsedate_tz(mut data: Val) -> R {
    let mut res = Val::Unbound;
    res = _parsedate_tz(data.clone())?;
    if !p::truthy(&res)? {
        return Ok(Val::None);
    }
    if p::at(&res, 9i64)?.is_none() {
        let t2_ = Val::Int(0i64);
        p::setitem(&res, &Val::Int(9i64), t2_)?;
    }
    return Ok(p::construct(T::Tuple, Args::from([res.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parsedate_tz__v(a: &mut [Val]) -> R {
    parsedate_tz(std::mem::take(&mut a[0]))
}
static parsedate_tz__D: p::FnDef =
    p::FnDef { name: "parsedate_tz", qualname: "parsedate_tz", module: __NAME, params: &[(S::data, p::Kind::Normal)] };
pub fn parsedate_tz__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&parsedate_tz__D, parsedate_tz__v, vec![]))
}
pub fn _parsedate_tz(mut data: Val) -> R {
    let mut i = Val::Unbound;
    let mut stuff = Val::Unbound;
    let mut s = Val::Unbound;
    let mut dd = Val::Unbound;
    let mut mm = Val::Unbound;
    let mut yy = Val::Unbound;
    let mut tm = Val::Unbound;
    let mut tz = Val::Unbound;
    let mut thh = Val::Unbound;
    let mut tmm = Val::Unbound;
    let mut tss = Val::Unbound;
    let mut tzoffset = Val::Unbound;
    let mut tzsign = Val::Unbound;
    if !p::truthy(&data)? {
        return Ok(Val::None);
    }
    data = p::call_method(&data, S::split, Args::default())?;
    if !p::truthy(&data)? {
        return Ok(Val::None);
    }
    if (p::truthy(&p::call_method(&p::at(&data, 0i64)?, S::endswith, Args::from([__k(51)]))?)?
        || p::contains(&__g(5)?, &p::call_method(&p::at(&data, 0i64)?, S::lower, Args::default())?)?)
    {
        p::delitem(&data, &Val::Int(0i64))?;
    } else {
        i = p::call_method(&p::at(&data, 0i64)?, S::rfind, Args::from([__k(51)]))?;
        if p::ge(&i, 0i64)? {
            let t3_ = p::slice(&p::at(&data, 0i64)?, &p::add(&i, 1i64)?, &Val::None, &Val::None)?;
            p::setitem(&data, &Val::Int(0i64), t3_)?;
        }
    }
    if p::eq(p::len(&data)?, 3i64)? {
        stuff = p::call_method(&p::at(&data, 0i64)?, S::split, Args::from([__k(52)]))?;
        if p::eq(p::len(&stuff)?, 3i64)? {
            data = p::add(&stuff, &p::slice(&data, &Val::Int(1i64), &Val::None, &Val::None)?)?;
        }
    }
    if p::eq(p::len(&data)?, 4i64)? {
        s = p::at(&data, 3i64)?;
        i = p::call_method(&s, S::find, Args::from([__k(53)]))?;
        if p::eq(&i, (-1i64))? {
            i = p::call_method(&s, S::find, Args::from([__k(52)]))?;
        }
        if p::gt(&i, 0i64)? {
            let t4_ =
                Val::list(vec![p::slice(&s, &Val::None, &i, &Val::None)?, p::slice(&s, &i, &Val::None, &Val::None)?]);
            p::setitem(&data, &p::construct(T::Slice, Args::from([Val::Int(3i64), Val::None, Val::None]))?, t4_)?;
        } else {
            p::call_method(&data, S::append, Args::from([__k(5)]))?;
        }
    }
    if p::lt(p::len(&data)?, 5i64)? {
        return Ok(Val::None);
    }
    data = p::slice(&data, &Val::None, &Val::Int(5i64), &Val::None)?;
    let t5_ = data.clone();
    let [t6_, t7_, t8_, t9_, t10_] = p::unpack::<5>(&t5_)?;
    dd = t6_;
    mm = t7_;
    yy = t8_;
    tm = t9_;
    tz = t10_;
    if !(p::truthy(&dd)? && p::truthy(&mm)? && p::truthy(&yy)?) {
        return Ok(Val::None);
    }
    mm = p::call_method(&mm, S::lower, Args::default())?;
    if !p::contains(&__g(4)?, &mm)? {
        let t11_ = mm.clone();
        let t12_ = p::call_method(&dd, S::lower, Args::default())?;
        dd = t11_;
        mm = t12_;
        if !p::contains(&__g(4)?, &mm)? {
            return Ok(Val::None);
        }
    }
    mm = p::add(&p::call_method(&__g(4)?, S::index, Args::from([mm.clone()]))?, 1i64)?;
    if p::gt(&mm, 12i64)? {
        p::augment(p::Op::Sub, Val::Int(12i64), &mut mm)?;
    }
    if p::eq_str(&p::at(&dd, (-1i64))?, ",")? {
        dd = p::slice(&dd, &Val::None, &Val::Int((-1i64)), &Val::None)?;
    }
    i = p::call_method(&yy, S::find, Args::from([__k(54)]))?;
    if p::gt(&i, 0i64)? {
        let t13_ = tm.clone();
        let t14_ = yy.clone();
        yy = t13_;
        tm = t14_;
    }
    if p::eq_str(&p::at(&yy, (-1i64))?, ",")? {
        yy = p::slice(&yy, &Val::None, &Val::Int((-1i64)), &Val::None)?;
        if !p::truthy(&yy)? {
            return Ok(Val::None);
        }
    }
    if !p::truthy(&p::call_method(&p::at(&yy, 0i64)?, S::isdigit, Args::default())?)? {
        let t15_ = tz.clone();
        let t16_ = yy.clone();
        yy = t15_;
        tz = t16_;
    }
    if p::eq_str(&p::at(&tm, (-1i64))?, ",")? {
        tm = p::slice(&tm, &Val::None, &Val::Int((-1i64)), &Val::None)?;
    }
    tm = p::call_method(&tm, S::split, Args::from([__k(54)]))?;
    if p::eq(p::len(&tm)?, 2i64)? {
        let t17_ = tm.clone();
        let [t18_, t19_] = p::unpack::<2>(&t17_)?;
        thh = t18_;
        tmm = t19_;
        tss = __k(55);
    } else {
        if p::eq(p::len(&tm)?, 3i64)? {
            let t20_ = tm.clone();
            let [t21_, t22_, t23_] = p::unpack::<3>(&t20_)?;
            thh = t21_;
            tmm = t22_;
            tss = t23_;
        } else {
            if (p::eq(p::len(&tm)?, 1i64)? && p::contains(&p::at(&tm, 0i64)?, &__k(56))?) {
                tm = p::call_method(&p::at(&tm, 0i64)?, S::split, Args::from([__k(56)]))?;
                if p::eq(p::len(&tm)?, 2i64)? {
                    let t24_ = tm.clone();
                    let [t25_, t26_] = p::unpack::<2>(&t24_)?;
                    thh = t25_;
                    tmm = t26_;
                    tss = Val::Int(0i64);
                } else {
                    if p::eq(p::len(&tm)?, 3i64)? {
                        let t27_ = tm.clone();
                        let [t28_, t29_, t30_] = p::unpack::<3>(&t27_)?;
                        thh = t28_;
                        tmm = t29_;
                        tss = t30_;
                    } else {
                        return Ok(Val::None);
                    }
                }
            } else {
                return Ok(Val::None);
            }
        }
    }
    let r32_: R<()> = 'try31_: {
        yy = p::t!('try31_, p::builtins::to_int(&yy));
        dd = p::t!('try31_, p::builtins::to_int(&dd));
        thh = p::t!('try31_, p::builtins::to_int(&thh));
        tmm = p::t!('try31_, p::builtins::to_int(&tmm));
        tss = p::t!('try31_, p::builtins::to_int(&tss));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r32_ {
        Ok(()) => {}
        Err(e33_) => {
            if e33_.is(T::ValueError) {
                return Ok(Val::None);
            } else {
                return Err(e33_);
            }
        }
    }
    if p::lt(&yy, 100i64)? {
        if p::gt(&yy, 68i64)? {
            p::augment(p::Op::Add, Val::Int(1900i64), &mut yy)?;
        } else {
            p::augment(p::Op::Add, Val::Int(2000i64), &mut yy)?;
        }
    }
    tzoffset = Val::None;
    tz = p::call_method(&tz, S::upper, Args::default())?;
    if p::contains(&__g(6)?, &tz)? {
        tzoffset = p::getitem(&__g(6)?, &tz)?;
    } else {
        let r35_: R<()> = 'try34_: {
            tzoffset = p::t!('try34_, p::builtins::to_int(&tz));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r35_ {
            Ok(()) => {}
            Err(e36_) => {
                if e36_.is(T::ValueError) {
                } else {
                    return Err(e36_);
                }
            }
        }
        if (p::eq(&tzoffset, 0i64)? && p::truthy(&p::call_method(&tz, S::startswith, Args::from([__k(52)]))?)?) {
            tzoffset = Val::None;
        }
    }
    if p::truthy(&tzoffset)? {
        if p::lt(&tzoffset, 0i64)? {
            tzsign = Val::Int((-1i64));
            tzoffset = p::neg(&tzoffset)?;
        } else {
            tzsign = Val::Int(1i64);
        }
        tzoffset = p::mul(
            &tzsign,
            &p::add(
                &p::mul(&p::floordiv(&tzoffset, 100i64)?, 3600i64)?,
                &p::mul(&p::modulo(&tzoffset, 100i64)?, 60i64)?,
            )?,
        )?;
    }
    return Ok(Val::list(vec![
        yy.clone(),
        mm.clone(),
        dd.clone(),
        thh.clone(),
        tmm.clone(),
        tss.clone(),
        Val::Int(0i64),
        Val::Int(1i64),
        Val::Int((-1i64)),
        tzoffset.clone(),
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parsedate_tz__v(a: &mut [Val]) -> R {
    _parsedate_tz(std::mem::take(&mut a[0]))
}
static _parsedate_tz__D: p::FnDef = p::FnDef {
    name: "_parsedate_tz",
    qualname: "_parsedate_tz",
    module: __NAME,
    params: &[(S::data, p::Kind::Normal)],
};
pub fn _parsedate_tz__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&_parsedate_tz__D, _parsedate_tz__v, vec![]))
}
pub fn parsedate(mut data: Val) -> R {
    let mut t = Val::Unbound;
    t = parsedate_tz(data.clone())?;
    if p::is_a(&t, T::Tuple) {
        return Ok(p::slice(&t, &Val::None, &Val::Int(9i64), &Val::None)?);
    } else {
        return Ok(t.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parsedate__v(a: &mut [Val]) -> R {
    parsedate(std::mem::take(&mut a[0]))
}
static parsedate__D: p::FnDef =
    p::FnDef { name: "parsedate", qualname: "parsedate", module: __NAME, params: &[(S::data, p::Kind::Normal)] };
pub fn parsedate__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&parsedate__D, parsedate__v, vec![]))
}
pub fn mktime_tz(mut data: Val) -> R {
    let mut t = Val::Unbound;
    if p::at(&data, 9i64)?.is_none() {
        return Ok(p::time::mktime(Args::from([p::add(
            &p::slice(&data, &Val::None, &Val::Int(8i64), &Val::None)?,
            &__k(57),
        )?]))?);
    } else {
        t = p::time::calendar::timegm(Args::from([data.clone()]))?;
        return Ok(p::sub(&t, &p::at(&data, 9i64)?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn mktime_tz__v(a: &mut [Val]) -> R {
    mktime_tz(std::mem::take(&mut a[0]))
}
static mktime_tz__D: p::FnDef =
    p::FnDef { name: "mktime_tz", qualname: "mktime_tz", module: __NAME, params: &[(S::data, p::Kind::Normal)] };
pub fn mktime_tz__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&mktime_tz__D, mktime_tz__v, vec![]))
}
pub fn quote(mut str: Val) -> R {
    return Ok(p::call_method(
        &p::call_method(&str, S::replace, Args::from([__k(58), __k(59)]))?,
        S::replace,
        Args::from([__k(60), __k(61)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote__v(a: &mut [Val]) -> R {
    quote(std::mem::take(&mut a[0]))
}
static quote__D: p::FnDef =
    p::FnDef { name: "quote", qualname: "quote", module: __NAME, params: &[(S::str, p::Kind::Normal)] };
pub fn quote__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&quote__D, quote__v, vec![]))
}
pub fn AddrlistClass___init___37(mut self_: Val, mut field: Val) -> R {
    let t38_ = __k(62);
    p::set_attr(&self_, S::specials, t38_)?;
    let t39_ = Val::Int(0i64);
    p::set_attr(&self_, S::pos, t39_)?;
    let t40_ = __k(63);
    p::set_attr(&self_, S::LWS, t40_)?;
    let t41_ = __k(64);
    p::set_attr(&self_, S::CR, t41_)?;
    let t42_ = p::add(&p::attr(&self_, S::LWS)?, &p::attr(&self_, S::CR)?)?;
    p::set_attr(&self_, S::FWS, t42_)?;
    let t43_ = p::add(&p::add(&p::attr(&self_, S::specials)?, &p::attr(&self_, S::LWS)?)?, &p::attr(&self_, S::CR)?)?;
    p::set_attr(&self_, S::atomends, t43_)?;
    let t44_ = p::call_method(&p::attr(&self_, S::atomends)?, S::replace, Args::from([__k(56), __k(5)]))?;
    p::set_attr(&self_, S::phraseends, t44_)?;
    let t45_ = field.clone();
    p::set_attr(&self_, S::field, t45_)?;
    let t46_ = Val::list(vec![]);
    p::set_attr(&self_, S::commentlist, t46_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass___init___37__v(a: &mut [Val]) -> R {
    AddrlistClass___init___37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddrlistClass___init___37__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "AddrlistClass.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::field, p::Kind::Normal)],
};
pub fn AddrlistClass_gotonext_47(mut self_: Val) -> R {
    let mut wslist = Val::Unbound;
    wslist = Val::list(vec![]);
    'l48_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::contains(
            &p::add(&p::attr(&self_, S::LWS)?, &__k(65))?,
            &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?,
        )? {
            if !p::contains(&__k(65), &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)? {
                p::call_method(
                    &wslist,
                    S::append,
                    Args::from([p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?]),
                )?;
            }
            let t49_ = self_.clone();
            let t50_ = p::attr(&t49_, S::pos)?;
            let t50_ = p::inplace(p::Op::Add, &t50_, 1i64)?;
            p::set_attr(&t49_, S::pos, t50_)?;
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "(")? {
                p::call_method(
                    &p::attr(&self_, S::commentlist)?,
                    S::append,
                    Args::from([p::call_method(&self_, S::getcomment, Args::default())?]),
                )?;
            } else {
                break 'l48_;
            }
        }
    }
    return Ok(p::call_method(&__g(2)?, S::join, Args::from([wslist.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_gotonext_47__v(a: &mut [Val]) -> R {
    AddrlistClass_gotonext_47(std::mem::take(&mut a[0]))
}
static AddrlistClass_gotonext_47__D: p::FnDef = p::FnDef {
    name: "gotonext",
    qualname: "AddrlistClass.gotonext",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getaddrlist_51(mut self_: Val) -> R {
    let mut result = Val::Unbound;
    let mut ad = Val::Unbound;
    result = Val::list(vec![]);
    'l52_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        ad = p::call_method(&self_, S::getaddress, Args::default())?;
        if p::truthy(&ad)? {
            p::augment(p::Op::Add, ad.clone(), &mut result)?;
        } else {
            p::call_method(&result, S::append, Args::from([__k(66)]))?;
        }
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getaddrlist_51__v(a: &mut [Val]) -> R {
    AddrlistClass_getaddrlist_51(std::mem::take(&mut a[0]))
}
static AddrlistClass_getaddrlist_51__D: p::FnDef = p::FnDef {
    name: "getaddrlist",
    qualname: "AddrlistClass.getaddrlist",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getaddress_53(mut self_: Val) -> R {
    let mut oldpos = Val::Unbound;
    let mut oldcl = Val::Unbound;
    let mut plist = Val::Unbound;
    let mut returnlist = Val::Unbound;
    let mut addrspec = Val::Unbound;
    let mut fieldlen = Val::Unbound;
    let mut routeaddr = Val::Unbound;
    let t54_ = Val::list(vec![]);
    p::set_attr(&self_, S::commentlist, t54_)?;
    p::call_method(&self_, S::gotonext, Args::default())?;
    oldpos = p::attr(&self_, S::pos)?;
    oldcl = p::attr(&self_, S::commentlist)?;
    plist = p::call_method(&self_, S::getphraselist, Args::default())?;
    p::call_method(&self_, S::gotonext, Args::default())?;
    returnlist = Val::list(vec![]);
    if p::ge(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::truthy(&plist)? {
            returnlist = Val::list(vec![Val::tuple([
                p::call_method(&__g(1)?, S::join, Args::from([p::attr(&self_, S::commentlist)?]))?,
                p::at(&plist, 0i64)?,
            ])]);
        }
    } else {
        if p::contains(&__k(67), &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)? {
            let t55_ = oldpos.clone();
            p::set_attr(&self_, S::pos, t55_)?;
            let t56_ = oldcl.clone();
            p::set_attr(&self_, S::commentlist, t56_)?;
            addrspec = p::call_method(&self_, S::getaddrspec, Args::default())?;
            returnlist = Val::list(vec![Val::tuple([
                p::call_method(&__g(1)?, S::join, Args::from([p::attr(&self_, S::commentlist)?]))?,
                addrspec.clone(),
            ])]);
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ":")? {
                returnlist = Val::list(vec![]);
                fieldlen = Val::Int(p::len(&p::attr(&self_, S::field)?)?);
                let t57_ = self_.clone();
                let t58_ = p::attr(&t57_, S::pos)?;
                let t58_ = p::inplace(p::Op::Add, &t58_, 1i64)?;
                p::set_attr(&t57_, S::pos, t58_)?;
                'l59_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
                    p::call_method(&self_, S::gotonext, Args::default())?;
                    if (p::lt(&p::attr(&self_, S::pos)?, &fieldlen)?
                        && p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ";")?)
                    {
                        let t60_ = self_.clone();
                        let t61_ = p::attr(&t60_, S::pos)?;
                        let t61_ = p::inplace(p::Op::Add, &t61_, 1i64)?;
                        p::set_attr(&t60_, S::pos, t61_)?;
                        break 'l59_;
                    }
                    returnlist = p::add(&returnlist, &p::call_method(&self_, S::getaddress, Args::default())?)?;
                }
            } else {
                if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "<")? {
                    routeaddr = p::call_method(&self_, S::getrouteaddr, Args::default())?;
                    if p::truthy(&p::attr(&self_, S::commentlist)?)? {
                        returnlist = Val::list(vec![Val::tuple([
                            p::add(
                                &p::add(
                                    &p::add(
                                        &p::call_method(&__g(1)?, S::join, Args::from([plist.clone()]))?,
                                        &__k(68),
                                    )?,
                                    &p::strs::join(" ", &p::attr(&self_, S::commentlist)?)?,
                                )?,
                                &__k(69),
                            )?,
                            routeaddr.clone(),
                        ])]);
                    } else {
                        returnlist = Val::list(vec![Val::tuple([
                            p::call_method(&__g(1)?, S::join, Args::from([plist.clone()]))?,
                            routeaddr.clone(),
                        ])]);
                    }
                } else {
                    if p::truthy(&plist)? {
                        returnlist = Val::list(vec![Val::tuple([
                            p::call_method(&__g(1)?, S::join, Args::from([p::attr(&self_, S::commentlist)?]))?,
                            p::at(&plist, 0i64)?,
                        ])]);
                    } else {
                        if p::contains(
                            &p::attr(&self_, S::specials)?,
                            &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?,
                        )? {
                            let t62_ = self_.clone();
                            let t63_ = p::attr(&t62_, S::pos)?;
                            let t63_ = p::inplace(p::Op::Add, &t63_, 1i64)?;
                            p::set_attr(&t62_, S::pos, t63_)?;
                        }
                    }
                }
            }
        }
    }
    p::call_method(&self_, S::gotonext, Args::default())?;
    if (p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)?
        && p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ",")?)
    {
        let t64_ = self_.clone();
        let t65_ = p::attr(&t64_, S::pos)?;
        let t65_ = p::inplace(p::Op::Add, &t65_, 1i64)?;
        p::set_attr(&t64_, S::pos, t65_)?;
    }
    return Ok(returnlist.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getaddress_53__v(a: &mut [Val]) -> R {
    AddrlistClass_getaddress_53(std::mem::take(&mut a[0]))
}
static AddrlistClass_getaddress_53__D: p::FnDef = p::FnDef {
    name: "getaddress",
    qualname: "AddrlistClass.getaddress",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getrouteaddr_66(mut self_: Val) -> R {
    let mut expectroute = Val::Unbound;
    let mut adlist = Val::Unbound;
    if !p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "<")? {
        return Ok(Val::None);
    }
    expectroute = Val::Bool(false);
    let t67_ = self_.clone();
    let t68_ = p::attr(&t67_, S::pos)?;
    let t68_ = p::inplace(p::Op::Add, &t68_, 1i64)?;
    p::set_attr(&t67_, S::pos, t68_)?;
    p::call_method(&self_, S::gotonext, Args::default())?;
    adlist = __k(5);
    'l69_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::truthy(&expectroute)? {
            p::call_method(&self_, S::getdomain, Args::default())?;
            expectroute = Val::Bool(false);
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ">")? {
                let t70_ = self_.clone();
                let t71_ = p::attr(&t70_, S::pos)?;
                let t71_ = p::inplace(p::Op::Add, &t71_, 1i64)?;
                p::set_attr(&t70_, S::pos, t71_)?;
                break 'l69_;
            } else {
                if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "@")? {
                    let t72_ = self_.clone();
                    let t73_ = p::attr(&t72_, S::pos)?;
                    let t73_ = p::inplace(p::Op::Add, &t73_, 1i64)?;
                    p::set_attr(&t72_, S::pos, t73_)?;
                    expectroute = Val::Bool(true);
                } else {
                    if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ":")? {
                        let t74_ = self_.clone();
                        let t75_ = p::attr(&t74_, S::pos)?;
                        let t75_ = p::inplace(p::Op::Add, &t75_, 1i64)?;
                        p::set_attr(&t74_, S::pos, t75_)?;
                    } else {
                        adlist = p::call_method(&self_, S::getaddrspec, Args::default())?;
                        let t76_ = self_.clone();
                        let t77_ = p::attr(&t76_, S::pos)?;
                        let t77_ = p::inplace(p::Op::Add, &t77_, 1i64)?;
                        p::set_attr(&t76_, S::pos, t77_)?;
                        break 'l69_;
                    }
                }
            }
        }
        p::call_method(&self_, S::gotonext, Args::default())?;
    }
    return Ok(adlist.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getrouteaddr_66__v(a: &mut [Val]) -> R {
    AddrlistClass_getrouteaddr_66(std::mem::take(&mut a[0]))
}
static AddrlistClass_getrouteaddr_66__D: p::FnDef = p::FnDef {
    name: "getrouteaddr",
    qualname: "AddrlistClass.getrouteaddr",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getaddrspec_78(mut self_: Val) -> R {
    let mut aslist = Val::Unbound;
    let mut preserve_ws = Val::Unbound;
    let mut ws = Val::Unbound;
    let mut domain = Val::Unbound;
    aslist = Val::list(vec![]);
    p::call_method(&self_, S::gotonext, Args::default())?;
    'l79_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        preserve_ws = Val::Bool(true);
        if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ".")? {
            if (p::truthy(&aslist)?
                && !p::truthy(&p::call_method(&p::at(&aslist, (-1i64))?, S::strip, Args::default())?)?)
            {
                p::call_method(&aslist, S::pop, Args::default())?;
            }
            p::call_method(&aslist, S::append, Args::from([__k(56)]))?;
            let t80_ = self_.clone();
            let t81_ = p::attr(&t80_, S::pos)?;
            let t81_ = p::inplace(p::Op::Add, &t81_, 1i64)?;
            p::set_attr(&t80_, S::pos, t81_)?;
            preserve_ws = Val::Bool(false);
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "\"")? {
                p::call_method(
                    &aslist,
                    S::append,
                    Args::from([p::modulo(&__k(70), &quote(p::call_method(&self_, S::getquote, Args::default())?)?)?]),
                )?;
            } else {
                if p::contains(
                    &p::attr(&self_, S::atomends)?,
                    &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?,
                )? {
                    if (p::truthy(&aslist)?
                        && !p::truthy(&p::call_method(&p::at(&aslist, (-1i64))?, S::strip, Args::default())?)?)
                    {
                        p::call_method(&aslist, S::pop, Args::default())?;
                    }
                    break 'l79_;
                } else {
                    p::call_method(
                        &aslist,
                        S::append,
                        Args::from([p::call_method(&self_, S::getatom, Args::default())?]),
                    )?;
                }
            }
        }
        ws = p::call_method(&self_, S::gotonext, Args::default())?;
        if (p::truthy(&preserve_ws)? && p::truthy(&ws)?) {
            p::call_method(&aslist, S::append, Args::from([ws.clone()]))?;
        }
    }
    if (p::ge(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)?
        || !p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "@")?)
    {
        return Ok(p::call_method(&__g(2)?, S::join, Args::from([aslist.clone()]))?);
    }
    p::call_method(&aslist, S::append, Args::from([__k(71)]))?;
    let t82_ = self_.clone();
    let t83_ = p::attr(&t82_, S::pos)?;
    let t83_ = p::inplace(p::Op::Add, &t83_, 1i64)?;
    p::set_attr(&t82_, S::pos, t83_)?;
    p::call_method(&self_, S::gotonext, Args::default())?;
    domain = p::call_method(&self_, S::getdomain, Args::default())?;
    if !p::truthy(&domain)? {
        return Ok(__g(2)?);
    }
    return Ok(p::add(&p::call_method(&__g(2)?, S::join, Args::from([aslist.clone()]))?, &domain)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getaddrspec_78__v(a: &mut [Val]) -> R {
    AddrlistClass_getaddrspec_78(std::mem::take(&mut a[0]))
}
static AddrlistClass_getaddrspec_78__D: p::FnDef = p::FnDef {
    name: "getaddrspec",
    qualname: "AddrlistClass.getaddrspec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getdomain_84(mut self_: Val) -> R {
    let mut sdlist = Val::Unbound;
    sdlist = Val::list(vec![]);
    'l85_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::contains(&p::attr(&self_, S::LWS)?, &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)?
        {
            let t86_ = self_.clone();
            let t87_ = p::attr(&t86_, S::pos)?;
            let t87_ = p::inplace(p::Op::Add, &t87_, 1i64)?;
            p::set_attr(&t86_, S::pos, t87_)?;
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "(")? {
                p::call_method(
                    &p::attr(&self_, S::commentlist)?,
                    S::append,
                    Args::from([p::call_method(&self_, S::getcomment, Args::default())?]),
                )?;
            } else {
                if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "[")? {
                    p::call_method(
                        &sdlist,
                        S::append,
                        Args::from([p::call_method(&self_, S::getdomainliteral, Args::default())?]),
                    )?;
                } else {
                    if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, ".")? {
                        let t88_ = self_.clone();
                        let t89_ = p::attr(&t88_, S::pos)?;
                        let t89_ = p::inplace(p::Op::Add, &t89_, 1i64)?;
                        p::set_attr(&t88_, S::pos, t89_)?;
                        p::call_method(&sdlist, S::append, Args::from([__k(56)]))?;
                    } else {
                        if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "@")? {
                            return Ok(__g(2)?);
                        } else {
                            if p::contains(
                                &p::attr(&self_, S::atomends)?,
                                &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?,
                            )? {
                                break 'l85_;
                            } else {
                                p::call_method(
                                    &sdlist,
                                    S::append,
                                    Args::from([p::call_method(&self_, S::getatom, Args::default())?]),
                                )?;
                            }
                        }
                    }
                }
            }
        }
    }
    return Ok(p::call_method(&__g(2)?, S::join, Args::from([sdlist.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getdomain_84__v(a: &mut [Val]) -> R {
    AddrlistClass_getdomain_84(std::mem::take(&mut a[0]))
}
static AddrlistClass_getdomain_84__D: p::FnDef = p::FnDef {
    name: "getdomain",
    qualname: "AddrlistClass.getdomain",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getdelimited_90(
    mut self_: Val,
    mut beginchar: Val,
    mut endchars: Val,
    mut allowcomments: Val,
) -> R {
    let mut slist = Val::Unbound;
    let mut quote = Val::Unbound;
    if p::ne(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, &beginchar)? {
        return Ok(__k(5));
    }
    slist = Val::list(vec![__k(5)]);
    quote = Val::Bool(false);
    let t91_ = self_.clone();
    let t92_ = p::attr(&t91_, S::pos)?;
    let t92_ = p::inplace(p::Op::Add, &t92_, 1i64)?;
    p::set_attr(&t91_, S::pos, t92_)?;
    'l93_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::truthy(&quote)? {
            p::call_method(
                &slist,
                S::append,
                Args::from([p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?]),
            )?;
            quote = Val::Bool(false);
        } else {
            if p::contains(&endchars, &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)? {
                let t94_ = self_.clone();
                let t95_ = p::attr(&t94_, S::pos)?;
                let t95_ = p::inplace(p::Op::Add, &t95_, 1i64)?;
                p::set_attr(&t94_, S::pos, t95_)?;
                break 'l93_;
            } else {
                if (p::truthy(&allowcomments)?
                    && p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "(")?)
                {
                    p::call_method(
                        &slist,
                        S::append,
                        Args::from([p::call_method(&self_, S::getcomment, Args::default())?]),
                    )?;
                    continue 'l93_;
                } else {
                    if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "\\")? {
                        quote = Val::Bool(true);
                    } else {
                        p::call_method(
                            &slist,
                            S::append,
                            Args::from([p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?]),
                        )?;
                    }
                }
            }
        }
        let t96_ = self_.clone();
        let t97_ = p::attr(&t96_, S::pos)?;
        let t97_ = p::inplace(p::Op::Add, &t97_, 1i64)?;
        p::set_attr(&t96_, S::pos, t97_)?;
    }
    return Ok(p::call_method(&__g(2)?, S::join, Args::from([slist.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getdelimited_90__v(a: &mut [Val]) -> R {
    AddrlistClass_getdelimited_90(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static AddrlistClass_getdelimited_90__D: p::FnDef = p::FnDef {
    name: "getdelimited",
    qualname: "AddrlistClass.getdelimited",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::beginchar, p::Kind::Normal),
        (S::endchars, p::Kind::Normal),
        (S::allowcomments, p::Kind::Normal),
    ],
};
pub fn AddrlistClass_getquote_98(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::getdelimited, Args::from([__k(60), __k(72), Val::Bool(false)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getquote_98__v(a: &mut [Val]) -> R {
    AddrlistClass_getquote_98(std::mem::take(&mut a[0]))
}
static AddrlistClass_getquote_98__D: p::FnDef = p::FnDef {
    name: "getquote",
    qualname: "AddrlistClass.getquote",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getcomment_99(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::getdelimited, Args::from([__k(73), __k(74), Val::Bool(true)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getcomment_99__v(a: &mut [Val]) -> R {
    AddrlistClass_getcomment_99(std::mem::take(&mut a[0]))
}
static AddrlistClass_getcomment_99__D: p::FnDef = p::FnDef {
    name: "getcomment",
    qualname: "AddrlistClass.getcomment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getdomainliteral_100(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(77),
        &p::call_method(&self_, S::getdelimited, Args::from([__k(75), __k(76), Val::Bool(false)]))?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getdomainliteral_100__v(a: &mut [Val]) -> R {
    AddrlistClass_getdomainliteral_100(std::mem::take(&mut a[0]))
}
static AddrlistClass_getdomainliteral_100__D: p::FnDef = p::FnDef {
    name: "getdomainliteral",
    qualname: "AddrlistClass.getdomainliteral",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddrlistClass_getatom_101(mut self_: Val, mut atomends: Val) -> R {
    let mut atomlist = Val::Unbound;
    atomlist = Val::list(vec![__k(5)]);
    if atomends.is_none() {
        atomends = p::attr(&self_, S::atomends)?;
    }
    'l102_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::contains(&atomends, &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)? {
            break 'l102_;
        } else {
            p::call_method(
                &atomlist,
                S::append,
                Args::from([p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?]),
            )?;
        }
        let t103_ = self_.clone();
        let t104_ = p::attr(&t103_, S::pos)?;
        let t104_ = p::inplace(p::Op::Add, &t104_, 1i64)?;
        p::set_attr(&t103_, S::pos, t104_)?;
    }
    return Ok(p::call_method(&__g(2)?, S::join, Args::from([atomlist.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getatom_101__v(a: &mut [Val]) -> R {
    AddrlistClass_getatom_101(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddrlistClass_getatom_101__D: p::FnDef = p::FnDef {
    name: "getatom",
    qualname: "AddrlistClass.getatom",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::atomends, p::Kind::Normal)],
};
pub fn AddrlistClass_getphraselist_105(mut self_: Val) -> R {
    let mut plist = Val::Unbound;
    plist = Val::list(vec![]);
    'l106_: while p::lt(&p::attr(&self_, S::pos)?, p::len(&p::attr(&self_, S::field)?)?)? {
        if p::contains(&p::attr(&self_, S::FWS)?, &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?)?
        {
            let t107_ = self_.clone();
            let t108_ = p::attr(&t107_, S::pos)?;
            let t108_ = p::inplace(p::Op::Add, &t108_, 1i64)?;
            p::set_attr(&t107_, S::pos, t108_)?;
        } else {
            if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "\"")? {
                p::call_method(&plist, S::append, Args::from([p::call_method(&self_, S::getquote, Args::default())?]))?;
            } else {
                if p::eq_str(&p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?, "(")? {
                    p::call_method(
                        &p::attr(&self_, S::commentlist)?,
                        S::append,
                        Args::from([p::call_method(&self_, S::getcomment, Args::default())?]),
                    )?;
                } else {
                    if p::contains(
                        &p::attr(&self_, S::phraseends)?,
                        &p::getitem(&p::attr(&self_, S::field)?, &p::attr(&self_, S::pos)?)?,
                    )? {
                        break 'l106_;
                    } else {
                        p::call_method(
                            &plist,
                            S::append,
                            Args::from([p::call_method(
                                &self_,
                                S::getatom,
                                Args::from([p::attr(&self_, S::phraseends)?]),
                            )?]),
                        )?;
                    }
                }
            }
        }
    }
    return Ok(plist.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddrlistClass_getphraselist_105__v(a: &mut [Val]) -> R {
    AddrlistClass_getphraselist_105(std::mem::take(&mut a[0]))
}
static AddrlistClass_getphraselist_105__D: p::FnDef = p::FnDef {
    name: "getphraselist",
    qualname: "AddrlistClass.getphraselist",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddressList___init___109(mut self_: Val, mut field: Val) -> R {
    p::call_method(&__g(7)?, S::__init__, Args::from([self_.clone(), field.clone()]))?;
    if p::truthy(&field)? {
        let t110_ = p::call_method(&self_, S::getaddrlist, Args::default())?;
        p::set_attr(&self_, S::addresslist, t110_)?;
    } else {
        let t111_ = Val::list(vec![]);
        p::set_attr(&self_, S::addresslist, t111_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___init___109__v(a: &mut [Val]) -> R {
    AddressList___init___109(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___init___109__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "AddressList.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::field, p::Kind::Normal)],
};
pub fn AddressList___len___112(mut self_: Val) -> R {
    return Ok(Val::Int(p::len(&p::attr(&self_, S::addresslist)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___len___112__v(a: &mut [Val]) -> R {
    AddressList___len___112(std::mem::take(&mut a[0]))
}
static AddressList___len___112__D: p::FnDef = p::FnDef {
    name: "__len__",
    qualname: "AddressList.__len__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddressList___add___113(mut self_: Val, mut other: Val) -> R {
    let mut newaddr = Val::Unbound;
    let mut x = Val::Unbound;
    newaddr = p::call(&__g(8)?, Args::from([Val::None]))?;
    let t114_ = p::slice(&p::attr(&self_, S::addresslist)?, &Val::None, &Val::None, &Val::None)?;
    p::set_attr(&newaddr, S::addresslist, t114_)?;
    let mut it115_ = p::iter(&p::attr(&other, S::addresslist)?)?;
    'l117_: while let Some(t116_) = it115_.next()? {
        x = t116_;
        if !p::contains(&p::attr(&self_, S::addresslist)?, &x)? {
            p::call_method(&p::attr(&newaddr, S::addresslist)?, S::append, Args::from([x.clone()]))?;
        }
    }
    return Ok(newaddr.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___add___113__v(a: &mut [Val]) -> R {
    AddressList___add___113(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___add___113__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "AddressList.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn AddressList___iadd___118(mut self_: Val, mut other: Val) -> R {
    let mut x = Val::Unbound;
    let mut it119_ = p::iter(&p::attr(&other, S::addresslist)?)?;
    'l121_: while let Some(t120_) = it119_.next()? {
        x = t120_;
        if !p::contains(&p::attr(&self_, S::addresslist)?, &x)? {
            p::call_method(&p::attr(&self_, S::addresslist)?, S::append, Args::from([x.clone()]))?;
        }
    }
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___iadd___118__v(a: &mut [Val]) -> R {
    AddressList___iadd___118(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___iadd___118__D: p::FnDef = p::FnDef {
    name: "__iadd__",
    qualname: "AddressList.__iadd__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn AddressList___sub___122(mut self_: Val, mut other: Val) -> R {
    let mut newaddr = Val::Unbound;
    let mut x = Val::Unbound;
    newaddr = p::call(&__g(8)?, Args::from([Val::None]))?;
    let mut it123_ = p::iter(&p::attr(&self_, S::addresslist)?)?;
    'l125_: while let Some(t124_) = it123_.next()? {
        x = t124_;
        if !p::contains(&p::attr(&other, S::addresslist)?, &x)? {
            p::call_method(&p::attr(&newaddr, S::addresslist)?, S::append, Args::from([x.clone()]))?;
        }
    }
    return Ok(newaddr.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___sub___122__v(a: &mut [Val]) -> R {
    AddressList___sub___122(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___sub___122__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "AddressList.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn AddressList___isub___126(mut self_: Val, mut other: Val) -> R {
    let mut x = Val::Unbound;
    let mut it127_ = p::iter(&p::attr(&other, S::addresslist)?)?;
    'l129_: while let Some(t128_) = it127_.next()? {
        x = t128_;
        if p::contains(&p::attr(&self_, S::addresslist)?, &x)? {
            p::call_method(&p::attr(&self_, S::addresslist)?, S::remove, Args::from([x.clone()]))?;
        }
    }
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___isub___126__v(a: &mut [Val]) -> R {
    AddressList___isub___126(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___isub___126__D: p::FnDef = p::FnDef {
    name: "__isub__",
    qualname: "AddressList.__isub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn AddressList___getitem___130(mut self_: Val, mut index: Val) -> R {
    return Ok(p::getitem(&p::attr(&self_, S::addresslist)?, &index)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressList___getitem___130__v(a: &mut [Val]) -> R {
    AddressList___getitem___130(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static AddressList___getitem___130__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "AddressList.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::index, p::Kind::Normal)],
};
