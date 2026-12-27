//! `fractions`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "fractions";
fn __part0() -> R<()> {
    crate::decimal::__init()?;
    __set(0, crate::decimal::g__Decimal()?);
    crate::numbers::__init()?;
    __set(1, Val::list(vec![__k(0)]));
    __set(2, p::attr(&__k(1), S::modulus)?);
    __set(3, p::attr(&__k(1), S::inf)?);
    __set(
        4,
        p::call1(
            &p::functools::lru_cache(Args::default().with(S::maxsize, Val::Int(16384i64)))?,
            p::Func::plain(&_hash_algorithm_1__D, _hash_algorithm_1__v, vec![]),
        )?,
    );
    __set(5, p::re::compile(Args::from([__k(3), p::bitor(&__k(4), &__k(5))?]))?);
    __set(6, p::attr(&p::re::compile(Args::from([__k(7), p::bitor(&__k(8), &__k(4))?]))?, S::fullmatch)?);
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(9));
        ns.set(
            S::__new__,
            p::Func::plain(
                &Fraction___new___13__D,
                Fraction___new___13__v,
                vec![Val::Unbound, Val::Int(0i64), Val::None],
            ),
        );
        ns.set(
            S::from_float,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Fraction_from_float_28__D,
                Fraction_from_float_28__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::from_decimal,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Fraction_from_decimal_30__D,
                Fraction_from_decimal_30__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_from_coprime_ints,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Fraction__from_coprime_ints_32__D,
                Fraction__from_coprime_ints_32__v,
                vec![],
            )]))?,
        );
        ns.set(S::is_integer, p::Func::plain(&Fraction_is_integer_35__D, Fraction_is_integer_35__v, vec![]));
        ns.set(
            S::as_integer_ratio,
            p::Func::plain(&Fraction_as_integer_ratio_36__D, Fraction_as_integer_ratio_36__v, vec![]),
        );
        ns.set(
            S::limit_denominator,
            p::Func::plain(
                &Fraction_limit_denominator_37__D,
                Fraction_limit_denominator_37__v,
                vec![Val::Unbound, Val::Int(1000000i64)],
            ),
        );
        ns.set(
            S::numerator,
            p::functools::property(Args::from([p::Func::plain(
                &Fraction_numerator_51__D,
                Fraction_numerator_51__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::denominator,
            p::functools::property(Args::from([p::Func::plain(
                &Fraction_denominator_52__D,
                Fraction_denominator_52__v,
                vec![],
            )]))?,
        );
        ns.set(S::__repr__, p::Func::plain(&Fraction___repr___53__D, Fraction___repr___53__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&Fraction___str___54__D, Fraction___str___54__v, vec![]));
        ns.set(S::__format__, p::Func::plain(&Fraction___format___55__D, Fraction___format___55__v, vec![]));
        ns.set(
            S::_operator_fallbacks,
            p::Func::plain(&Fraction__operator_fallbacks_78__D, Fraction__operator_fallbacks_78__v, vec![]),
        );
        ns.set(S::_add, p::Func::plain(&Fraction__add_85__D, Fraction__add_85__v, vec![]));
        let t90_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_add)?, __k(54)]))?;
        let [t91_, t92_] = p::unpack::<2>(&t90_)?;
        ns.set(S::__add__, t91_);
        ns.set(S::__radd__, t92_);
        ns.set(S::_sub, p::Func::plain(&Fraction__sub_93__D, Fraction__sub_93__v, vec![]));
        let t98_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_sub)?, __k(55)]))?;
        let [t99_, t100_] = p::unpack::<2>(&t98_)?;
        ns.set(S::__sub__, t99_);
        ns.set(S::__rsub__, t100_);
        ns.set(S::_mul, p::Func::plain(&Fraction__mul_101__D, Fraction__mul_101__v, vec![]));
        let t106_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_mul)?, __k(56)]))?;
        let [t107_, t108_] = p::unpack::<2>(&t106_)?;
        ns.set(S::__mul__, t107_);
        ns.set(S::__rmul__, t108_);
        ns.set(S::_div, p::Func::plain(&Fraction__div_109__D, Fraction__div_109__v, vec![]));
        let t118_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_div)?, __k(57)]))?;
        let [t119_, t120_] = p::unpack::<2>(&t118_)?;
        ns.set(S::__truediv__, t119_);
        ns.set(S::__rtruediv__, t120_);
        ns.set(S::_floordiv, p::Func::plain(&Fraction__floordiv_121__D, Fraction__floordiv_121__v, vec![]));
        let t122_ = p::call(
            &p::bound_in(&ns, S::_operator_fallbacks)?,
            Args::from([p::bound_in(&ns, S::_floordiv)?, __k(58)]),
        )?;
        let [t123_, t124_] = p::unpack::<2>(&t122_)?;
        ns.set(S::__floordiv__, t123_);
        ns.set(S::__rfloordiv__, t124_);
        ns.set(S::_divmod, p::Func::plain(&Fraction__divmod_125__D, Fraction__divmod_125__v, vec![]));
        let t131_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_divmod)?, __k(6)]))?;
        let [t132_, t133_] = p::unpack::<2>(&t131_)?;
        ns.set(S::__divmod__, t132_);
        ns.set(S::__rdivmod__, t133_);
        ns.set(S::_mod, p::Func::plain(&Fraction__mod_134__D, Fraction__mod_134__v, vec![]));
        let t137_ =
            p::call(&p::bound_in(&ns, S::_operator_fallbacks)?, Args::from([p::bound_in(&ns, S::_mod)?, __k(59)]))?;
        let [t138_, t139_] = p::unpack::<2>(&t137_)?;
        ns.set(S::__mod__, t138_);
        ns.set(S::__rmod__, t139_);
        ns.set(S::__pow__, p::Func::plain(&Fraction___pow___140__D, Fraction___pow___140__v, vec![]));
        ns.set(S::__rpow__, p::Func::plain(&Fraction___rpow___141__D, Fraction___rpow___141__v, vec![]));
        ns.set(S::__pos__, p::Func::plain(&Fraction___pos___142__D, Fraction___pos___142__v, vec![]));
        ns.set(S::__neg__, p::Func::plain(&Fraction___neg___143__D, Fraction___neg___143__v, vec![]));
        ns.set(S::__abs__, p::Func::plain(&Fraction___abs___144__D, Fraction___abs___144__v, vec![]));
        ns.set(
            S::__int__,
            p::Func::plain(&Fraction___int___145__D, Fraction___int___145__v, vec![Val::Unbound, __k(60)]),
        );
        ns.set(S::__trunc__, p::Func::plain(&Fraction___trunc___146__D, Fraction___trunc___146__v, vec![]));
        ns.set(S::__floor__, p::Func::plain(&Fraction___floor___147__D, Fraction___floor___147__v, vec![]));
        ns.set(S::__ceil__, p::Func::plain(&Fraction___ceil___148__D, Fraction___ceil___148__v, vec![]));
        ns.set(
            S::__round__,
            p::Func::plain(&Fraction___round___149__D, Fraction___round___149__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::__hash__, p::Func::plain(&Fraction___hash___153__D, Fraction___hash___153__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Fraction___eq___154__D, Fraction___eq___154__v, vec![]));
        ns.set(S::_richcmp, p::Func::plain(&Fraction__richcmp_157__D, Fraction__richcmp_157__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&Fraction___lt___158__D, Fraction___lt___158__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&Fraction___gt___159__D, Fraction___gt___159__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&Fraction___le___160__D, Fraction___le___160__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&Fraction___ge___161__D, Fraction___ge___161__v, vec![]));
        ns.set(S::__bool__, p::Func::plain(&Fraction___bool___162__D, Fraction___bool___162__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&Fraction___reduce___163__D, Fraction___reduce___163__v, vec![]));
        ns.set(S::__copy__, p::Func::plain(&Fraction___copy___164__D, Fraction___copy___164__v, vec![]));
        ns.set(S::__deepcopy__, p::Func::plain(&Fraction___deepcopy___165__D, Fraction___deepcopy___165__v, vec![]));
        let made = p::build_class("Fraction", "Fraction", __NAME, vec![crate::numbers::g__Rational()?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1])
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
pub fn g__Decimal() -> R {
    __g(0)
}
pub fn g____all__() -> R {
    __g(1)
}
pub fn g___PyHASH_MODULUS() -> R {
    __g(2)
}
pub fn g___PyHASH_INF() -> R {
    __g(3)
}
pub fn g___hash_algorithm() -> R {
    __g(4)
}
pub fn g___RATIONAL_FORMAT() -> R {
    __g(5)
}
pub fn g___FLOAT_FORMAT_SPECIFICATION_MATCHER() -> R {
    __g(6)
}
pub fn g__Fraction() -> R {
    __g(7)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "functools" => p::functools::module(),
        "math" => p::math::module(),
        "numbers" => crate::numbers::module(),
        "operator" => p::functools::operator::module(),
        "re" => p::re::module(),
        "sys" => p::os::sys::module(),
        "_round_to_exponent" => _round_to_exponent__f(),
        "_round_to_figures" => _round_to_figures__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(10); static __K: p::Globals = p::Globals::new(65); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Fraction"),
    || p::native_attr(&p::os::sys::module(), S::hash_info),
    || p::builtins::function(S::pow).unwrap_or_default(),
    || {
        Val::str(
            "\n    \\A\\s*                                  # optional whitespace at the start,\n    (?P<sign>[-+]?)                        # an optional sign, then\n    (?=\\d|\\.\\d)                            # lookahead for digit or .digit\n    (?P<num>\\d*|\\d+(_\\d+)*)                # numerator (possibly empty)\n    (?:                                    # followed by\n       (?:\\s*/\\s*(?P<denom>\\d+(_\\d+)*))?   # an optional denominator\n    |                                      # or\n       (?:\\.(?P<decimal>\\d*|\\d+(_\\d+)*))?  # an optional fractional part\n       (?:E(?P<exp>[-+]?\\d+(_\\d+)*))?      # and optional exponent\n    )\n    \\s*\\Z                                  # and optional whitespace to finish\n",
        )
    },
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || p::native_attr(&p::re::module(), S::IGNORECASE),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || {
        Val::str(
            "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    (?P<no_neg_zero>z)?\n    (?P<alt>\\#)?\n    # A '0' that's *not* followed by another digit is parsed as a minimum width\n    # rather than a zeropad flag.\n    (?P<zeropad>0(?=[0-9]))?\n    (?P<minimumwidth>0|[1-9][0-9]*)?\n    (?P<thousands_sep>[,_])?\n    (?:\\.(?P<precision>0|[1-9][0-9]*))?\n    (?P<presentation_type>[eEfFgG%])\n",
        )
    },
    || p::native_attr(&p::re::module(), S::DOTALL),
    || Val::tuple([Val::str("_numerator"), Val::str("_denominator")]),
    || p::tval(T::Int),
    || p::tval(T::Float),
    || Val::str("Invalid literal for Fraction: %r"),
    || Val::str("num"),
    || Val::str("0"),
    || Val::str("denom"),
    || Val::str("decimal"),
    || Val::str("_"),
    || Val::str(""),
    || Val::str("exp"),
    || Val::str("sign"),
    || Val::str("argument should be a string or a Rational instance"),
    || Val::str("both arguments should be Rational instances"),
    || Val::str("Fraction(%s, 0)"),
    || Val::str("%s.from_float() only takes floats, not %r (%s)"),
    || p::tval(T::ClassMethod),
    || Val::str("%s.from_decimal() only takes Decimals, not %r (%s)"),
    || Val::str("max_denominator should be at least 1"),
    || p::tval(T::Property),
    || Val::str("%s(%s, %s)"),
    || Val::str("%s/%s"),
    || Val::str("align"),
    || Val::str("zeropad"),
    || Val::str("fill"),
    || Val::str(" "),
    || Val::str(">"),
    || Val::str("no_neg_zero"),
    || Val::str("alt"),
    || Val::str("minimumwidth"),
    || Val::str("thousands_sep"),
    || Val::str("precision"),
    || Val::str("6"),
    || Val::str("presentation_type"),
    || Val::str("gG"),
    || Val::str("EFG"),
    || Val::str("E"),
    || Val::str("e"),
    || Val::str("fF%"),
    || Val::str("eE"),
    || Val::str("%"),
    || Val::str("-"),
    || Val::str("."),
    || Val::str("__"),
    || Val::str("__r"),
    || p::native_attr(&p::functools::operator::module(), S::add),
    || p::native_attr(&p::functools::operator::module(), S::sub),
    || p::native_attr(&p::functools::operator::module(), S::mul),
    || p::native_attr(&p::functools::operator::module(), S::truediv),
    || p::native_attr(&p::functools::operator::module(), S::floordiv),
    || p::native_attr(&p::functools::operator::module(), S::r#mod),
    || p::native_attr(&p::functools::operator::module(), S::index),
    || p::native_attr(&p::functools::operator::module(), S::lt),
    || p::native_attr(&p::functools::operator::module(), S::gt),
    || p::native_attr(&p::functools::operator::module(), S::le),
    || p::native_attr(&p::functools::operator::module(), S::ge),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "Decimal",
    "__all__",
    "_PyHASH_MODULUS",
    "_PyHASH_INF",
    "_hash_algorithm",
    "_RATIONAL_FORMAT",
    "_FLOAT_FORMAT_SPECIFICATION_MATCHER",
    "Fraction",
    "_round_to_exponent",
    "_round_to_figures",
];
pub fn _hash_algorithm_1(mut numerator: Val, mut denominator: Val) -> R {
    let mut dinv = Val::Unbound;
    let mut hash_ = Val::Unbound;
    let mut result = Val::Unbound;
    let r3_: R<()> = 'try2_: {
        dinv = p::t!('try2_, p::call(&__k(2), Args::from([denominator.clone(), Val::Int((-1i64)), p::t!('try2_, __g(2))])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r3_ {
        Ok(()) => {
            hash_ = Val::Int(p::hash_of(&p::mul(p::hash_of(&p::builtins::abs(&numerator)?)?, &dinv)?)?);
        }
        Err(e4_) => {
            if e4_.is(T::ValueError) {
                hash_ = __g(3)?;
            } else {
                return Err(e4_);
            }
        }
    }
    result = (if p::ge(&numerator, 0i64)? { hash_.clone() } else { p::neg(&hash_)? });
    return Ok((if p::eq(&result, (-1i64))? { Val::Int((-2i64)) } else { result.clone() }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _hash_algorithm_1__v(a: &mut [Val]) -> R {
    _hash_algorithm_1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _hash_algorithm_1__D: p::FnDef = p::FnDef {
    name: "_hash_algorithm",
    qualname: "_hash_algorithm",
    module: __NAME,
    params: &[(S::numerator, p::Kind::Normal), (S::denominator, p::Kind::Normal)],
};
pub fn _round_to_exponent(mut n: Val, mut d: Val, mut exponent: Val, mut no_neg_zero: Val) -> R {
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let mut sign = Val::Unbound;
    if p::ge(&exponent, 0i64)? {
        p::augment(p::Op::Mul, p::pow(10i64, &exponent)?, &mut d)?;
    } else {
        p::augment(p::Op::Mul, p::pow(10i64, &p::neg(&exponent)?)?, &mut n)?;
    }
    let t5_ = p::call(&__k(6), Args::from([p::add(&n, &p::shr(&d, 1i64)?)?, d.clone()]))?;
    let [t6_, t7_] = p::unpack::<2>(&t5_)?;
    q = t6_;
    r = t7_;
    if (p::eq(&r, 0i64)? && p::eq(&p::bitand(&d, 1i64)?, 0i64)?) {
        p::augment(p::Op::And, Val::Int((-2i64)), &mut q)?;
    }
    sign = (if p::truthy(&no_neg_zero)? { p::lt_v(&q, 0i64)? } else { p::lt_v(&n, 0i64)? });
    return Ok(Val::tuple([sign.clone(), p::builtins::abs(&q)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _round_to_exponent__v(a: &mut [Val]) -> R {
    _round_to_exponent(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _round_to_exponent__D: p::FnDef = p::FnDef {
    name: "_round_to_exponent",
    qualname: "_round_to_exponent",
    module: __NAME,
    params: &[
        (S::n, p::Kind::Normal),
        (S::d, p::Kind::Normal),
        (S::exponent, p::Kind::Normal),
        (S::no_neg_zero, p::Kind::Normal),
    ],
};
pub fn _round_to_exponent__f() -> Val {
    p::cached(&__G, 8, || {
        p::Func::plain(
            &_round_to_exponent__D,
            _round_to_exponent__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn _round_to_figures(mut n: Val, mut d: Val, mut figures: Val) -> R {
    let mut str_n = Val::Unbound;
    let mut str_d = Val::Unbound;
    let mut m = Val::Unbound;
    let mut exponent = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut significand = Val::Unbound;
    if p::eq(&n, 0i64)? {
        return Ok(Val::tuple([Val::Bool(false), Val::Int(0i64), p::sub(1i64, &figures)?]));
    }
    let t8_ = Val::Str(p::str(&p::builtins::abs(&n)?)?);
    let t9_ = Val::Str(p::str(&d)?);
    str_n = t8_;
    str_d = t9_;
    m = p::add(&p::sub(p::len(&str_n)?, p::len(&str_d)?)?, &p::le_v(&str_d, &str_n)?)?;
    exponent = p::sub(&m, &figures)?;
    let t10_ = _round_to_exponent(n.clone(), d.clone(), exponent.clone(), Val::Bool(false))?;
    let [t11_, t12_] = p::unpack::<2>(&t10_)?;
    sign = t11_;
    significand = t12_;
    if p::eq(p::len(&Val::Str(p::str(&significand)?))?, &p::add(&figures, 1i64)?)? {
        p::augment(p::Op::FloorDiv, Val::Int(10i64), &mut significand)?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut exponent)?;
    }
    return Ok(Val::tuple([sign.clone(), significand.clone(), exponent.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _round_to_figures__v(a: &mut [Val]) -> R {
    _round_to_figures(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _round_to_figures__D: p::FnDef = p::FnDef {
    name: "_round_to_figures",
    qualname: "_round_to_figures",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal), (S::d, p::Kind::Normal), (S::figures, p::Kind::Normal)],
};
pub fn _round_to_figures__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&_round_to_figures__D, _round_to_figures__v, vec![]))
}
pub fn Fraction___new___13(mut cls: Val, mut numerator: Val, mut denominator: Val) -> R {
    let mut self_ = Val::Unbound;
    let mut m = Val::Unbound;
    let mut denom = Val::Unbound;
    let mut decimal = Val::Unbound;
    let mut scale = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut g = Val::Unbound;
    self_ = p::super_call(&__g(7)?, &cls, S::__new__, Args::from([cls.clone()]))?;
    if denominator.is_none() {
        if p::same(&Val::Class(p::class_of(&numerator)), &__k(10)) {
            let t14_ = numerator.clone();
            p::set_attr(&self_, S::_numerator, t14_)?;
            let t15_ = Val::Int(1i64);
            p::set_attr(&self_, S::_denominator, t15_)?;
            return Ok(self_.clone());
        } else {
            if p::isinstance(&numerator, &crate::numbers::g__Rational()?)? {
                let t16_ = p::attr(&numerator, S::numerator)?;
                p::set_attr(&self_, S::_numerator, t16_)?;
                let t17_ = p::attr(&numerator, S::denominator)?;
                p::set_attr(&self_, S::_denominator, t17_)?;
                return Ok(self_.clone());
            } else {
                if p::isinstance(&numerator, &Val::tuple([__k(11), crate::decimal::g__Decimal()?]))? {
                    let t18_ = p::call_method(&numerator, S::as_integer_ratio, Args::default())?;
                    let [t19_, t20_] = p::unpack::<2>(&t18_)?;
                    p::set_attr(&self_, S::_numerator, t19_)?;
                    p::set_attr(&self_, S::_denominator, t20_)?;
                    return Ok(self_.clone());
                } else {
                    if p::is_a(&numerator, T::Str) {
                        m = p::call_method(&__g(5)?, S::r#match, Args::from([numerator.clone()]))?;
                        if m.is_none() {
                            {
                                let e = p::raised(p::construct(
                                    T::ValueError,
                                    Args::from([p::modulo(&__k(12), &numerator)?]),
                                )?);
                                return Err(e);
                            }
                        }
                        numerator = p::builtins::to_int(&{
                            let t21_ = p::call_method(&m, S::group, Args::from([__k(13)]))?;
                            if !p::truthy(&t21_)? { __k(14) } else { t21_ }
                        })?;
                        denom = p::call_method(&m, S::group, Args::from([__k(15)]))?;
                        if p::truthy(&denom)? {
                            denominator = p::builtins::to_int(&denom)?;
                        } else {
                            denominator = Val::Int(1i64);
                            decimal = p::call_method(&m, S::group, Args::from([__k(16)]))?;
                            if p::truthy(&decimal)? {
                                decimal = p::call_method(&decimal, S::replace, Args::from([__k(17), __k(18)]))?;
                                scale = p::pow(10i64, p::len(&decimal)?)?;
                                numerator = p::add(&p::mul(&numerator, &scale)?, &p::builtins::to_int(&decimal)?)?;
                                p::augment(p::Op::Mul, scale.clone(), &mut denominator)?;
                            }
                            exp = p::call_method(&m, S::group, Args::from([__k(19)]))?;
                            if p::truthy(&exp)? {
                                exp = p::builtins::to_int(&exp)?;
                                if p::ge(&exp, 0i64)? {
                                    p::augment(p::Op::Mul, p::pow(10i64, &exp)?, &mut numerator)?;
                                } else {
                                    p::augment(p::Op::Mul, p::pow(10i64, &p::neg(&exp)?)?, &mut denominator)?;
                                }
                            }
                        }
                        if p::eq_str(&p::call_method(&m, S::group, Args::from([__k(20)]))?, "-")? {
                            numerator = p::neg(&numerator)?;
                        }
                    } else {
                        {
                            let e = p::raised(p::construct(T::TypeError, Args::from([__k(21)]))?);
                            return Err(e);
                        }
                    }
                }
            }
        }
    } else {
        if ({
            let t22_ = Val::Class(p::class_of(&numerator));
            let t23_ = __k(10);
            if !p::same(&t22_, &t23_) { false } else { p::same(&t23_, &Val::Class(p::class_of(&denominator))) }
        }) {
        } else {
            if (p::isinstance(&numerator, &crate::numbers::g__Rational()?)?
                && p::isinstance(&denominator, &crate::numbers::g__Rational()?)?)
            {
                let t24_ = p::mul(&p::attr(&numerator, S::numerator)?, &p::attr(&denominator, S::denominator)?)?;
                let t25_ = p::mul(&p::attr(&denominator, S::numerator)?, &p::attr(&numerator, S::denominator)?)?;
                numerator = t24_;
                denominator = t25_;
            } else {
                {
                    let e = p::raised(p::construct(T::TypeError, Args::from([__k(22)]))?);
                    return Err(e);
                }
            }
        }
    }
    if p::eq(&denominator, 0i64)? {
        {
            let e = p::raised(p::construct(T::ZeroDivisionError, Args::from([p::modulo(&__k(23), &numerator)?]))?);
            return Err(e);
        }
    }
    g = p::math::gcd(Args::from([numerator.clone(), denominator.clone()]))?;
    if p::lt(&denominator, 0i64)? {
        g = p::neg(&g)?;
    }
    p::augment(p::Op::FloorDiv, g.clone(), &mut numerator)?;
    p::augment(p::Op::FloorDiv, g.clone(), &mut denominator)?;
    let t26_ = numerator.clone();
    p::set_attr(&self_, S::_numerator, t26_)?;
    let t27_ = denominator.clone();
    p::set_attr(&self_, S::_denominator, t27_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___new___13__v(a: &mut [Val]) -> R {
    Fraction___new___13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Fraction___new___13__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "Fraction.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::numerator, p::Kind::Normal), (S::denominator, p::Kind::Normal)],
};
pub fn Fraction_from_float_28(mut cls: Val, mut f: Val) -> R {
    if p::isinstance(&f, &crate::numbers::g__Integral()?)? {
        return Ok(p::call(&cls, Args::from([f.clone()]))?);
    } else {
        if !p::is_a(&f, T::Float) {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::modulo(
                        &__k(24),
                        &Val::tuple([
                            p::attr(&cls, S::__name__)?,
                            f.clone(),
                            p::attr(&Val::Class(p::class_of(&f)), S::__name__)?,
                        ]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    return Ok(p::call_method(&cls, S::_from_coprime_ints, {
        let mut a29_ = Args::default();
        a29_.extend(&p::call_method(&f, S::as_integer_ratio, Args::default())?)?;
        a29_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_from_float_28__v(a: &mut [Val]) -> R {
    Fraction_from_float_28(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction_from_float_28__D: p::FnDef = p::FnDef {
    name: "from_float",
    qualname: "Fraction.from_float",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn Fraction_from_decimal_30(mut cls: Val, mut dec: Val) -> R {
    crate::decimal::__init()?;
    if p::isinstance(&dec, &crate::numbers::g__Integral()?)? {
        dec = p::call(&crate::decimal::g__Decimal()?, Args::from([p::builtins::to_int(&dec)?]))?;
    } else {
        if !p::isinstance(&dec, &crate::decimal::g__Decimal()?)? {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::modulo(
                        &__k(26),
                        &Val::tuple([
                            p::attr(&cls, S::__name__)?,
                            dec.clone(),
                            p::attr(&Val::Class(p::class_of(&dec)), S::__name__)?,
                        ]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    return Ok(p::call_method(&cls, S::_from_coprime_ints, {
        let mut a31_ = Args::default();
        a31_.extend(&p::call_method(&dec, S::as_integer_ratio, Args::default())?)?;
        a31_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_from_decimal_30__v(a: &mut [Val]) -> R {
    Fraction_from_decimal_30(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction_from_decimal_30__D: p::FnDef = p::FnDef {
    name: "from_decimal",
    qualname: "Fraction.from_decimal",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::dec, p::Kind::Normal)],
};
pub fn Fraction__from_coprime_ints_32(mut cls: Val, mut numerator: Val, mut denominator: Val) -> R {
    let mut obj = Val::Unbound;
    obj = p::super_call(&__g(7)?, &cls, S::__new__, Args::from([cls.clone()]))?;
    let t33_ = numerator.clone();
    p::set_attr(&obj, S::_numerator, t33_)?;
    let t34_ = denominator.clone();
    p::set_attr(&obj, S::_denominator, t34_)?;
    return Ok(obj.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__from_coprime_ints_32__v(a: &mut [Val]) -> R {
    Fraction__from_coprime_ints_32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Fraction__from_coprime_ints_32__D: p::FnDef = p::FnDef {
    name: "_from_coprime_ints",
    qualname: "Fraction._from_coprime_ints",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::PositionalOnly),
        (S::numerator, p::Kind::PositionalOnly),
        (S::denominator, p::Kind::PositionalOnly),
    ],
};
pub fn Fraction_is_integer_35(mut self_: Val) -> R {
    return Ok(p::eq_v(&p::attr(&self_, S::_denominator)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_is_integer_35__v(a: &mut [Val]) -> R {
    Fraction_is_integer_35(std::mem::take(&mut a[0]))
}
static Fraction_is_integer_35__D: p::FnDef = p::FnDef {
    name: "is_integer",
    qualname: "Fraction.is_integer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction_as_integer_ratio_36(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_as_integer_ratio_36__v(a: &mut [Val]) -> R {
    Fraction_as_integer_ratio_36(std::mem::take(&mut a[0]))
}
static Fraction_as_integer_ratio_36__D: p::FnDef = p::FnDef {
    name: "as_integer_ratio",
    qualname: "Fraction.as_integer_ratio",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction_limit_denominator_37(mut self_: Val, mut max_denominator: Val) -> R {
    let mut p0 = Val::Unbound;
    let mut q0 = Val::Unbound;
    let mut p1 = Val::Unbound;
    let mut q1 = Val::Unbound;
    let mut n = Val::Unbound;
    let mut d = Val::Unbound;
    let mut a = Val::Unbound;
    let mut q2 = Val::Unbound;
    let mut k = Val::Unbound;
    if p::lt(&max_denominator, 1i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(27)]))?);
            return Err(e);
        }
    }
    if p::le(&p::attr(&self_, S::_denominator)?, &max_denominator)? {
        return Ok(p::call(&__g(7)?, Args::from([self_.clone()]))?);
    }
    let t38_ = Val::Int(0i64);
    let t39_ = Val::Int(1i64);
    let t40_ = Val::Int(1i64);
    let t41_ = Val::Int(0i64);
    p0 = t38_;
    q0 = t39_;
    p1 = t40_;
    q1 = t41_;
    let t42_ = p::attr(&self_, S::_numerator)?;
    let t43_ = p::attr(&self_, S::_denominator)?;
    n = t42_;
    d = t43_;
    'l44_: loop {
        a = p::floordiv(&n, &d)?;
        q2 = p::add(&q0, &p::mul(&a, &q1)?)?;
        if p::gt(&q2, &max_denominator)? {
            break 'l44_;
        }
        let t45_ = p1.clone();
        let t46_ = q1.clone();
        let t47_ = p::add(&p0, &p::mul(&a, &p1)?)?;
        let t48_ = q2.clone();
        p0 = t45_;
        q0 = t46_;
        p1 = t47_;
        q1 = t48_;
        let t49_ = d.clone();
        let t50_ = p::sub(&n, &p::mul(&a, &d)?)?;
        n = t49_;
        d = t50_;
    }
    k = p::floordiv(&p::sub(&max_denominator, &q0)?, &q1)?;
    if p::le(&p::mul(&p::mul(2i64, &d)?, &p::add(&q0, &p::mul(&k, &q1)?)?)?, &p::attr(&self_, S::_denominator)?)? {
        return Ok(p::call_method(&__g(7)?, S::_from_coprime_ints, Args::from([p1.clone(), q1.clone()]))?);
    } else {
        return Ok(p::call_method(
            &__g(7)?,
            S::_from_coprime_ints,
            Args::from([p::add(&p0, &p::mul(&k, &p1)?)?, p::add(&q0, &p::mul(&k, &q1)?)?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_limit_denominator_37__v(a: &mut [Val]) -> R {
    Fraction_limit_denominator_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction_limit_denominator_37__D: p::FnDef = p::FnDef {
    name: "limit_denominator",
    qualname: "Fraction.limit_denominator",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::max_denominator, p::Kind::Normal)],
};
pub fn Fraction_numerator_51(mut a: Val) -> R {
    return Ok(p::attr(&a, S::_numerator)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_numerator_51__v(a: &mut [Val]) -> R {
    Fraction_numerator_51(std::mem::take(&mut a[0]))
}
static Fraction_numerator_51__D: p::FnDef =
    p::FnDef { name: "numerator", qualname: "Fraction.numerator", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction_denominator_52(mut a: Val) -> R {
    return Ok(p::attr(&a, S::_denominator)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction_denominator_52__v(a: &mut [Val]) -> R {
    Fraction_denominator_52(std::mem::take(&mut a[0]))
}
static Fraction_denominator_52__D: p::FnDef = p::FnDef {
    name: "denominator",
    qualname: "Fraction.denominator",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal)],
};
pub fn Fraction___repr___53(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(29),
        &Val::tuple([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&self_, S::_numerator)?,
            p::attr(&self_, S::_denominator)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___repr___53__v(a: &mut [Val]) -> R {
    Fraction___repr___53(std::mem::take(&mut a[0]))
}
static Fraction___repr___53__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "Fraction.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction___str___54(mut self_: Val) -> R {
    if p::eq(&p::attr(&self_, S::_denominator)?, 1i64)? {
        return Ok(Val::Str(p::str(&p::attr(&self_, S::_numerator)?)?));
    } else {
        return Ok(p::modulo(
            &__k(30),
            &Val::tuple([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___str___54__v(a: &mut [Val]) -> R {
    Fraction___str___54(std::mem::take(&mut a[0]))
}
static Fraction___str___54__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Fraction.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Fraction___format___55(mut self_: Val, mut format_spec: Val) -> R {
    let mut r#match = Val::Unbound;
    let mut fill = Val::Unbound;
    let mut align = Val::Unbound;
    let mut pos_sign = Val::Unbound;
    let mut no_neg_zero = Val::Unbound;
    let mut alternate_form = Val::Unbound;
    let mut zeropad = Val::Unbound;
    let mut minimumwidth = Val::Unbound;
    let mut thousands_sep = Val::Unbound;
    let mut precision = Val::Unbound;
    let mut presentation_type = Val::Unbound;
    let mut trim_zeros = Val::Unbound;
    let mut trim_point = Val::Unbound;
    let mut exponent_indicator = Val::Unbound;
    let mut exponent = Val::Unbound;
    let mut negative = Val::Unbound;
    let mut significand = Val::Unbound;
    let mut scientific = Val::Unbound;
    let mut point_pos = Val::Unbound;
    let mut figures = Val::Unbound;
    let mut suffix = Val::Unbound;
    let mut digits = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut leading = Val::Unbound;
    let mut frac_part = Val::Unbound;
    let mut separator = Val::Unbound;
    let mut trailing = Val::Unbound;
    let mut min_leading = Val::Unbound;
    let mut first_pos = Val::Unbound;
    let mut body = Val::Unbound;
    let mut padding = Val::Unbound;
    let mut half = Val::Unbound;
    if !p::truthy(&format_spec)? {
        return Ok(Val::Str(p::str(&self_)?));
    }
    r#match = p::call(&__g(6)?, Args::from([format_spec.clone()]))?;
    if r#match.is_none() {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s56_ = String::new();
                    s56_.push_str("Invalid format specifier ");
                    p::piece(&mut s56_, &format_spec, 'r', "")?;
                    s56_.push_str(" for object of type ");
                    p::piece(&mut s56_, &p::attr(&Val::Class(p::class_of(&self_)), S::__name__)?, 'r', "")?;
                    Val::str(s56_)
                }]),
            )?);
            return Err(e);
        }
    } else {
        if (!p::getitem(&r#match, &__k(31))?.is_none() && !p::getitem(&r#match, &__k(32))?.is_none()) {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([{
                        let mut s57_ = String::new();
                        s57_.push_str("Invalid format specifier ");
                        p::piece(&mut s57_, &format_spec, 'r', "")?;
                        s57_.push_str(" for object of type ");
                        p::piece(&mut s57_, &p::attr(&Val::Class(p::class_of(&self_)), S::__name__)?, 'r', "")?;
                        s57_.push_str("; can't use explicit alignment when zero-padding");
                        Val::str(s57_)
                    }]),
                )?);
                return Err(e);
            }
        }
    }
    fill = {
        let t58_ = p::getitem(&r#match, &__k(33))?;
        if !p::truthy(&t58_)? { __k(34) } else { t58_ }
    };
    align = {
        let t59_ = p::getitem(&r#match, &__k(31))?;
        if !p::truthy(&t59_)? { __k(35) } else { t59_ }
    };
    pos_sign =
        (if p::eq_str(&p::getitem(&r#match, &__k(20))?, "-")? { __k(18) } else { p::getitem(&r#match, &__k(20))? });
    no_neg_zero = Val::Bool(p::truthy(&p::getitem(&r#match, &__k(36))?)?);
    alternate_form = Val::Bool(p::truthy(&p::getitem(&r#match, &__k(37))?)?);
    zeropad = Val::Bool(p::truthy(&p::getitem(&r#match, &__k(32))?)?);
    minimumwidth = p::builtins::to_int(&{
        let t60_ = p::getitem(&r#match, &__k(38))?;
        if !p::truthy(&t60_)? { __k(14) } else { t60_ }
    })?;
    thousands_sep = p::getitem(&r#match, &__k(39))?;
    precision = p::builtins::to_int(&{
        let t61_ = p::getitem(&r#match, &__k(40))?;
        if !p::truthy(&t61_)? { __k(41) } else { t61_ }
    })?;
    presentation_type = p::getitem(&r#match, &__k(42))?;
    trim_zeros = Val::Bool((p::contains(&__k(43), &presentation_type)? && !p::truthy(&alternate_form)?));
    trim_point = Val::Bool(!p::truthy(&alternate_form)?);
    exponent_indicator = (if p::contains(&__k(44), &presentation_type)? { __k(45) } else { __k(46) });
    if p::contains(&__k(47), &presentation_type)? {
        exponent = p::neg(&precision)?;
        if p::eq_str(&presentation_type, "%")? {
            p::augment(p::Op::Sub, Val::Int(2i64), &mut exponent)?;
        }
        let t62_ = _round_to_exponent(
            p::attr(&self_, S::_numerator)?,
            p::attr(&self_, S::_denominator)?,
            exponent.clone(),
            no_neg_zero.clone(),
        )?;
        let [t63_, t64_] = p::unpack::<2>(&t62_)?;
        negative = t63_;
        significand = t64_;
        scientific = Val::Bool(false);
        point_pos = precision.clone();
    } else {
        figures = (if p::contains(&__k(43), &presentation_type)? {
            p::builtins::max2(precision.clone(), Val::Int(1i64))?
        } else {
            p::add(&precision, 1i64)?
        });
        let t65_ =
            _round_to_figures(p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?, figures.clone())?;
        let [t66_, t67_, t68_] = p::unpack::<3>(&t65_)?;
        negative = t66_;
        significand = t67_;
        exponent = t68_;
        scientific = (if !p::contains(&__k(48), &presentation_type)? {
            {
                let t69_ = p::gt_v(&exponent, 0i64)?;
                if !p::truthy(&t69_)? { p::le_v(&p::add(&exponent, &figures)?, (-4i64))? } else { t69_ }
            }
        } else {
            Val::Bool(true)
        });
        point_pos = (if p::truthy(&scientific)? { p::sub(&figures, 1i64)? } else { p::neg(&exponent)? });
    }
    if p::eq_str(&presentation_type, "%")? {
        suffix = __k(49);
    } else {
        if p::truthy(&scientific)? {
            suffix = {
                let mut s71_ = String::new();
                p::piece(&mut s71_, &exponent_indicator, ' ', "")?;
                p::piece(&mut s71_, &p::add(&exponent, &point_pos)?, ' ', "+03d")?;
                Val::str(s71_)
            };
        } else {
            suffix = __k(18);
        }
    }
    digits = {
        let mut s72_ = String::new();
        let t74_ = significand.clone();
        let mut s73_ = String::new();
        s73_.push_str("0");
        p::piece(&mut s73_, &p::add(&point_pos, 1i64)?, ' ', "")?;
        s73_.push_str("d");
        p::piece(&mut s72_, &t74_, ' ', &s73_)?;
        Val::str(s72_)
    };
    sign = (if p::truthy(&negative)? { __k(50) } else { pos_sign.clone() });
    leading = p::slice(&digits, &Val::None, &p::sub(p::len(&digits)?, &point_pos)?, &Val::None)?;
    frac_part = p::slice(&digits, &p::sub(p::len(&digits)?, &point_pos)?, &Val::None, &Val::None)?;
    if p::truthy(&trim_zeros)? {
        frac_part = p::call_method(&frac_part, S::rstrip, Args::from([__k(14)]))?;
    }
    separator = (if (p::truthy(&trim_point)? && !p::truthy(&frac_part)?) { __k(18) } else { __k(51) });
    trailing = p::add(&p::add(&separator, &frac_part)?, &suffix)?;
    if p::truthy(&zeropad)? {
        min_leading = p::sub(&p::sub(&minimumwidth, p::len(&sign)?)?, p::len(&trailing)?)?;
        leading = p::call_method(
            &leading,
            S::zfill,
            Args::from([(if p::truthy(&thousands_sep)? {
                p::add(&p::floordiv(&p::mul(3i64, &min_leading)?, 4i64)?, 1i64)?
            } else {
                min_leading.clone()
            })]),
        )?;
    }
    if p::truthy(&thousands_sep)? {
        first_pos = p::add(1i64, &p::modulo(&p::sub(p::len(&leading)?, 1i64)?, 3i64)?)?;
        leading = p::add(
            &p::slice(&leading, &Val::None, &first_pos, &Val::None)?,
            &p::call_method(
                &__k(18),
                S::join,
                Args::from([Val::list({
                    let mut v75_: Vec<Val> = vec![];
                    let mut it76_ = p::range_iter(&[first_pos.clone(), Val::Int(p::len(&leading)?), Val::Int(3i64)])?;
                    while let Some(t77_) = it76_.next()? {
                        let mut pos = Val::Unbound;
                        pos = t77_;
                        v75_.push(p::add(
                            &thousands_sep,
                            &p::slice(&leading, &pos, &p::add(&pos, 3i64)?, &Val::None)?,
                        )?);
                    }
                    v75_
                })]),
            )?,
        )?;
    }
    body = p::add(&leading, &trailing)?;
    padding = p::mul(&fill, &p::sub(&p::sub(&minimumwidth, p::len(&sign)?)?, p::len(&body)?)?)?;
    if p::eq_str(&align, ">")? {
        return Ok(p::add(&p::add(&padding, &sign)?, &body)?);
    } else {
        if p::eq_str(&align, "<")? {
            return Ok(p::add(&p::add(&sign, &body)?, &padding)?);
        } else {
            if p::eq_str(&align, "^")? {
                half = p::floordiv(p::len(&padding)?, 2i64)?;
                return Ok(p::add(
                    &p::add(&p::add(&p::slice(&padding, &Val::None, &half, &Val::None)?, &sign)?, &body)?,
                    &p::slice(&padding, &half, &Val::None, &Val::None)?,
                )?);
            } else {
                return Ok(p::add(&p::add(&sign, &padding)?, &body)?);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___format___55__v(a: &mut [Val]) -> R {
    Fraction___format___55(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___format___55__D: p::FnDef = p::FnDef {
    name: "__format__",
    qualname: "Fraction.__format__",
    module: __NAME,
    params: &[(S::self_, p::Kind::PositionalOnly), (S::format_spec, p::Kind::PositionalOnly)],
};
static Fraction__operator_fallbacks_forward_79__D: p::FnDef = p::FnDef {
    name: "forward",
    qualname: "Fraction._operator_fallbacks.<locals>.forward",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
static Fraction__operator_fallbacks_reverse_82__D: p::FnDef = p::FnDef {
    name: "reverse",
    qualname: "Fraction._operator_fallbacks.<locals>.reverse",
    module: __NAME,
    params: &[(S::b, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Fraction__operator_fallbacks_78(mut monomorphic_operator: Val, mut fallback_operator: Val) -> R {
    let mut forward = Val::Unbound;
    let mut reverse = Val::Unbound;
    forward = {
        let fallback_operator = fallback_operator.clone();
        let monomorphic_operator = monomorphic_operator.clone();
        p::Func::closure(
            &Fraction__operator_fallbacks_forward_79__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut fallback_operator = fallback_operator.clone();
                let mut monomorphic_operator = monomorphic_operator.clone();
                let mut a = std::mem::take(&mut a__[0]);
                let mut b = std::mem::take(&mut a__[1]);
                if p::isinstance(&b, &__g(7)?)? {
                    return Ok(p::call(&monomorphic_operator, Args::from([a.clone(), b.clone()]))?);
                } else {
                    if p::is_a(&b, T::Int) {
                        return Ok(p::call(
                            &monomorphic_operator,
                            Args::from([a.clone(), p::call(&__g(7)?, Args::from([b.clone()]))?]),
                        )?);
                    } else {
                        if p::is_a(&b, T::Float) {
                            return Ok(p::call(&fallback_operator, Args::from([p::builtins::float(&a)?, b.clone()]))?);
                        } else {
                            if p::is_a(&b, T::Complex) {
                                return Ok(p::call(
                                    &fallback_operator,
                                    Args::from([p::construct(T::Complex, Args::from([a.clone()]))?, b.clone()]),
                                )?);
                            } else {
                                return Ok(Val::NotImplemented);
                            }
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let t80_ = p::add(&p::add(&__k(52), &p::attr(&fallback_operator, S::__name__)?)?, &__k(52))?;
    p::set_attr(&forward, S::__name__, t80_)?;
    let t81_ = p::attr(&monomorphic_operator, S::__doc__)?;
    p::set_attr(&forward, S::__doc__, t81_)?;
    reverse = {
        let fallback_operator = fallback_operator.clone();
        let monomorphic_operator = monomorphic_operator.clone();
        p::Func::closure(
            &Fraction__operator_fallbacks_reverse_82__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut fallback_operator = fallback_operator.clone();
                let mut monomorphic_operator = monomorphic_operator.clone();
                let mut b = std::mem::take(&mut a__[0]);
                let mut a = std::mem::take(&mut a__[1]);
                if p::isinstance(&a, &crate::numbers::g__Rational()?)? {
                    return Ok(p::call(
                        &monomorphic_operator,
                        Args::from([p::call(&__g(7)?, Args::from([a.clone()]))?, b.clone()]),
                    )?);
                } else {
                    if p::isinstance(&a, &crate::numbers::g__Real()?)? {
                        return Ok(p::call(
                            &fallback_operator,
                            Args::from([p::builtins::float(&a)?, p::builtins::float(&b)?]),
                        )?);
                    } else {
                        if p::isinstance(&a, &crate::numbers::g__Complex()?)? {
                            return Ok(p::call(
                                &fallback_operator,
                                Args::from([
                                    p::construct(T::Complex, Args::from([a.clone()]))?,
                                    p::construct(T::Complex, Args::from([b.clone()]))?,
                                ]),
                            )?);
                        } else {
                            return Ok(Val::NotImplemented);
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let t83_ = p::add(&p::add(&__k(53), &p::attr(&fallback_operator, S::__name__)?)?, &__k(52))?;
    p::set_attr(&reverse, S::__name__, t83_)?;
    let t84_ = p::attr(&monomorphic_operator, S::__doc__)?;
    p::set_attr(&reverse, S::__doc__, t84_)?;
    return Ok(Val::tuple([forward.clone(), reverse.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__operator_fallbacks_78__v(a: &mut [Val]) -> R {
    Fraction__operator_fallbacks_78(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__operator_fallbacks_78__D: p::FnDef = p::FnDef {
    name: "_operator_fallbacks",
    qualname: "Fraction._operator_fallbacks",
    module: __NAME,
    params: &[(S::monomorphic_operator, p::Kind::Normal), (S::fallback_operator, p::Kind::Normal)],
};
pub fn Fraction__add_85(mut a: Val, mut b: Val) -> R {
    let mut na = Val::Unbound;
    let mut da = Val::Unbound;
    let mut nb = Val::Unbound;
    let mut db = Val::Unbound;
    let mut g = Val::Unbound;
    let mut s = Val::Unbound;
    let mut t = Val::Unbound;
    let mut g2 = Val::Unbound;
    let t86_ = p::attr(&a, S::_numerator)?;
    let t87_ = p::attr(&a, S::_denominator)?;
    na = t86_;
    da = t87_;
    let t88_ = p::attr(&b, S::_numerator)?;
    let t89_ = p::attr(&b, S::_denominator)?;
    nb = t88_;
    db = t89_;
    g = p::math::gcd(Args::from([da.clone(), db.clone()]))?;
    if p::eq(&g, 1i64)? {
        return Ok(p::call_method(
            &__g(7)?,
            S::_from_coprime_ints,
            Args::from([p::add(&p::mul(&na, &db)?, &p::mul(&da, &nb)?)?, p::mul(&da, &db)?]),
        )?);
    }
    s = p::floordiv(&da, &g)?;
    t = p::add(&p::mul(&na, &p::floordiv(&db, &g)?)?, &p::mul(&nb, &s)?)?;
    g2 = p::math::gcd(Args::from([t.clone(), g.clone()]))?;
    if p::eq(&g2, 1i64)? {
        return Ok(p::call_method(&__g(7)?, S::_from_coprime_ints, Args::from([t.clone(), p::mul(&s, &db)?]))?);
    }
    return Ok(p::call_method(
        &__g(7)?,
        S::_from_coprime_ints,
        Args::from([p::floordiv(&t, &g2)?, p::mul(&s, &p::floordiv(&db, &g2)?)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__add_85__v(a: &mut [Val]) -> R {
    Fraction__add_85(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__add_85__D: p::FnDef = p::FnDef {
    name: "_add",
    qualname: "Fraction._add",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__sub_93(mut a: Val, mut b: Val) -> R {
    let mut na = Val::Unbound;
    let mut da = Val::Unbound;
    let mut nb = Val::Unbound;
    let mut db = Val::Unbound;
    let mut g = Val::Unbound;
    let mut s = Val::Unbound;
    let mut t = Val::Unbound;
    let mut g2 = Val::Unbound;
    let t94_ = p::attr(&a, S::_numerator)?;
    let t95_ = p::attr(&a, S::_denominator)?;
    na = t94_;
    da = t95_;
    let t96_ = p::attr(&b, S::_numerator)?;
    let t97_ = p::attr(&b, S::_denominator)?;
    nb = t96_;
    db = t97_;
    g = p::math::gcd(Args::from([da.clone(), db.clone()]))?;
    if p::eq(&g, 1i64)? {
        return Ok(p::call_method(
            &__g(7)?,
            S::_from_coprime_ints,
            Args::from([p::sub(&p::mul(&na, &db)?, &p::mul(&da, &nb)?)?, p::mul(&da, &db)?]),
        )?);
    }
    s = p::floordiv(&da, &g)?;
    t = p::sub(&p::mul(&na, &p::floordiv(&db, &g)?)?, &p::mul(&nb, &s)?)?;
    g2 = p::math::gcd(Args::from([t.clone(), g.clone()]))?;
    if p::eq(&g2, 1i64)? {
        return Ok(p::call_method(&__g(7)?, S::_from_coprime_ints, Args::from([t.clone(), p::mul(&s, &db)?]))?);
    }
    return Ok(p::call_method(
        &__g(7)?,
        S::_from_coprime_ints,
        Args::from([p::floordiv(&t, &g2)?, p::mul(&s, &p::floordiv(&db, &g2)?)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__sub_93__v(a: &mut [Val]) -> R {
    Fraction__sub_93(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__sub_93__D: p::FnDef = p::FnDef {
    name: "_sub",
    qualname: "Fraction._sub",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__mul_101(mut a: Val, mut b: Val) -> R {
    let mut na = Val::Unbound;
    let mut da = Val::Unbound;
    let mut nb = Val::Unbound;
    let mut db = Val::Unbound;
    let mut g1 = Val::Unbound;
    let mut g2 = Val::Unbound;
    let t102_ = p::attr(&a, S::_numerator)?;
    let t103_ = p::attr(&a, S::_denominator)?;
    na = t102_;
    da = t103_;
    let t104_ = p::attr(&b, S::_numerator)?;
    let t105_ = p::attr(&b, S::_denominator)?;
    nb = t104_;
    db = t105_;
    g1 = p::math::gcd(Args::from([na.clone(), db.clone()]))?;
    if p::gt(&g1, 1i64)? {
        p::augment(p::Op::FloorDiv, g1.clone(), &mut na)?;
        p::augment(p::Op::FloorDiv, g1.clone(), &mut db)?;
    }
    g2 = p::math::gcd(Args::from([nb.clone(), da.clone()]))?;
    if p::gt(&g2, 1i64)? {
        p::augment(p::Op::FloorDiv, g2.clone(), &mut nb)?;
        p::augment(p::Op::FloorDiv, g2.clone(), &mut da)?;
    }
    return Ok(p::call_method(&__g(7)?, S::_from_coprime_ints, Args::from([p::mul(&na, &nb)?, p::mul(&db, &da)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__mul_101__v(a: &mut [Val]) -> R {
    Fraction__mul_101(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__mul_101__D: p::FnDef = p::FnDef {
    name: "_mul",
    qualname: "Fraction._mul",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__div_109(mut a: Val, mut b: Val) -> R {
    let mut nb = Val::Unbound;
    let mut db = Val::Unbound;
    let mut na = Val::Unbound;
    let mut da = Val::Unbound;
    let mut g1 = Val::Unbound;
    let mut g2 = Val::Unbound;
    let mut n = Val::Unbound;
    let mut d = Val::Unbound;
    let t110_ = p::attr(&b, S::_numerator)?;
    let t111_ = p::attr(&b, S::_denominator)?;
    nb = t110_;
    db = t111_;
    if p::eq(&nb, 0i64)? {
        {
            let e = p::raised(p::construct(T::ZeroDivisionError, Args::from([p::modulo(&__k(23), &db)?]))?);
            return Err(e);
        }
    }
    let t112_ = p::attr(&a, S::_numerator)?;
    let t113_ = p::attr(&a, S::_denominator)?;
    na = t112_;
    da = t113_;
    g1 = p::math::gcd(Args::from([na.clone(), nb.clone()]))?;
    if p::gt(&g1, 1i64)? {
        p::augment(p::Op::FloorDiv, g1.clone(), &mut na)?;
        p::augment(p::Op::FloorDiv, g1.clone(), &mut nb)?;
    }
    g2 = p::math::gcd(Args::from([db.clone(), da.clone()]))?;
    if p::gt(&g2, 1i64)? {
        p::augment(p::Op::FloorDiv, g2.clone(), &mut da)?;
        p::augment(p::Op::FloorDiv, g2.clone(), &mut db)?;
    }
    let t114_ = p::mul(&na, &db)?;
    let t115_ = p::mul(&nb, &da)?;
    n = t114_;
    d = t115_;
    if p::lt(&d, 0i64)? {
        let t116_ = p::neg(&n)?;
        let t117_ = p::neg(&d)?;
        n = t116_;
        d = t117_;
    }
    return Ok(p::call_method(&__g(7)?, S::_from_coprime_ints, Args::from([n.clone(), d.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__div_109__v(a: &mut [Val]) -> R {
    Fraction__div_109(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__div_109__D: p::FnDef = p::FnDef {
    name: "_div",
    qualname: "Fraction._div",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__floordiv_121(mut a: Val, mut b: Val) -> R {
    return Ok(p::floordiv(
        &p::mul(&p::attr(&a, S::numerator)?, &p::attr(&b, S::denominator)?)?,
        &p::mul(&p::attr(&a, S::denominator)?, &p::attr(&b, S::numerator)?)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__floordiv_121__v(a: &mut [Val]) -> R {
    Fraction__floordiv_121(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__floordiv_121__D: p::FnDef = p::FnDef {
    name: "_floordiv",
    qualname: "Fraction._floordiv",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__divmod_125(mut a: Val, mut b: Val) -> R {
    let mut da = Val::Unbound;
    let mut db = Val::Unbound;
    let mut div = Val::Unbound;
    let mut n_mod = Val::Unbound;
    let t126_ = p::attr(&a, S::denominator)?;
    let t127_ = p::attr(&b, S::denominator)?;
    da = t126_;
    db = t127_;
    let t128_ = p::call(
        &__k(6),
        Args::from([p::mul(&p::attr(&a, S::numerator)?, &db)?, p::mul(&da, &p::attr(&b, S::numerator)?)?]),
    )?;
    let [t129_, t130_] = p::unpack::<2>(&t128_)?;
    div = t129_;
    n_mod = t130_;
    return Ok(Val::tuple([div.clone(), p::call(&__g(7)?, Args::from([n_mod.clone(), p::mul(&da, &db)?]))?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__divmod_125__v(a: &mut [Val]) -> R {
    Fraction__divmod_125(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__divmod_125__D: p::FnDef = p::FnDef {
    name: "_divmod",
    qualname: "Fraction._divmod",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__mod_134(mut a: Val, mut b: Val) -> R {
    let mut da = Val::Unbound;
    let mut db = Val::Unbound;
    let t135_ = p::attr(&a, S::denominator)?;
    let t136_ = p::attr(&b, S::denominator)?;
    da = t135_;
    db = t136_;
    return Ok(p::call(
        &__g(7)?,
        Args::from([
            p::modulo(&p::mul(&p::attr(&a, S::numerator)?, &db)?, &p::mul(&p::attr(&b, S::numerator)?, &da)?)?,
            p::mul(&da, &db)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__mod_134__v(a: &mut [Val]) -> R {
    Fraction__mod_134(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction__mod_134__D: p::FnDef = p::FnDef {
    name: "_mod",
    qualname: "Fraction._mod",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___pow___140(mut a: Val, mut b: Val) -> R {
    let mut power = Val::Unbound;
    if p::isinstance(&b, &crate::numbers::g__Rational()?)? {
        if p::eq(&p::attr(&b, S::denominator)?, 1i64)? {
            power = p::attr(&b, S::numerator)?;
            if p::ge(&power, 0i64)? {
                return Ok(p::call_method(
                    &__g(7)?,
                    S::_from_coprime_ints,
                    Args::from([
                        p::pow(&p::attr(&a, S::_numerator)?, &power)?,
                        p::pow(&p::attr(&a, S::_denominator)?, &power)?,
                    ]),
                )?);
            } else {
                if p::gt(&p::attr(&a, S::_numerator)?, 0i64)? {
                    return Ok(p::call_method(
                        &__g(7)?,
                        S::_from_coprime_ints,
                        Args::from([
                            p::pow(&p::attr(&a, S::_denominator)?, &p::neg(&power)?)?,
                            p::pow(&p::attr(&a, S::_numerator)?, &p::neg(&power)?)?,
                        ]),
                    )?);
                } else {
                    if p::eq(&p::attr(&a, S::_numerator)?, 0i64)? {
                        {
                            let e = p::raised(p::construct(
                                T::ZeroDivisionError,
                                Args::from([p::modulo(
                                    &__k(23),
                                    &p::pow(&p::attr(&a, S::_denominator)?, &p::neg(&power)?)?,
                                )?]),
                            )?);
                            return Err(e);
                        }
                    } else {
                        return Ok(p::call_method(
                            &__g(7)?,
                            S::_from_coprime_ints,
                            Args::from([
                                p::pow(&p::neg(&p::attr(&a, S::_denominator)?)?, &p::neg(&power)?)?,
                                p::pow(&p::neg(&p::attr(&a, S::_numerator)?)?, &p::neg(&power)?)?,
                            ]),
                        )?);
                    }
                }
            }
        } else {
            return Ok(p::pow(&p::builtins::float(&a)?, &p::builtins::float(&b)?)?);
        }
    } else {
        if (p::is_a(&b, T::Float) || p::is_a(&b, T::Complex)) {
            return Ok(p::pow(&p::builtins::float(&a)?, &b)?);
        } else {
            return Ok(Val::NotImplemented);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___pow___140__v(a: &mut [Val]) -> R {
    Fraction___pow___140(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___pow___140__D: p::FnDef = p::FnDef {
    name: "__pow__",
    qualname: "Fraction.__pow__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___rpow___141(mut b: Val, mut a: Val) -> R {
    if (p::eq(&p::attr(&b, S::_denominator)?, 1i64)? && p::ge(&p::attr(&b, S::_numerator)?, 0i64)?) {
        return Ok(p::pow(&a, &p::attr(&b, S::_numerator)?)?);
    }
    if p::isinstance(&a, &crate::numbers::g__Rational()?)? {
        return Ok(p::pow(
            &p::call(&__g(7)?, Args::from([p::attr(&a, S::numerator)?, p::attr(&a, S::denominator)?]))?,
            &b,
        )?);
    }
    if p::eq(&p::attr(&b, S::_denominator)?, 1i64)? {
        return Ok(p::pow(&a, &p::attr(&b, S::_numerator)?)?);
    }
    return Ok(p::pow(&a, &p::builtins::float(&b)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___rpow___141__v(a: &mut [Val]) -> R {
    Fraction___rpow___141(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___rpow___141__D: p::FnDef = p::FnDef {
    name: "__rpow__",
    qualname: "Fraction.__rpow__",
    module: __NAME,
    params: &[(S::b, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Fraction___pos___142(mut a: Val) -> R {
    return Ok(p::call_method(
        &__g(7)?,
        S::_from_coprime_ints,
        Args::from([p::attr(&a, S::_numerator)?, p::attr(&a, S::_denominator)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___pos___142__v(a: &mut [Val]) -> R {
    Fraction___pos___142(std::mem::take(&mut a[0]))
}
static Fraction___pos___142__D: p::FnDef =
    p::FnDef { name: "__pos__", qualname: "Fraction.__pos__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___neg___143(mut a: Val) -> R {
    return Ok(p::call_method(
        &__g(7)?,
        S::_from_coprime_ints,
        Args::from([p::neg(&p::attr(&a, S::_numerator)?)?, p::attr(&a, S::_denominator)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___neg___143__v(a: &mut [Val]) -> R {
    Fraction___neg___143(std::mem::take(&mut a[0]))
}
static Fraction___neg___143__D: p::FnDef =
    p::FnDef { name: "__neg__", qualname: "Fraction.__neg__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___abs___144(mut a: Val) -> R {
    return Ok(p::call_method(
        &__g(7)?,
        S::_from_coprime_ints,
        Args::from([p::builtins::abs(&p::attr(&a, S::_numerator)?)?, p::attr(&a, S::_denominator)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___abs___144__v(a: &mut [Val]) -> R {
    Fraction___abs___144(std::mem::take(&mut a[0]))
}
static Fraction___abs___144__D: p::FnDef =
    p::FnDef { name: "__abs__", qualname: "Fraction.__abs__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___int___145(mut a: Val, mut _index: Val) -> R {
    if p::lt(&p::attr(&a, S::_numerator)?, 0i64)? {
        return Ok(p::call(
            &_index,
            Args::from([p::neg(&p::floordiv(
                &p::neg(&p::attr(&a, S::_numerator)?)?,
                &p::attr(&a, S::_denominator)?,
            )?)?]),
        )?);
    } else {
        return Ok(p::call(
            &_index,
            Args::from([p::floordiv(&p::attr(&a, S::_numerator)?, &p::attr(&a, S::_denominator)?)?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___int___145__v(a: &mut [Val]) -> R {
    Fraction___int___145(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___int___145__D: p::FnDef = p::FnDef {
    name: "__int__",
    qualname: "Fraction.__int__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::_index, p::Kind::Normal)],
};
pub fn Fraction___trunc___146(mut a: Val) -> R {
    if p::lt(&p::attr(&a, S::_numerator)?, 0i64)? {
        return Ok(p::neg(&p::floordiv(&p::neg(&p::attr(&a, S::_numerator)?)?, &p::attr(&a, S::_denominator)?)?)?);
    } else {
        return Ok(p::floordiv(&p::attr(&a, S::_numerator)?, &p::attr(&a, S::_denominator)?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___trunc___146__v(a: &mut [Val]) -> R {
    Fraction___trunc___146(std::mem::take(&mut a[0]))
}
static Fraction___trunc___146__D: p::FnDef =
    p::FnDef { name: "__trunc__", qualname: "Fraction.__trunc__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___floor___147(mut a: Val) -> R {
    return Ok(p::floordiv(&p::attr(&a, S::_numerator)?, &p::attr(&a, S::_denominator)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___floor___147__v(a: &mut [Val]) -> R {
    Fraction___floor___147(std::mem::take(&mut a[0]))
}
static Fraction___floor___147__D: p::FnDef =
    p::FnDef { name: "__floor__", qualname: "Fraction.__floor__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___ceil___148(mut a: Val) -> R {
    return Ok(p::neg(&p::floordiv(&p::neg(&p::attr(&a, S::_numerator)?)?, &p::attr(&a, S::_denominator)?)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___ceil___148__v(a: &mut [Val]) -> R {
    Fraction___ceil___148(std::mem::take(&mut a[0]))
}
static Fraction___ceil___148__D: p::FnDef =
    p::FnDef { name: "__ceil__", qualname: "Fraction.__ceil__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___round___149(mut self_: Val, mut ndigits: Val) -> R {
    let mut d = Val::Unbound;
    let mut floor = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut shift = Val::Unbound;
    if ndigits.is_none() {
        d = p::attr(&self_, S::_denominator)?;
        let t150_ = p::call(&__k(6), Args::from([p::attr(&self_, S::_numerator)?, d.clone()]))?;
        let [t151_, t152_] = p::unpack::<2>(&t150_)?;
        floor = t151_;
        remainder = t152_;
        if p::lt(&p::mul(&remainder, 2i64)?, &d)? {
            return Ok(floor.clone());
        } else {
            if p::gt(&p::mul(&remainder, 2i64)?, &d)? {
                return Ok(p::add(&floor, 1i64)?);
            } else {
                if p::eq(&p::modulo(&floor, 2i64)?, 0i64)? {
                    return Ok(floor.clone());
                } else {
                    return Ok(p::add(&floor, 1i64)?);
                }
            }
        }
    }
    shift = p::pow(10i64, &p::builtins::abs(&ndigits)?)?;
    if p::gt(&ndigits, 0i64)? {
        return Ok(p::call(
            &__g(7)?,
            Args::from([p::builtins::round(&p::mul(&self_, &shift)?, &Val::Unbound)?, shift.clone()]),
        )?);
    } else {
        return Ok(p::call(
            &__g(7)?,
            Args::from([p::mul(&p::builtins::round(&p::div(&self_, &shift)?, &Val::Unbound)?, &shift)?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___round___149__v(a: &mut [Val]) -> R {
    Fraction___round___149(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___round___149__D: p::FnDef = p::FnDef {
    name: "__round__",
    qualname: "Fraction.__round__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::ndigits, p::Kind::Normal)],
};
pub fn Fraction___hash___153(mut self_: Val) -> R {
    return Ok(p::call(&__g(4)?, Args::from([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___hash___153__v(a: &mut [Val]) -> R {
    Fraction___hash___153(std::mem::take(&mut a[0]))
}
static Fraction___hash___153__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "Fraction.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction___eq___154(mut a: Val, mut b: Val) -> R {
    if p::same(&Val::Class(p::class_of(&b)), &__k(10)) {
        return Ok({
            let t155_ = p::eq_v(&p::attr(&a, S::_numerator)?, &b)?;
            if p::truthy(&t155_)? { p::eq_v(&p::attr(&a, S::_denominator)?, 1i64)? } else { t155_ }
        });
    }
    if p::isinstance(&b, &crate::numbers::g__Rational()?)? {
        return Ok({
            let t156_ = p::eq_v(&p::attr(&a, S::_numerator)?, &p::attr(&b, S::numerator)?)?;
            if p::truthy(&t156_)? {
                p::eq_v(&p::attr(&a, S::_denominator)?, &p::attr(&b, S::denominator)?)?
            } else {
                t156_
            }
        });
    }
    if (p::isinstance(&b, &crate::numbers::g__Complex()?)? && p::eq(&p::attr(&b, S::imag)?, 0i64)?) {
        b = p::attr(&b, S::real)?;
    }
    if p::is_a(&b, T::Float) {
        if (p::math::isnan_of(&b)? || p::math::isinf_of(&b)?) {
            return Ok(p::eq_v(0.0f64, &b)?);
        } else {
            return Ok(p::eq_v(&a, &p::call_method(&a, S::from_float, Args::from([b.clone()]))?)?);
        }
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___eq___154__v(a: &mut [Val]) -> R {
    Fraction___eq___154(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___eq___154__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Fraction.__eq__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction__richcmp_157(mut self_: Val, mut other: Val, mut op: Val) -> R {
    if p::isinstance(&other, &crate::numbers::g__Rational()?)? {
        return Ok(p::call(
            &op,
            Args::from([
                p::mul(&p::attr(&self_, S::_numerator)?, &p::attr(&other, S::denominator)?)?,
                p::mul(&p::attr(&self_, S::_denominator)?, &p::attr(&other, S::numerator)?)?,
            ]),
        )?);
    }
    if p::is_a(&other, T::Float) {
        if (p::math::isnan_of(&other)? || p::math::isinf_of(&other)?) {
            return Ok(p::call(&op, Args::from([Val::Float(0.0f64), other.clone()]))?);
        } else {
            return Ok(p::call(
                &op,
                Args::from([self_.clone(), p::call_method(&self_, S::from_float, Args::from([other.clone()]))?]),
            )?);
        }
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction__richcmp_157__v(a: &mut [Val]) -> R {
    Fraction__richcmp_157(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Fraction__richcmp_157__D: p::FnDef = p::FnDef {
    name: "_richcmp",
    qualname: "Fraction._richcmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::op, p::Kind::Normal)],
};
pub fn Fraction___lt___158(mut a: Val, mut b: Val) -> R {
    return Ok(p::call_method(&a, S::_richcmp, Args::from([b.clone(), __k(61)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___lt___158__v(a: &mut [Val]) -> R {
    Fraction___lt___158(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___lt___158__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "Fraction.__lt__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___gt___159(mut a: Val, mut b: Val) -> R {
    return Ok(p::call_method(&a, S::_richcmp, Args::from([b.clone(), __k(62)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___gt___159__v(a: &mut [Val]) -> R {
    Fraction___gt___159(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___gt___159__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "Fraction.__gt__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___le___160(mut a: Val, mut b: Val) -> R {
    return Ok(p::call_method(&a, S::_richcmp, Args::from([b.clone(), __k(63)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___le___160__v(a: &mut [Val]) -> R {
    Fraction___le___160(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___le___160__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "Fraction.__le__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___ge___161(mut a: Val, mut b: Val) -> R {
    return Ok(p::call_method(&a, S::_richcmp, Args::from([b.clone(), __k(64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___ge___161__v(a: &mut [Val]) -> R {
    Fraction___ge___161(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___ge___161__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "Fraction.__ge__",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Fraction___bool___162(mut a: Val) -> R {
    return Ok(Val::Bool(p::truthy(&p::attr(&a, S::_numerator)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___bool___162__v(a: &mut [Val]) -> R {
    Fraction___bool___162(std::mem::take(&mut a[0]))
}
static Fraction___bool___162__D: p::FnDef =
    p::FnDef { name: "__bool__", qualname: "Fraction.__bool__", module: __NAME, params: &[(S::a, p::Kind::Normal)] };
pub fn Fraction___reduce___163(mut self_: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::__class__)?,
        Val::tuple([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]),
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___reduce___163__v(a: &mut [Val]) -> R {
    Fraction___reduce___163(std::mem::take(&mut a[0]))
}
static Fraction___reduce___163__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "Fraction.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction___copy___164(mut self_: Val) -> R {
    if p::eq(&Val::Class(p::class_of(&self_)), &__g(7)?)? {
        return Ok(self_.clone());
    }
    return Ok(p::call_method(
        &self_,
        S::__class__,
        Args::from([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___copy___164__v(a: &mut [Val]) -> R {
    Fraction___copy___164(std::mem::take(&mut a[0]))
}
static Fraction___copy___164__D: p::FnDef = p::FnDef {
    name: "__copy__",
    qualname: "Fraction.__copy__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Fraction___deepcopy___165(mut self_: Val, mut memo: Val) -> R {
    if p::eq(&Val::Class(p::class_of(&self_)), &__g(7)?)? {
        return Ok(self_.clone());
    }
    return Ok(p::call_method(
        &self_,
        S::__class__,
        Args::from([p::attr(&self_, S::_numerator)?, p::attr(&self_, S::_denominator)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Fraction___deepcopy___165__v(a: &mut [Val]) -> R {
    Fraction___deepcopy___165(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Fraction___deepcopy___165__D: p::FnDef = p::FnDef {
    name: "__deepcopy__",
    qualname: "Fraction.__deepcopy__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::memo, p::Kind::Normal)],
};
