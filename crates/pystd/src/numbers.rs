//! `numbers`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "numbers";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4)]));
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(5));
        ns.set(S::__hash__, Val::None);
        let made = p::build_class("Number", "Number", __NAME, vec![], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(5));
        ns.set(
            S::__complex__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___complex___1__D,
                Complex___complex___1__v,
                vec![],
            )]))?,
        );
        ns.set(S::__bool__, p::Func::plain(&Complex___bool___2__D, Complex___bool___2__v, vec![]));
        ns.set(
            S::real,
            p::functools::property(Args::from([p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex_real_3__D,
                Complex_real_3__v,
                vec![],
            )]))?]))?,
        );
        ns.set(
            S::imag,
            p::functools::property(Args::from([p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex_imag_4__D,
                Complex_imag_4__v,
                vec![],
            )]))?]))?,
        );
        ns.set(
            S::__add__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___add___5__D,
                Complex___add___5__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__radd__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___radd___6__D,
                Complex___radd___6__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__neg__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___neg___7__D,
                Complex___neg___7__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__pos__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___pos___8__D,
                Complex___pos___8__v,
                vec![],
            )]))?,
        );
        ns.set(S::__sub__, p::Func::plain(&Complex___sub___9__D, Complex___sub___9__v, vec![]));
        ns.set(S::__rsub__, p::Func::plain(&Complex___rsub___10__D, Complex___rsub___10__v, vec![]));
        ns.set(
            S::__mul__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___mul___11__D,
                Complex___mul___11__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rmul__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___rmul___12__D,
                Complex___rmul___12__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__truediv__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___truediv___13__D,
                Complex___truediv___13__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rtruediv__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___rtruediv___14__D,
                Complex___rtruediv___14__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__pow__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___pow___15__D,
                Complex___pow___15__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rpow__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___rpow___16__D,
                Complex___rpow___16__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__abs__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___abs___17__D,
                Complex___abs___17__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::conjugate,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex_conjugate_18__D,
                Complex_conjugate_18__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__eq__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Complex___eq___19__D,
                Complex___eq___19__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Complex", "Complex", __NAME, vec![__g(1)?], ns)?;
        made
    });
    p::call_method(&__g(2)?, S::register, Args::from([__k(9)]))?;
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(5));
        ns.set(
            S::__float__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___float___20__D,
                Real___float___20__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__trunc__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___trunc___21__D,
                Real___trunc___21__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__floor__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___floor___22__D,
                Real___floor___22__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__ceil__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___ceil___23__D,
                Real___ceil___23__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__round__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___round___24__D,
                Real___round___24__v,
                vec![Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(S::__divmod__, p::Func::plain(&Real___divmod___25__D, Real___divmod___25__v, vec![]));
        ns.set(S::__rdivmod__, p::Func::plain(&Real___rdivmod___26__D, Real___rdivmod___26__v, vec![]));
        ns.set(
            S::__floordiv__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___floordiv___27__D,
                Real___floordiv___27__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rfloordiv__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___rfloordiv___28__D,
                Real___rfloordiv___28__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__mod__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___mod___29__D,
                Real___mod___29__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rmod__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___rmod___30__D,
                Real___rmod___30__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__lt__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___lt___31__D,
                Real___lt___31__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__le__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Real___le___32__D,
                Real___le___32__v,
                vec![],
            )]))?,
        );
        ns.set(S::__complex__, p::Func::plain(&Real___complex___33__D, Real___complex___33__v, vec![]));
        ns.set(
            S::real,
            p::functools::property(Args::from([p::Func::plain(&Real_real_34__D, Real_real_34__v, vec![])]))?,
        );
        ns.set(
            S::imag,
            p::functools::property(Args::from([p::Func::plain(&Real_imag_35__D, Real_imag_35__v, vec![])]))?,
        );
        ns.set(S::conjugate, p::Func::plain(&Real_conjugate_36__D, Real_conjugate_36__v, vec![]));
        let made = p::build_class("Real", "Real", __NAME, vec![__g(2)?], ns)?;
        made
    });
    p::call_method(&__g(3)?, S::register, Args::from([__k(10)]))?;
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(5));
        ns.set(
            S::numerator,
            p::functools::property(Args::from([p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Rational_numerator_37__D,
                Rational_numerator_37__v,
                vec![],
            )]))?]))?,
        );
        ns.set(
            S::denominator,
            p::functools::property(Args::from([p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Rational_denominator_38__D,
                Rational_denominator_38__v,
                vec![],
            )]))?]))?,
        );
        ns.set(S::__float__, p::Func::plain(&Rational___float___39__D, Rational___float___39__v, vec![]));
        let made = p::build_class("Rational", "Rational", __NAME, vec![__g(3)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(5));
        ns.set(
            S::__int__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___int___40__D,
                Integral___int___40__v,
                vec![],
            )]))?,
        );
        ns.set(S::__index__, p::Func::plain(&Integral___index___41__D, Integral___index___41__v, vec![]));
        ns.set(
            S::__pow__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___pow___42__D,
                Integral___pow___42__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::__lshift__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___lshift___43__D,
                Integral___lshift___43__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rlshift__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___rlshift___44__D,
                Integral___rlshift___44__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rshift__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___rshift___45__D,
                Integral___rshift___45__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rrshift__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___rrshift___46__D,
                Integral___rrshift___46__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__and__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___and___47__D,
                Integral___and___47__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rand__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___rand___48__D,
                Integral___rand___48__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__xor__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___xor___49__D,
                Integral___xor___49__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__rxor__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___rxor___50__D,
                Integral___rxor___50__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__or__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___or___51__D,
                Integral___or___51__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__ror__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___ror___52__D,
                Integral___ror___52__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__invert__,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Integral___invert___53__D,
                Integral___invert___53__v,
                vec![],
            )]))?,
        );
        ns.set(S::__float__, p::Func::plain(&Integral___float___54__D, Integral___float___54__v, vec![]));
        ns.set(
            S::numerator,
            p::functools::property(Args::from([p::Func::plain(
                &Integral_numerator_55__D,
                Integral_numerator_55__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::denominator,
            p::functools::property(Args::from([p::Func::plain(
                &Integral_denominator_56__D,
                Integral_denominator_56__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Integral", "Integral", __NAME, vec![__g(4)?], ns)?;
        made
    });
    p::call_method(&__g(5)?, S::register, Args::from([__k(11)]))?;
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
pub fn g____all__() -> R {
    __g(0)
}
pub fn g__Number() -> R {
    __g(1)
}
pub fn g__Complex() -> R {
    __g(2)
}
pub fn g__Real() -> R {
    __g(3)
}
pub fn g__Rational() -> R {
    __g(4)
}
pub fn g__Integral() -> R {
    __g(5)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "ABCMeta" => __k(12),
        "abstractmethod" => __k(6),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(6); static __K: p::Globals = p::Globals::new(13); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Number"),
    || Val::str("Complex"),
    || Val::str("Real"),
    || Val::str("Rational"),
    || Val::str("Integral"),
    || Val::tuple([]),
    || p::native_attr(&p::typing::abc::module(), S::abstractmethod),
    || p::tval(T::NotImplementedError),
    || p::tval(T::Property),
    || p::tval(T::Complex),
    || p::tval(T::Float),
    || p::tval(T::Int),
    || p::native_attr(&p::typing::abc::module(), S::ABCMeta),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "Number", "Complex", "Real", "Rational", "Integral"];
pub fn Complex___complex___1(mut self_: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___complex___1__v(a: &mut [Val]) -> R {
    Complex___complex___1(std::mem::take(&mut a[0]))
}
static Complex___complex___1__D: p::FnDef = p::FnDef {
    name: "__complex__",
    qualname: "Complex.__complex__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Complex___bool___2(mut self_: Val) -> R {
    return Ok(p::ne_v(&self_, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___bool___2__v(a: &mut [Val]) -> R {
    Complex___bool___2(std::mem::take(&mut a[0]))
}
static Complex___bool___2__D: p::FnDef =
    p::FnDef { name: "__bool__", qualname: "Complex.__bool__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex_real_3(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex_real_3__v(a: &mut [Val]) -> R {
    Complex_real_3(std::mem::take(&mut a[0]))
}
static Complex_real_3__D: p::FnDef =
    p::FnDef { name: "real", qualname: "Complex.real", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex_imag_4(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex_imag_4__v(a: &mut [Val]) -> R {
    Complex_imag_4(std::mem::take(&mut a[0]))
}
static Complex_imag_4__D: p::FnDef =
    p::FnDef { name: "imag", qualname: "Complex.imag", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex___add___5(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___add___5__v(a: &mut [Val]) -> R {
    Complex___add___5(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___add___5__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "Complex.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___radd___6(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___radd___6__v(a: &mut [Val]) -> R {
    Complex___radd___6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___radd___6__D: p::FnDef = p::FnDef {
    name: "__radd__",
    qualname: "Complex.__radd__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___neg___7(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___neg___7__v(a: &mut [Val]) -> R {
    Complex___neg___7(std::mem::take(&mut a[0]))
}
static Complex___neg___7__D: p::FnDef =
    p::FnDef { name: "__neg__", qualname: "Complex.__neg__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex___pos___8(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___pos___8__v(a: &mut [Val]) -> R {
    Complex___pos___8(std::mem::take(&mut a[0]))
}
static Complex___pos___8__D: p::FnDef =
    p::FnDef { name: "__pos__", qualname: "Complex.__pos__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex___sub___9(mut self_: Val, mut other: Val) -> R {
    return Ok(p::add(&self_, &p::neg(&other)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___sub___9__v(a: &mut [Val]) -> R {
    Complex___sub___9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___sub___9__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "Complex.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___rsub___10(mut self_: Val, mut other: Val) -> R {
    return Ok(p::add(&p::neg(&self_)?, &other)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___rsub___10__v(a: &mut [Val]) -> R {
    Complex___rsub___10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___rsub___10__D: p::FnDef = p::FnDef {
    name: "__rsub__",
    qualname: "Complex.__rsub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___mul___11(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___mul___11__v(a: &mut [Val]) -> R {
    Complex___mul___11(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___mul___11__D: p::FnDef = p::FnDef {
    name: "__mul__",
    qualname: "Complex.__mul__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___rmul___12(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___rmul___12__v(a: &mut [Val]) -> R {
    Complex___rmul___12(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___rmul___12__D: p::FnDef = p::FnDef {
    name: "__rmul__",
    qualname: "Complex.__rmul__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___truediv___13(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___truediv___13__v(a: &mut [Val]) -> R {
    Complex___truediv___13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___truediv___13__D: p::FnDef = p::FnDef {
    name: "__truediv__",
    qualname: "Complex.__truediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___rtruediv___14(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___rtruediv___14__v(a: &mut [Val]) -> R {
    Complex___rtruediv___14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___rtruediv___14__D: p::FnDef = p::FnDef {
    name: "__rtruediv__",
    qualname: "Complex.__rtruediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Complex___pow___15(mut self_: Val, mut exponent: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___pow___15__v(a: &mut [Val]) -> R {
    Complex___pow___15(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___pow___15__D: p::FnDef = p::FnDef {
    name: "__pow__",
    qualname: "Complex.__pow__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::exponent, p::Kind::Normal)],
};
pub fn Complex___rpow___16(mut self_: Val, mut base: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___rpow___16__v(a: &mut [Val]) -> R {
    Complex___rpow___16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___rpow___16__D: p::FnDef = p::FnDef {
    name: "__rpow__",
    qualname: "Complex.__rpow__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::base, p::Kind::Normal)],
};
pub fn Complex___abs___17(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___abs___17__v(a: &mut [Val]) -> R {
    Complex___abs___17(std::mem::take(&mut a[0]))
}
static Complex___abs___17__D: p::FnDef =
    p::FnDef { name: "__abs__", qualname: "Complex.__abs__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Complex_conjugate_18(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex_conjugate_18__v(a: &mut [Val]) -> R {
    Complex_conjugate_18(std::mem::take(&mut a[0]))
}
static Complex_conjugate_18__D: p::FnDef = p::FnDef {
    name: "conjugate",
    qualname: "Complex.conjugate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Complex___eq___19(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Complex___eq___19__v(a: &mut [Val]) -> R {
    Complex___eq___19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Complex___eq___19__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Complex.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___float___20(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___float___20__v(a: &mut [Val]) -> R {
    Real___float___20(std::mem::take(&mut a[0]))
}
static Real___float___20__D: p::FnDef =
    p::FnDef { name: "__float__", qualname: "Real.__float__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real___trunc___21(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___trunc___21__v(a: &mut [Val]) -> R {
    Real___trunc___21(std::mem::take(&mut a[0]))
}
static Real___trunc___21__D: p::FnDef =
    p::FnDef { name: "__trunc__", qualname: "Real.__trunc__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real___floor___22(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___floor___22__v(a: &mut [Val]) -> R {
    Real___floor___22(std::mem::take(&mut a[0]))
}
static Real___floor___22__D: p::FnDef =
    p::FnDef { name: "__floor__", qualname: "Real.__floor__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real___ceil___23(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___ceil___23__v(a: &mut [Val]) -> R {
    Real___ceil___23(std::mem::take(&mut a[0]))
}
static Real___ceil___23__D: p::FnDef =
    p::FnDef { name: "__ceil__", qualname: "Real.__ceil__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real___round___24(mut self_: Val, mut ndigits: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___round___24__v(a: &mut [Val]) -> R {
    Real___round___24(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___round___24__D: p::FnDef = p::FnDef {
    name: "__round__",
    qualname: "Real.__round__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::ndigits, p::Kind::Normal)],
};
pub fn Real___divmod___25(mut self_: Val, mut other: Val) -> R {
    return Ok(Val::tuple([p::floordiv(&self_, &other)?, p::modulo(&self_, &other)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___divmod___25__v(a: &mut [Val]) -> R {
    Real___divmod___25(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___divmod___25__D: p::FnDef = p::FnDef {
    name: "__divmod__",
    qualname: "Real.__divmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___rdivmod___26(mut self_: Val, mut other: Val) -> R {
    return Ok(Val::tuple([p::floordiv(&other, &self_)?, p::modulo(&other, &self_)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___rdivmod___26__v(a: &mut [Val]) -> R {
    Real___rdivmod___26(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___rdivmod___26__D: p::FnDef = p::FnDef {
    name: "__rdivmod__",
    qualname: "Real.__rdivmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___floordiv___27(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___floordiv___27__v(a: &mut [Val]) -> R {
    Real___floordiv___27(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___floordiv___27__D: p::FnDef = p::FnDef {
    name: "__floordiv__",
    qualname: "Real.__floordiv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___rfloordiv___28(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___rfloordiv___28__v(a: &mut [Val]) -> R {
    Real___rfloordiv___28(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___rfloordiv___28__D: p::FnDef = p::FnDef {
    name: "__rfloordiv__",
    qualname: "Real.__rfloordiv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___mod___29(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___mod___29__v(a: &mut [Val]) -> R {
    Real___mod___29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___mod___29__D: p::FnDef = p::FnDef {
    name: "__mod__",
    qualname: "Real.__mod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___rmod___30(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___rmod___30__v(a: &mut [Val]) -> R {
    Real___rmod___30(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___rmod___30__D: p::FnDef = p::FnDef {
    name: "__rmod__",
    qualname: "Real.__rmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___lt___31(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___lt___31__v(a: &mut [Val]) -> R {
    Real___lt___31(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___lt___31__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "Real.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___le___32(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___le___32__v(a: &mut [Val]) -> R {
    Real___le___32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Real___le___32__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "Real.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Real___complex___33(mut self_: Val) -> R {
    return Ok(p::construct(T::Complex, Args::from([p::builtins::float(&self_)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real___complex___33__v(a: &mut [Val]) -> R {
    Real___complex___33(std::mem::take(&mut a[0]))
}
static Real___complex___33__D: p::FnDef = p::FnDef {
    name: "__complex__",
    qualname: "Real.__complex__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Real_real_34(mut self_: Val) -> R {
    return Ok(p::pos(&self_)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real_real_34__v(a: &mut [Val]) -> R {
    Real_real_34(std::mem::take(&mut a[0]))
}
static Real_real_34__D: p::FnDef =
    p::FnDef { name: "real", qualname: "Real.real", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real_imag_35(mut self_: Val) -> R {
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real_imag_35__v(a: &mut [Val]) -> R {
    Real_imag_35(std::mem::take(&mut a[0]))
}
static Real_imag_35__D: p::FnDef =
    p::FnDef { name: "imag", qualname: "Real.imag", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Real_conjugate_36(mut self_: Val) -> R {
    return Ok(p::pos(&self_)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Real_conjugate_36__v(a: &mut [Val]) -> R {
    Real_conjugate_36(std::mem::take(&mut a[0]))
}
static Real_conjugate_36__D: p::FnDef =
    p::FnDef { name: "conjugate", qualname: "Real.conjugate", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Rational_numerator_37(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Rational_numerator_37__v(a: &mut [Val]) -> R {
    Rational_numerator_37(std::mem::take(&mut a[0]))
}
static Rational_numerator_37__D: p::FnDef = p::FnDef {
    name: "numerator",
    qualname: "Rational.numerator",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Rational_denominator_38(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Rational_denominator_38__v(a: &mut [Val]) -> R {
    Rational_denominator_38(std::mem::take(&mut a[0]))
}
static Rational_denominator_38__D: p::FnDef = p::FnDef {
    name: "denominator",
    qualname: "Rational.denominator",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Rational___float___39(mut self_: Val) -> R {
    return Ok(p::div(
        &p::builtins::to_int(&p::attr(&self_, S::numerator)?)?,
        &p::builtins::to_int(&p::attr(&self_, S::denominator)?)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Rational___float___39__v(a: &mut [Val]) -> R {
    Rational___float___39(std::mem::take(&mut a[0]))
}
static Rational___float___39__D: p::FnDef = p::FnDef {
    name: "__float__",
    qualname: "Rational.__float__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Integral___int___40(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___int___40__v(a: &mut [Val]) -> R {
    Integral___int___40(std::mem::take(&mut a[0]))
}
static Integral___int___40__D: p::FnDef =
    p::FnDef { name: "__int__", qualname: "Integral.__int__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Integral___index___41(mut self_: Val) -> R {
    return Ok(p::builtins::to_int(&self_)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___index___41__v(a: &mut [Val]) -> R {
    Integral___index___41(std::mem::take(&mut a[0]))
}
static Integral___index___41__D: p::FnDef = p::FnDef {
    name: "__index__",
    qualname: "Integral.__index__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Integral___pow___42(mut self_: Val, mut exponent: Val, mut modulus: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___pow___42__v(a: &mut [Val]) -> R {
    Integral___pow___42(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Integral___pow___42__D: p::FnDef = p::FnDef {
    name: "__pow__",
    qualname: "Integral.__pow__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::exponent, p::Kind::Normal), (S::modulus, p::Kind::Normal)],
};
pub fn Integral___lshift___43(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___lshift___43__v(a: &mut [Val]) -> R {
    Integral___lshift___43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___lshift___43__D: p::FnDef = p::FnDef {
    name: "__lshift__",
    qualname: "Integral.__lshift__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___rlshift___44(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___rlshift___44__v(a: &mut [Val]) -> R {
    Integral___rlshift___44(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___rlshift___44__D: p::FnDef = p::FnDef {
    name: "__rlshift__",
    qualname: "Integral.__rlshift__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___rshift___45(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___rshift___45__v(a: &mut [Val]) -> R {
    Integral___rshift___45(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___rshift___45__D: p::FnDef = p::FnDef {
    name: "__rshift__",
    qualname: "Integral.__rshift__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___rrshift___46(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___rrshift___46__v(a: &mut [Val]) -> R {
    Integral___rrshift___46(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___rrshift___46__D: p::FnDef = p::FnDef {
    name: "__rrshift__",
    qualname: "Integral.__rrshift__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___and___47(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___and___47__v(a: &mut [Val]) -> R {
    Integral___and___47(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___and___47__D: p::FnDef = p::FnDef {
    name: "__and__",
    qualname: "Integral.__and__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___rand___48(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___rand___48__v(a: &mut [Val]) -> R {
    Integral___rand___48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___rand___48__D: p::FnDef = p::FnDef {
    name: "__rand__",
    qualname: "Integral.__rand__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___xor___49(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___xor___49__v(a: &mut [Val]) -> R {
    Integral___xor___49(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___xor___49__D: p::FnDef = p::FnDef {
    name: "__xor__",
    qualname: "Integral.__xor__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___rxor___50(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___rxor___50__v(a: &mut [Val]) -> R {
    Integral___rxor___50(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___rxor___50__D: p::FnDef = p::FnDef {
    name: "__rxor__",
    qualname: "Integral.__rxor__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___or___51(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___or___51__v(a: &mut [Val]) -> R {
    Integral___or___51(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___or___51__D: p::FnDef = p::FnDef {
    name: "__or__",
    qualname: "Integral.__or__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___ror___52(mut self_: Val, mut other: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___ror___52__v(a: &mut [Val]) -> R {
    Integral___ror___52(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Integral___ror___52__D: p::FnDef = p::FnDef {
    name: "__ror__",
    qualname: "Integral.__ror__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Integral___invert___53(mut self_: Val) -> R {
    {
        let e = p::raised(__k(7));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___invert___53__v(a: &mut [Val]) -> R {
    Integral___invert___53(std::mem::take(&mut a[0]))
}
static Integral___invert___53__D: p::FnDef = p::FnDef {
    name: "__invert__",
    qualname: "Integral.__invert__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Integral___float___54(mut self_: Val) -> R {
    return Ok(p::builtins::float(&p::builtins::to_int(&self_)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral___float___54__v(a: &mut [Val]) -> R {
    Integral___float___54(std::mem::take(&mut a[0]))
}
static Integral___float___54__D: p::FnDef = p::FnDef {
    name: "__float__",
    qualname: "Integral.__float__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Integral_numerator_55(mut self_: Val) -> R {
    return Ok(p::pos(&self_)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral_numerator_55__v(a: &mut [Val]) -> R {
    Integral_numerator_55(std::mem::take(&mut a[0]))
}
static Integral_numerator_55__D: p::FnDef = p::FnDef {
    name: "numerator",
    qualname: "Integral.numerator",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Integral_denominator_56(mut self_: Val) -> R {
    return Ok(Val::Int(1i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Integral_denominator_56__v(a: &mut [Val]) -> R {
    Integral_denominator_56(std::mem::take(&mut a[0]))
}
static Integral_denominator_56__D: p::FnDef = p::FnDef {
    name: "denominator",
    qualname: "Integral.denominator",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
