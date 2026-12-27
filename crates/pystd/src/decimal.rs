//! `decimal`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "decimal";
fn __part0() -> R<()> {
    __set(2, Val::str(__NAME));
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
            __k(23),
            __k(24),
            __k(25),
            __k(26),
            __k(27),
            __k(28),
            __k(29),
            __k(30),
            __k(31),
            __k(32),
            __k(33),
            __k(34),
            __k(35),
            __k(36),
        ]),
    );
    __set(1, __g(2)?);
    __set(2, __k(37));
    __set(3, __k(38));
    __set(4, __k(39));
    crate::numbers::__init()?;
    __set(5, p::os::sys::module());
    let r2_: R<()> = 'try1_: {
        __set(6, p::t!('try1_, p::collections::namedtuple(Args::from([__k(2), __k(40)]).with(S::module, __k(37)))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(6, p::Func::plain(&lambda_4__D, lambda_4__v, vec![]));
            } else {
                return Err(e3_);
            }
        }
    }
    __set(7, __k(20));
    __set(8, __k(21));
    __set(9, __k(22));
    __set(10, __k(23));
    __set(11, __k(24));
    __set(12, __k(25));
    __set(13, __k(26));
    __set(14, __k(27));
    __set(15, Val::Bool(true));
    __set(16, Val::Bool(true));
    if p::eq(&p::attr(&__g(5)?, S::maxsize)?, 9223372036854775807i64)? {
        __set(17, Val::Int(999999999999999999i64));
        __set(18, Val::Int(999999999999999999i64));
        __set(19, Val::Int((-999999999999999999i64)));
    } else {
        __set(17, Val::Int(425000000i64));
        __set(18, Val::Int(425000000i64));
        __set(19, Val::Int((-425000000i64)));
    }
    __set(20, p::sub(&__g(19)?, &p::sub(&__g(17)?, 1i64)?)?);
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&DecimalException_handle_5__D, DecimalException_handle_5__v, vec![]));
        let made = p::build_class("DecimalException", "DecimalException", __NAME, vec![__k(41)], ns)?;
        made
    });
    __set(22, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Clamped", "Clamped", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&InvalidOperation_handle_6__D, InvalidOperation_handle_6__v, vec![]));
        let made = p::build_class("InvalidOperation", "InvalidOperation", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&ConversionSyntax_handle_7__D, ConversionSyntax_handle_7__v, vec![]));
        let made = p::build_class("ConversionSyntax", "ConversionSyntax", __NAME, vec![__g(23)?], ns)?;
        made
    });
    __set(25, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&DivisionByZero_handle_8__D, DivisionByZero_handle_8__v, vec![]));
        let made = p::build_class("DivisionByZero", "DivisionByZero", __NAME, vec![__g(21)?, __k(43)], ns)?;
        made
    });
    __set(26, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&DivisionImpossible_handle_9__D, DivisionImpossible_handle_9__v, vec![]));
        let made = p::build_class("DivisionImpossible", "DivisionImpossible", __NAME, vec![__g(23)?], ns)?;
        made
    });
    __set(27, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&DivisionUndefined_handle_10__D, DivisionUndefined_handle_10__v, vec![]));
        let made = p::build_class("DivisionUndefined", "DivisionUndefined", __NAME, vec![__g(23)?, __k(43)], ns)?;
        made
    });
    __set(28, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Inexact", "Inexact", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(29, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&InvalidContext_handle_11__D, InvalidContext_handle_11__v, vec![]));
        let made = p::build_class("InvalidContext", "InvalidContext", __NAME, vec![__g(23)?], ns)?;
        made
    });
    __set(30, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Rounded", "Rounded", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(31, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Subnormal", "Subnormal", __NAME, vec![__g(21)?], ns)?;
        made
    });
    __set(32, {
        let mut ns = p::Namespace::default();
        ns.set(S::handle, p::Func::plain(&Overflow_handle_12__D, Overflow_handle_12__v, vec![]));
        let made = p::build_class("Overflow", "Overflow", __NAME, vec![__g(28)?, __g(30)?], ns)?;
        made
    });
    __set(33, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Underflow", "Underflow", __NAME, vec![__g(28)?, __g(30)?, __g(31)?], ns)?;
        made
    });
    __set(34, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("FloatOperation", "FloatOperation", __NAME, vec![__g(21)?, __k(45)], ns)?;
        made
    });
    __set(
        35,
        Val::list(vec![__g(22)?, __g(25)?, __g(28)?, __g(32)?, __g(30)?, __g(33)?, __g(23)?, __g(31)?, __g(34)?]),
    );
    __set(36, {
        let mut d13_ = p::Dict::with_capacity(4);
        d13_.insert(__g(24)?, __g(23)?)?;
        d13_.insert(__g(26)?, __g(23)?)?;
        d13_.insert(__g(27)?, __g(23)?)?;
        d13_.insert(__g(29)?, __g(23)?)?;
        Val::dict(d13_)
    });
    __set(37, Val::tuple([__g(7)?, __g(8)?, __g(9)?, __g(10)?, __g(11)?, __g(12)?, __g(13)?, __g(14)?]));
    __set(38, p::itertools::contextvars::module());
    __set(39, p::call_method(&__g(38)?, S::ContextVar, Args::from([__k(46)]))?);
    __set(
        40,
        p::construct(
            T::FrozenSet,
            Args::from([Val::list(vec![__k(47), __k(48), __k(49), __k(50), __k(51), __k(52), __k(53), __k(54)])]),
        )?,
    );
    __set(38, Val::Unbound);
    __set(41, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(57));
        ns.set(
            S::__new__,
            p::Func::plain(&Decimal___new___23__D, Decimal___new___23__v, vec![Val::Unbound, __k(65), Val::None]),
        );
        ns.set(
            S::from_float,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Decimal_from_float_71__D,
                Decimal_from_float_71__v,
                vec![],
            )]))?,
        );
        ns.set(S::_isnan, p::Func::plain(&Decimal__isnan_75__D, Decimal__isnan_75__v, vec![]));
        ns.set(S::_isinfinity, p::Func::plain(&Decimal__isinfinity_76__D, Decimal__isinfinity_76__v, vec![]));
        ns.set(
            S::_check_nans,
            p::Func::plain(
                &Decimal__check_nans_77__D,
                Decimal__check_nans_77__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::_compare_check_nans,
            p::Func::plain(&Decimal__compare_check_nans_78__D, Decimal__compare_check_nans_78__v, vec![]),
        );
        ns.set(S::__bool__, p::Func::plain(&Decimal___bool___79__D, Decimal___bool___79__v, vec![]));
        ns.set(S::_cmp, p::Func::plain(&Decimal__cmp_81__D, Decimal__cmp_81__v, vec![]));
        ns.set(
            S::__eq__,
            p::Func::plain(&Decimal___eq___82__D, Decimal___eq___82__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::__lt__,
            p::Func::plain(&Decimal___lt___86__D, Decimal___lt___86__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::__le__,
            p::Func::plain(&Decimal___le___90__D, Decimal___le___90__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::__gt__,
            p::Func::plain(&Decimal___gt___94__D, Decimal___gt___94__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::__ge__,
            p::Func::plain(&Decimal___ge___98__D, Decimal___ge___98__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::compare,
            p::Func::plain(
                &Decimal_compare_102__D,
                Decimal_compare_102__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::__hash__, p::Func::plain(&Decimal___hash___103__D, Decimal___hash___103__v, vec![]));
        ns.set(S::as_tuple, p::Func::plain(&Decimal_as_tuple_104__D, Decimal_as_tuple_104__v, vec![]));
        ns.set(
            S::as_integer_ratio,
            p::Func::plain(&Decimal_as_integer_ratio_105__D, Decimal_as_integer_ratio_105__v, vec![]),
        );
        ns.set(S::__repr__, p::Func::plain(&Decimal___repr___109__D, Decimal___repr___109__v, vec![]));
        ns.set(
            S::__str__,
            p::Func::plain(
                &Decimal___str___110__D,
                Decimal___str___110__v,
                vec![Val::Unbound, Val::Bool(false), Val::None],
            ),
        );
        ns.set(
            S::to_eng_string,
            p::Func::plain(&Decimal_to_eng_string_111__D, Decimal_to_eng_string_111__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::__neg__,
            p::Func::plain(&Decimal___neg___112__D, Decimal___neg___112__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::__pos__,
            p::Func::plain(&Decimal___pos___113__D, Decimal___pos___113__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::__abs__,
            p::Func::plain(
                &Decimal___abs___114__D,
                Decimal___abs___114__v,
                vec![Val::Unbound, Val::Bool(true), Val::None],
            ),
        );
        ns.set(
            S::__add__,
            p::Func::plain(
                &Decimal___add___115__D,
                Decimal___add___115__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::__radd__, p::bound_in(&ns, S::__add__)?);
        ns.set(
            S::__sub__,
            p::Func::plain(
                &Decimal___sub___132__D,
                Decimal___sub___132__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__rsub__,
            p::Func::plain(
                &Decimal___rsub___133__D,
                Decimal___rsub___133__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__mul__,
            p::Func::plain(
                &Decimal___mul___134__D,
                Decimal___mul___134__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::__rmul__, p::bound_in(&ns, S::__mul__)?);
        ns.set(
            S::__truediv__,
            p::Func::plain(
                &Decimal___truediv___135__D,
                Decimal___truediv___135__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::_divide, p::Func::plain(&Decimal__divide_143__D, Decimal__divide_143__v, vec![]));
        ns.set(
            S::__rtruediv__,
            p::Func::plain(
                &Decimal___rtruediv___151__D,
                Decimal___rtruediv___151__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__divmod__,
            p::Func::plain(
                &Decimal___divmod___152__D,
                Decimal___divmod___152__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__rdivmod__,
            p::Func::plain(
                &Decimal___rdivmod___156__D,
                Decimal___rdivmod___156__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__mod__,
            p::Func::plain(
                &Decimal___mod___157__D,
                Decimal___mod___157__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__rmod__,
            p::Func::plain(
                &Decimal___rmod___158__D,
                Decimal___rmod___158__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::remainder_near,
            p::Func::plain(
                &Decimal_remainder_near_159__D,
                Decimal_remainder_near_159__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__floordiv__,
            p::Func::plain(
                &Decimal___floordiv___167__D,
                Decimal___floordiv___167__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::__rfloordiv__,
            p::Func::plain(
                &Decimal___rfloordiv___168__D,
                Decimal___rfloordiv___168__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::__float__, p::Func::plain(&Decimal___float___169__D, Decimal___float___169__v, vec![]));
        ns.set(S::__int__, p::Func::plain(&Decimal___int___170__D, Decimal___int___170__v, vec![]));
        ns.set(S::__trunc__, p::bound_in(&ns, S::__int__)?);
        ns.set(
            S::real,
            p::functools::property(Args::from([p::Func::plain(&Decimal_real_172__D, Decimal_real_172__v, vec![])]))?,
        );
        ns.set(
            S::imag,
            p::functools::property(Args::from([p::Func::plain(&Decimal_imag_173__D, Decimal_imag_173__v, vec![])]))?,
        );
        ns.set(S::conjugate, p::Func::plain(&Decimal_conjugate_174__D, Decimal_conjugate_174__v, vec![]));
        ns.set(S::__complex__, p::Func::plain(&Decimal___complex___175__D, Decimal___complex___175__v, vec![]));
        ns.set(S::_fix_nan, p::Func::plain(&Decimal__fix_nan_176__D, Decimal__fix_nan_176__v, vec![]));
        ns.set(S::_fix, p::Func::plain(&Decimal__fix_177__D, Decimal__fix_177__v, vec![]));
        ns.set(S::_round_down, p::Func::plain(&Decimal__round_down_179__D, Decimal__round_down_179__v, vec![]));
        ns.set(S::_round_up, p::Func::plain(&Decimal__round_up_180__D, Decimal__round_up_180__v, vec![]));
        ns.set(
            S::_round_half_up,
            p::Func::plain(&Decimal__round_half_up_181__D, Decimal__round_half_up_181__v, vec![]),
        );
        ns.set(
            S::_round_half_down,
            p::Func::plain(&Decimal__round_half_down_182__D, Decimal__round_half_down_182__v, vec![]),
        );
        ns.set(
            S::_round_half_even,
            p::Func::plain(&Decimal__round_half_even_183__D, Decimal__round_half_even_183__v, vec![]),
        );
        ns.set(
            S::_round_ceiling,
            p::Func::plain(&Decimal__round_ceiling_184__D, Decimal__round_ceiling_184__v, vec![]),
        );
        ns.set(S::_round_floor, p::Func::plain(&Decimal__round_floor_185__D, Decimal__round_floor_185__v, vec![]));
        ns.set(S::_round_05up, p::Func::plain(&Decimal__round_05up_186__D, Decimal__round_05up_186__v, vec![]));
        ns.set(
            S::_pick_rounding_function,
            p::construct(
                T::Dict,
                Args::default()
                    .with(S::ROUND_DOWN, p::bound_in(&ns, S::_round_down)?)
                    .with(S::ROUND_UP, p::bound_in(&ns, S::_round_up)?)
                    .with(S::ROUND_HALF_UP, p::bound_in(&ns, S::_round_half_up)?)
                    .with(S::ROUND_HALF_DOWN, p::bound_in(&ns, S::_round_half_down)?)
                    .with(S::ROUND_HALF_EVEN, p::bound_in(&ns, S::_round_half_even)?)
                    .with(S::ROUND_CEILING, p::bound_in(&ns, S::_round_ceiling)?)
                    .with(S::ROUND_FLOOR, p::bound_in(&ns, S::_round_floor)?)
                    .with(S::ROUND_05UP, p::bound_in(&ns, S::_round_05up)?),
            )?,
        );
        ns.set(
            S::__round__,
            p::Func::plain(&Decimal___round___187__D, Decimal___round___187__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::__floor__, p::Func::plain(&Decimal___floor___188__D, Decimal___floor___188__v, vec![]));
        ns.set(S::__ceil__, p::Func::plain(&Decimal___ceil___189__D, Decimal___ceil___189__v, vec![]));
        ns.set(
            S::fma,
            p::Func::plain(
                &Decimal_fma_190__D,
                Decimal_fma_190__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::_power_modulo,
            p::Func::plain(
                &Decimal__power_modulo_191__D,
                Decimal__power_modulo_191__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::_power_exact, p::Func::plain(&Decimal__power_exact_195__D, Decimal__power_exact_195__v, vec![]));
        ns.set(
            S::__pow__,
            p::Func::plain(
                &Decimal___pow___224__D,
                Decimal___pow___224__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::__rpow__,
            p::Func::plain(
                &Decimal___rpow___240__D,
                Decimal___rpow___240__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::normalize,
            p::Func::plain(&Decimal_normalize_241__D, Decimal_normalize_241__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::quantize,
            p::Func::plain(
                &Decimal_quantize_243__D,
                Decimal_quantize_243__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::same_quantum,
            p::Func::plain(
                &Decimal_same_quantum_246__D,
                Decimal_same_quantum_246__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::_rescale, p::Func::plain(&Decimal__rescale_250__D, Decimal__rescale_250__v, vec![]));
        ns.set(S::_round, p::Func::plain(&Decimal__round_252__D, Decimal__round_252__v, vec![]));
        ns.set(
            S::to_integral_exact,
            p::Func::plain(
                &Decimal_to_integral_exact_253__D,
                Decimal_to_integral_exact_253__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::to_integral_value,
            p::Func::plain(
                &Decimal_to_integral_value_254__D,
                Decimal_to_integral_value_254__v,
                vec![Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(S::to_integral, p::bound_in(&ns, S::to_integral_value)?);
        ns.set(S::sqrt, p::Func::plain(&Decimal_sqrt_255__D, Decimal_sqrt_255__v, vec![Val::Unbound, Val::None]));
        ns.set(
            S::max,
            p::Func::plain(&Decimal_max_262__D, Decimal_max_262__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::min,
            p::Func::plain(&Decimal_min_263__D, Decimal_min_263__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(S::_isinteger, p::Func::plain(&Decimal__isinteger_264__D, Decimal__isinteger_264__v, vec![]));
        ns.set(S::_iseven, p::Func::plain(&Decimal__iseven_265__D, Decimal__iseven_265__v, vec![]));
        ns.set(S::adjusted, p::Func::plain(&Decimal_adjusted_266__D, Decimal_adjusted_266__v, vec![]));
        ns.set(S::canonical, p::Func::plain(&Decimal_canonical_270__D, Decimal_canonical_270__v, vec![]));
        ns.set(
            S::compare_signal,
            p::Func::plain(
                &Decimal_compare_signal_271__D,
                Decimal_compare_signal_271__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::compare_total,
            p::Func::plain(
                &Decimal_compare_total_272__D,
                Decimal_compare_total_272__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::compare_total_mag,
            p::Func::plain(
                &Decimal_compare_total_mag_273__D,
                Decimal_compare_total_mag_273__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::copy_abs, p::Func::plain(&Decimal_copy_abs_274__D, Decimal_copy_abs_274__v, vec![]));
        ns.set(S::copy_negate, p::Func::plain(&Decimal_copy_negate_275__D, Decimal_copy_negate_275__v, vec![]));
        ns.set(
            S::copy_sign,
            p::Func::plain(
                &Decimal_copy_sign_276__D,
                Decimal_copy_sign_276__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::exp, p::Func::plain(&Decimal_exp_277__D, Decimal_exp_277__v, vec![Val::Unbound, Val::None]));
        ns.set(S::is_canonical, p::Func::plain(&Decimal_is_canonical_285__D, Decimal_is_canonical_285__v, vec![]));
        ns.set(S::is_finite, p::Func::plain(&Decimal_is_finite_286__D, Decimal_is_finite_286__v, vec![]));
        ns.set(S::is_infinite, p::Func::plain(&Decimal_is_infinite_287__D, Decimal_is_infinite_287__v, vec![]));
        ns.set(S::is_nan, p::Func::plain(&Decimal_is_nan_288__D, Decimal_is_nan_288__v, vec![]));
        ns.set(
            S::is_normal,
            p::Func::plain(&Decimal_is_normal_289__D, Decimal_is_normal_289__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::is_qnan, p::Func::plain(&Decimal_is_qnan_290__D, Decimal_is_qnan_290__v, vec![]));
        ns.set(S::is_signed, p::Func::plain(&Decimal_is_signed_291__D, Decimal_is_signed_291__v, vec![]));
        ns.set(S::is_snan, p::Func::plain(&Decimal_is_snan_292__D, Decimal_is_snan_292__v, vec![]));
        ns.set(
            S::is_subnormal,
            p::Func::plain(&Decimal_is_subnormal_293__D, Decimal_is_subnormal_293__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::is_zero, p::Func::plain(&Decimal_is_zero_294__D, Decimal_is_zero_294__v, vec![]));
        ns.set(S::_ln_exp_bound, p::Func::plain(&Decimal__ln_exp_bound_296__D, Decimal__ln_exp_bound_296__v, vec![]));
        ns.set(S::ln, p::Func::plain(&Decimal_ln_299__D, Decimal_ln_299__v, vec![Val::Unbound, Val::None]));
        ns.set(
            S::_log10_exp_bound,
            p::Func::plain(&Decimal__log10_exp_bound_304__D, Decimal__log10_exp_bound_304__v, vec![]),
        );
        ns.set(S::log10, p::Func::plain(&Decimal_log10_307__D, Decimal_log10_307__v, vec![Val::Unbound, Val::None]));
        ns.set(S::logb, p::Func::plain(&Decimal_logb_312__D, Decimal_logb_312__v, vec![Val::Unbound, Val::None]));
        ns.set(S::_islogical, p::Func::plain(&Decimal__islogical_313__D, Decimal__islogical_313__v, vec![]));
        ns.set(S::_fill_logical, p::Func::plain(&Decimal__fill_logical_317__D, Decimal__fill_logical_317__v, vec![]));
        ns.set(
            S::logical_and,
            p::Func::plain(
                &Decimal_logical_and_318__D,
                Decimal_logical_and_318__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::logical_invert,
            p::Func::plain(
                &Decimal_logical_invert_328__D,
                Decimal_logical_invert_328__v,
                vec![Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::logical_or,
            p::Func::plain(
                &Decimal_logical_or_329__D,
                Decimal_logical_or_329__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::logical_xor,
            p::Func::plain(
                &Decimal_logical_xor_339__D,
                Decimal_logical_xor_339__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::max_mag,
            p::Func::plain(
                &Decimal_max_mag_349__D,
                Decimal_max_mag_349__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::min_mag,
            p::Func::plain(
                &Decimal_min_mag_350__D,
                Decimal_min_mag_350__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::next_minus,
            p::Func::plain(&Decimal_next_minus_351__D, Decimal_next_minus_351__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::next_plus,
            p::Func::plain(&Decimal_next_plus_352__D, Decimal_next_plus_352__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(
            S::next_toward,
            p::Func::plain(
                &Decimal_next_toward_353__D,
                Decimal_next_toward_353__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::number_class,
            p::Func::plain(&Decimal_number_class_354__D, Decimal_number_class_354__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::radix, p::Func::plain(&Decimal_radix_355__D, Decimal_radix_355__v, vec![]));
        ns.set(
            S::rotate,
            p::Func::plain(&Decimal_rotate_356__D, Decimal_rotate_356__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::scaleb,
            p::Func::plain(&Decimal_scaleb_360__D, Decimal_scaleb_360__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::shift,
            p::Func::plain(&Decimal_shift_363__D, Decimal_shift_363__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(S::__reduce__, p::Func::plain(&Decimal___reduce___367__D, Decimal___reduce___367__v, vec![]));
        ns.set(S::__copy__, p::Func::plain(&Decimal___copy___368__D, Decimal___copy___368__v, vec![]));
        ns.set(S::__deepcopy__, p::Func::plain(&Decimal___deepcopy___369__D, Decimal___deepcopy___369__v, vec![]));
        ns.set(
            S::__format__,
            p::Func::plain(
                &Decimal___format___370__D,
                Decimal___format___370__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        let made = p::build_class("Decimal", "Decimal", __NAME, vec![__k(56)], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    p::call_method(&crate::numbers::g__Number()?, S::register, Args::from([__g(41)?]))?;
    __set(42, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_ContextManager___init___377__D, _ContextManager___init___377__v, vec![]));
        ns.set(
            S::__enter__,
            p::Func::plain(&_ContextManager___enter___379__D, _ContextManager___enter___379__v, vec![]),
        );
        ns.set(S::__exit__, p::Func::plain(&_ContextManager___exit___381__D, _ContextManager___exit___381__v, vec![]));
        let made = p::build_class("_ContextManager", "_ContextManager", __NAME, vec![__k(56)], ns)?;
        made
    });
    __set(43, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Context___init___382__D,
                Context___init___382__v,
                vec![
                    Val::Unbound,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                ],
            ),
        );
        ns.set(
            S::_set_integer_check,
            p::Func::plain(&Context__set_integer_check_406__D, Context__set_integer_check_406__v, vec![]),
        );
        ns.set(
            S::_set_signal_dict,
            p::Func::plain(&Context__set_signal_dict_407__D, Context__set_signal_dict_407__v, vec![]),
        );
        ns.set(S::__setattr__, p::Func::plain(&Context___setattr___414__D, Context___setattr___414__v, vec![]));
        ns.set(S::__delattr__, p::Func::plain(&Context___delattr___415__D, Context___delattr___415__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&Context___reduce___416__D, Context___reduce___416__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&Context___repr___427__D, Context___repr___427__v, vec![]));
        ns.set(S::clear_flags, p::Func::plain(&Context_clear_flags_438__D, Context_clear_flags_438__v, vec![]));
        ns.set(S::clear_traps, p::Func::plain(&Context_clear_traps_443__D, Context_clear_traps_443__v, vec![]));
        ns.set(S::_shallow_copy, p::Func::plain(&Context__shallow_copy_448__D, Context__shallow_copy_448__v, vec![]));
        ns.set(S::copy, p::Func::plain(&Context_copy_449__D, Context_copy_449__v, vec![]));
        ns.set(S::__copy__, p::bound_in(&ns, S::copy)?);
        ns.set(
            S::_raise_error,
            p::Func::plain(
                &Context__raise_error_450__D,
                Context__raise_error_450__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::Unbound],
            ),
        );
        ns.set(
            S::_ignore_all_flags,
            p::Func::plain(&Context__ignore_all_flags_454__D, Context__ignore_all_flags_454__v, vec![]),
        );
        ns.set(S::_ignore_flags, p::Func::plain(&Context__ignore_flags_456__D, Context__ignore_flags_456__v, vec![]));
        ns.set(S::_regard_flags, p::Func::plain(&Context__regard_flags_458__D, Context__regard_flags_458__v, vec![]));
        ns.set(S::__hash__, Val::None);
        ns.set(S::Etiny, p::Func::plain(&Context_Etiny_462__D, Context_Etiny_462__v, vec![]));
        ns.set(S::Etop, p::Func::plain(&Context_Etop_463__D, Context_Etop_463__v, vec![]));
        ns.set(S::_set_rounding, p::Func::plain(&Context__set_rounding_464__D, Context__set_rounding_464__v, vec![]));
        ns.set(
            S::create_decimal,
            p::Func::plain(&Context_create_decimal_466__D, Context_create_decimal_466__v, vec![Val::Unbound, __k(65)]),
        );
        ns.set(
            S::create_decimal_from_float,
            p::Func::plain(&Context_create_decimal_from_float_467__D, Context_create_decimal_from_float_467__v, vec![]),
        );
        ns.set(S::abs, p::Func::plain(&Context_abs_468__D, Context_abs_468__v, vec![]));
        ns.set(S::add, p::Func::plain(&Context_add_469__D, Context_add_469__v, vec![]));
        ns.set(S::_apply, p::Func::plain(&Context__apply_470__D, Context__apply_470__v, vec![]));
        ns.set(S::canonical, p::Func::plain(&Context_canonical_471__D, Context_canonical_471__v, vec![]));
        ns.set(S::compare, p::Func::plain(&Context_compare_472__D, Context_compare_472__v, vec![]));
        ns.set(
            S::compare_signal,
            p::Func::plain(&Context_compare_signal_473__D, Context_compare_signal_473__v, vec![]),
        );
        ns.set(S::compare_total, p::Func::plain(&Context_compare_total_474__D, Context_compare_total_474__v, vec![]));
        ns.set(
            S::compare_total_mag,
            p::Func::plain(&Context_compare_total_mag_475__D, Context_compare_total_mag_475__v, vec![]),
        );
        ns.set(S::copy_abs, p::Func::plain(&Context_copy_abs_476__D, Context_copy_abs_476__v, vec![]));
        ns.set(S::copy_decimal, p::Func::plain(&Context_copy_decimal_477__D, Context_copy_decimal_477__v, vec![]));
        ns.set(S::copy_negate, p::Func::plain(&Context_copy_negate_478__D, Context_copy_negate_478__v, vec![]));
        ns.set(S::copy_sign, p::Func::plain(&Context_copy_sign_479__D, Context_copy_sign_479__v, vec![]));
        ns.set(S::divide, p::Func::plain(&Context_divide_480__D, Context_divide_480__v, vec![]));
        ns.set(S::divide_int, p::Func::plain(&Context_divide_int_481__D, Context_divide_int_481__v, vec![]));
        ns.set(S::divmod, p::Func::plain(&Context_divmod_482__D, Context_divmod_482__v, vec![]));
        ns.set(S::exp, p::Func::plain(&Context_exp_483__D, Context_exp_483__v, vec![]));
        ns.set(S::fma, p::Func::plain(&Context_fma_484__D, Context_fma_484__v, vec![]));
        ns.set(S::is_canonical, p::Func::plain(&Context_is_canonical_485__D, Context_is_canonical_485__v, vec![]));
        ns.set(S::is_finite, p::Func::plain(&Context_is_finite_486__D, Context_is_finite_486__v, vec![]));
        ns.set(S::is_infinite, p::Func::plain(&Context_is_infinite_487__D, Context_is_infinite_487__v, vec![]));
        ns.set(S::is_nan, p::Func::plain(&Context_is_nan_488__D, Context_is_nan_488__v, vec![]));
        ns.set(S::is_normal, p::Func::plain(&Context_is_normal_489__D, Context_is_normal_489__v, vec![]));
        ns.set(S::is_qnan, p::Func::plain(&Context_is_qnan_490__D, Context_is_qnan_490__v, vec![]));
        ns.set(S::is_signed, p::Func::plain(&Context_is_signed_491__D, Context_is_signed_491__v, vec![]));
        ns.set(S::is_snan, p::Func::plain(&Context_is_snan_492__D, Context_is_snan_492__v, vec![]));
        ns.set(S::is_subnormal, p::Func::plain(&Context_is_subnormal_493__D, Context_is_subnormal_493__v, vec![]));
        ns.set(S::is_zero, p::Func::plain(&Context_is_zero_494__D, Context_is_zero_494__v, vec![]));
        ns.set(S::ln, p::Func::plain(&Context_ln_495__D, Context_ln_495__v, vec![]));
        ns.set(S::log10, p::Func::plain(&Context_log10_496__D, Context_log10_496__v, vec![]));
        ns.set(S::logb, p::Func::plain(&Context_logb_497__D, Context_logb_497__v, vec![]));
        ns.set(S::logical_and, p::Func::plain(&Context_logical_and_498__D, Context_logical_and_498__v, vec![]));
        ns.set(
            S::logical_invert,
            p::Func::plain(&Context_logical_invert_499__D, Context_logical_invert_499__v, vec![]),
        );
        ns.set(S::logical_or, p::Func::plain(&Context_logical_or_500__D, Context_logical_or_500__v, vec![]));
        ns.set(S::logical_xor, p::Func::plain(&Context_logical_xor_501__D, Context_logical_xor_501__v, vec![]));
        ns.set(S::max, p::Func::plain(&Context_max_502__D, Context_max_502__v, vec![]));
        ns.set(S::max_mag, p::Func::plain(&Context_max_mag_503__D, Context_max_mag_503__v, vec![]));
        ns.set(S::min, p::Func::plain(&Context_min_504__D, Context_min_504__v, vec![]));
        ns.set(S::min_mag, p::Func::plain(&Context_min_mag_505__D, Context_min_mag_505__v, vec![]));
        ns.set(S::minus, p::Func::plain(&Context_minus_506__D, Context_minus_506__v, vec![]));
        ns.set(S::multiply, p::Func::plain(&Context_multiply_507__D, Context_multiply_507__v, vec![]));
        ns.set(S::next_minus, p::Func::plain(&Context_next_minus_508__D, Context_next_minus_508__v, vec![]));
        ns.set(S::next_plus, p::Func::plain(&Context_next_plus_509__D, Context_next_plus_509__v, vec![]));
        ns.set(S::next_toward, p::Func::plain(&Context_next_toward_510__D, Context_next_toward_510__v, vec![]));
        ns.set(S::normalize, p::Func::plain(&Context_normalize_511__D, Context_normalize_511__v, vec![]));
        ns.set(S::number_class, p::Func::plain(&Context_number_class_512__D, Context_number_class_512__v, vec![]));
        ns.set(S::plus, p::Func::plain(&Context_plus_513__D, Context_plus_513__v, vec![]));
        ns.set(
            S::power,
            p::Func::plain(
                &Context_power_514__D,
                Context_power_514__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None],
            ),
        );
        ns.set(S::quantize, p::Func::plain(&Context_quantize_515__D, Context_quantize_515__v, vec![]));
        ns.set(S::radix, p::Func::plain(&Context_radix_516__D, Context_radix_516__v, vec![]));
        ns.set(S::remainder, p::Func::plain(&Context_remainder_517__D, Context_remainder_517__v, vec![]));
        ns.set(
            S::remainder_near,
            p::Func::plain(&Context_remainder_near_518__D, Context_remainder_near_518__v, vec![]),
        );
        ns.set(S::rotate, p::Func::plain(&Context_rotate_519__D, Context_rotate_519__v, vec![]));
        ns.set(S::same_quantum, p::Func::plain(&Context_same_quantum_520__D, Context_same_quantum_520__v, vec![]));
        ns.set(S::scaleb, p::Func::plain(&Context_scaleb_521__D, Context_scaleb_521__v, vec![]));
        ns.set(S::shift, p::Func::plain(&Context_shift_522__D, Context_shift_522__v, vec![]));
        ns.set(S::sqrt, p::Func::plain(&Context_sqrt_523__D, Context_sqrt_523__v, vec![]));
        ns.set(S::subtract, p::Func::plain(&Context_subtract_524__D, Context_subtract_524__v, vec![]));
        ns.set(S::to_eng_string, p::Func::plain(&Context_to_eng_string_525__D, Context_to_eng_string_525__v, vec![]));
        ns.set(S::to_sci_string, p::Func::plain(&Context_to_sci_string_526__D, Context_to_sci_string_526__v, vec![]));
        ns.set(
            S::to_integral_exact,
            p::Func::plain(&Context_to_integral_exact_527__D, Context_to_integral_exact_527__v, vec![]),
        );
        ns.set(
            S::to_integral_value,
            p::Func::plain(&Context_to_integral_value_528__D, Context_to_integral_value_528__v, vec![]),
        );
        ns.set(S::to_integral, p::bound_in(&ns, S::to_integral_value)?);
        let made = p::build_class("Context", "Context", __NAME, vec![__k(56)], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    __set(44, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(195));
        ns.set(
            S::__init__,
            p::Func::plain(&_WorkRep___init___529__D, _WorkRep___init___529__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::__repr__, p::Func::plain(&_WorkRep___repr___539__D, _WorkRep___repr___539__v, vec![]));
        let made = p::build_class("_WorkRep", "_WorkRep", __NAME, vec![__k(56)], ns)?;
        made
    });
    __set(45, p::attr(&__k(87), S::bit_length)?);
    __set(46, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_Log10Memoize___init___557__D, _Log10Memoize___init___557__v, vec![]));
        ns.set(S::getdigits, p::Func::plain(&_Log10Memoize_getdigits_559__D, _Log10Memoize_getdigits_559__v, vec![]));
        let made = p::build_class("_Log10Memoize", "_Log10Memoize", __NAME, vec![__k(56)], ns)?;
        made
    });
    __set(47, p::attr(&p::call(&__g(46)?, Args::default())?, S::getdigits)?);
    __set(70, {
        let mut d578_ = p::Dict::with_capacity(9);
        d578_.insert(__k(125), Val::Int(100i64))?;
        d578_.insert(__k(200), Val::Int(70i64))?;
        d578_.insert(__k(201), Val::Int(53i64))?;
        d578_.insert(__k(202), Val::Int(40i64))?;
        d578_.insert(__k(203), Val::Int(31i64))?;
        d578_.insert(__k(204), Val::Int(23i64))?;
        d578_.insert(__k(205), Val::Int(16i64))?;
        d578_.insert(__k(206), Val::Int(10i64))?;
        d578_.insert(__k(44), Val::Int(5i64))?;
        Val::dict(d578_)
    });
    __set(
        48,
        p::call(
            &__g(43)?,
            Args::default()
                .with(S::prec, Val::Int(28i64))
                .with(S::rounding, __g(9)?)
                .with(S::traps, Val::list(vec![__g(25)?, __g(32)?, __g(23)?]))
                .with(S::flags, Val::list(vec![]))
                .with(S::Emax, Val::Int(999999i64))
                .with(S::Emin, Val::Int((-999999i64)))
                .with(S::capitals, Val::Int(1i64))
                .with(S::clamp, Val::Int(0i64)),
        )?,
    );
    __set(
        49,
        p::call(
            &__g(43)?,
            Args::default()
                .with(S::prec, Val::Int(9i64))
                .with(S::rounding, __g(8)?)
                .with(S::traps, Val::list(vec![__g(25)?, __g(32)?, __g(23)?, __g(22)?, __g(33)?]))
                .with(S::flags, Val::list(vec![])),
        )?,
    );
    __set(
        50,
        p::call(
            &__g(43)?,
            Args::default()
                .with(S::prec, Val::Int(9i64))
                .with(S::rounding, __g(9)?)
                .with(S::traps, Val::list(vec![]))
                .with(S::flags, Val::list(vec![])),
        )?,
    );
    __set(51, p::re::module());
    __set(
        52,
        p::attr(
            &p::call_method(
                &__g(51)?,
                S::compile,
                Args::from([
                    __k(208),
                    p::bitor(&p::attr(&__g(51)?, S::VERBOSE)?, &p::attr(&__g(51)?, S::IGNORECASE)?)?,
                ]),
            )?,
            S::r#match,
        )?,
    );
    __set(53, p::attr(&p::call_method(&__g(51)?, S::compile, Args::from([__k(209)]))?, S::r#match)?);
    __set(54, p::attr(&p::call_method(&__g(51)?, S::compile, Args::from([__k(210)]))?, S::r#match)?);
    __set(
        55,
        p::call_method(
            &__g(51)?,
            S::compile,
            Args::from([__k(211), p::bitor(&p::attr(&__g(51)?, S::VERBOSE)?, &p::attr(&__g(51)?, S::DOTALL)?)?]),
        )?,
    );
    __set(51, Val::Unbound);
    let r581_: R<()> = 'try580_: {
        #[allow(unreachable_code)]
        Ok(())
    };
    match r581_ {
        Ok(()) => {}
        Err(e582_) => {
            if e582_.is(T::ImportError) {
            } else {
                return Err(e582_);
            }
        }
    }
    __set(56, p::call(&__g(41)?, Args::from([__k(236)]))?);
    __set(57, p::call(&__g(41)?, Args::from([__k(237)]))?);
    __set(58, p::call(&__g(41)?, Args::from([__k(93)]))?);
    __set(59, p::call(&__g(41)?, Args::from([Val::Int(0i64)]))?);
    __set(60, p::call(&__g(41)?, Args::from([Val::Int(1i64)]))?);
    __set(61, p::call(&__g(41)?, Args::from([Val::Int((-1i64))]))?);
    __set(62, Val::tuple([__g(56)?, __g(57)?]));
    __set(63, p::attr(&p::attr(&__g(5)?, S::hash_info)?, S::modulus)?);
    __set(64, p::attr(&p::attr(&__g(5)?, S::hash_info)?, S::inf)?);
    __set(65, p::attr(&p::attr(&__g(5)?, S::hash_info)?, S::nan)?);
    __set(66, p::call(&__k(86), Args::from([Val::Int(10i64), p::sub(&__g(63)?, 2i64)?, __g(63)?]))?);
    __set(5, Val::Unbound);
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1, __part2])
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
pub fn g____xname__() -> R {
    __g(1)
}
pub fn g____name__() -> R {
    __g(2)
}
pub fn g____version__() -> R {
    __g(3)
}
pub fn g____libmpdec_version__() -> R {
    __g(4)
}
pub fn g__sys() -> R {
    __g(5)
}
pub fn g__DecimalTuple() -> R {
    __g(6)
}
pub fn g__ROUND_DOWN() -> R {
    __g(7)
}
pub fn g__ROUND_HALF_UP() -> R {
    __g(8)
}
pub fn g__ROUND_HALF_EVEN() -> R {
    __g(9)
}
pub fn g__ROUND_CEILING() -> R {
    __g(10)
}
pub fn g__ROUND_FLOOR() -> R {
    __g(11)
}
pub fn g__ROUND_UP() -> R {
    __g(12)
}
pub fn g__ROUND_HALF_DOWN() -> R {
    __g(13)
}
pub fn g__ROUND_05UP() -> R {
    __g(14)
}
pub fn g__HAVE_THREADS() -> R {
    __g(15)
}
pub fn g__HAVE_CONTEXTVAR() -> R {
    __g(16)
}
pub fn g__MAX_PREC() -> R {
    __g(17)
}
pub fn g__MAX_EMAX() -> R {
    __g(18)
}
pub fn g__MIN_EMIN() -> R {
    __g(19)
}
pub fn g__MIN_ETINY() -> R {
    __g(20)
}
pub fn g__DecimalException() -> R {
    __g(21)
}
pub fn g__Clamped() -> R {
    __g(22)
}
pub fn g__InvalidOperation() -> R {
    __g(23)
}
pub fn g__ConversionSyntax() -> R {
    __g(24)
}
pub fn g__DivisionByZero() -> R {
    __g(25)
}
pub fn g__DivisionImpossible() -> R {
    __g(26)
}
pub fn g__DivisionUndefined() -> R {
    __g(27)
}
pub fn g__Inexact() -> R {
    __g(28)
}
pub fn g__InvalidContext() -> R {
    __g(29)
}
pub fn g__Rounded() -> R {
    __g(30)
}
pub fn g__Subnormal() -> R {
    __g(31)
}
pub fn g__Overflow() -> R {
    __g(32)
}
pub fn g__Underflow() -> R {
    __g(33)
}
pub fn g__FloatOperation() -> R {
    __g(34)
}
pub fn g___signals() -> R {
    __g(35)
}
pub fn g___condition_map() -> R {
    __g(36)
}
pub fn g___rounding_modes() -> R {
    __g(37)
}
pub fn g__contextvars() -> R {
    __g(38)
}
pub fn g___current_context_var() -> R {
    __g(39)
}
pub fn g___context_attributes() -> R {
    __g(40)
}
pub fn g__Decimal() -> R {
    __g(41)
}
pub fn g___ContextManager() -> R {
    __g(42)
}
pub fn g__Context() -> R {
    __g(43)
}
pub fn g___WorkRep() -> R {
    __g(44)
}
pub fn g___nbits() -> R {
    __g(45)
}
pub fn g___Log10Memoize() -> R {
    __g(46)
}
pub fn g___log10_digits() -> R {
    __g(47)
}
pub fn g__DefaultContext() -> R {
    __g(48)
}
pub fn g__BasicContext() -> R {
    __g(49)
}
pub fn g__ExtendedContext() -> R {
    __g(50)
}
pub fn g__re() -> R {
    __g(51)
}
pub fn g___parser() -> R {
    __g(52)
}
pub fn g___all_zeros() -> R {
    __g(53)
}
pub fn g___exact_half() -> R {
    __g(54)
}
pub fn g___parse_format_specifier_regex() -> R {
    __g(55)
}
pub fn g___Infinity() -> R {
    __g(56)
}
pub fn g___NegativeInfinity() -> R {
    __g(57)
}
pub fn g___NaN() -> R {
    __g(58)
}
pub fn g___Zero() -> R {
    __g(59)
}
pub fn g___One() -> R {
    __g(60)
}
pub fn g___NegativeOne() -> R {
    __g(61)
}
pub fn g___SignedInfinity() -> R {
    __g(62)
}
pub fn g___PyHASH_MODULUS() -> R {
    __g(63)
}
pub fn g___PyHASH_INF() -> R {
    __g(64)
}
pub fn g___PyHASH_NAN() -> R {
    __g(65)
}
pub fn g___PyHASH_10INV() -> R {
    __g(66)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_math" => p::math::module(),
        "_numbers" => crate::numbers::module(),
        "_namedtuple" => __k(238),
        "getcontext" => getcontext__f(),
        "setcontext" => setcontext__f(),
        "localcontext" => localcontext__f(),
        "_dec_from_triple" => _dec_from_triple__f(),
        "_normalize" => _normalize__f(),
        "_decimal_lshift_exact" => _decimal_lshift_exact__f(),
        "_sqrt_nearest" => _sqrt_nearest__f(),
        "_rshift_nearest" => _rshift_nearest__f(),
        "_div_nearest" => _div_nearest__f(),
        "_ilog" => _ilog__f(),
        "_dlog10" => _dlog10__f(),
        "_dlog" => _dlog__f(),
        "_iexp" => _iexp__f(),
        "_dexp" => _dexp__f(),
        "_dpower" => _dpower__f(),
        "_log10_lb" => _log10_lb__f(),
        "_convert_other" => _convert_other__f(),
        "_convert_for_comparison" => _convert_for_comparison__f(),
        "_locale" => __k(239),
        "_parse_format_specifier" => _parse_format_specifier__f(),
        "_format_align" => _format_align__f(),
        "_group_lengths" => _group_lengths__f(),
        "_insert_thousands_sep" => _insert_thousands_sep__f(),
        "_format_sign" => _format_sign__f(),
        "_format_number" => _format_number__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(92); static __K: p::Globals = p::Globals::new(240); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Decimal"),
    || Val::str("Context"),
    || Val::str("DecimalTuple"),
    || Val::str("DefaultContext"),
    || Val::str("BasicContext"),
    || Val::str("ExtendedContext"),
    || Val::str("DecimalException"),
    || Val::str("Clamped"),
    || Val::str("InvalidOperation"),
    || Val::str("DivisionByZero"),
    || Val::str("Inexact"),
    || Val::str("Rounded"),
    || Val::str("Subnormal"),
    || Val::str("Overflow"),
    || Val::str("Underflow"),
    || Val::str("FloatOperation"),
    || Val::str("DivisionImpossible"),
    || Val::str("InvalidContext"),
    || Val::str("ConversionSyntax"),
    || Val::str("DivisionUndefined"),
    || Val::str("ROUND_DOWN"),
    || Val::str("ROUND_HALF_UP"),
    || Val::str("ROUND_HALF_EVEN"),
    || Val::str("ROUND_CEILING"),
    || Val::str("ROUND_FLOOR"),
    || Val::str("ROUND_UP"),
    || Val::str("ROUND_HALF_DOWN"),
    || Val::str("ROUND_05UP"),
    || Val::str("setcontext"),
    || Val::str("getcontext"),
    || Val::str("localcontext"),
    || Val::str("MAX_PREC"),
    || Val::str("MAX_EMAX"),
    || Val::str("MIN_EMIN"),
    || Val::str("MIN_ETINY"),
    || Val::str("HAVE_THREADS"),
    || Val::str("HAVE_CONTEXTVAR"),
    || Val::str("decimal"),
    || Val::str("1.70"),
    || Val::str("2.4.2"),
    || Val::str("sign digits exponent"),
    || p::tval(T::ArithmeticError),
    || Val::str("n"),
    || p::tval(T::ZeroDivisionError),
    || Val::str("9"),
    || p::tval(T::TypeError),
    || Val::str("decimal_context"),
    || Val::str("prec"),
    || Val::str("Emin"),
    || Val::str("Emax"),
    || Val::str("capitals"),
    || Val::str("clamp"),
    || Val::str("rounding"),
    || Val::str("flags"),
    || Val::str("traps"),
    || p::builtins::function(S::setattr).unwrap_or_default(),
    || p::tval(T::Object),
    || Val::tuple([Val::str("_exp"), Val::str("_int"), Val::str("_sign"), Val::str("_is_special")]),
    || Val::str("_"),
    || Val::str(""),
    || Val::str("Invalid literal for Decimal: %r"),
    || Val::str("sign"),
    || Val::str("int"),
    || Val::str("frac"),
    || Val::str("exp"),
    || Val::str("0"),
    || Val::str("diag"),
    || Val::str("signal"),
    || Val::str("N"),
    || Val::str("F"),
    || {
        Val::str(
            "Invalid tuple size in creation of Decimal from list or tuple.  The list or tuple should have exactly three elements.",
        )
    },
    || Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
    || {
        Val::str(
            "Invalid sign.  The first value in the tuple should be an integer; either 0 for a positive number or 1 for a negative number.",
        )
    },
    || Val::str("The second value in the tuple must be composed of integers in the range 0 through 9."),
    || Val::tuple([Val::str("n"), Val::str("N")]),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::tval(T::Str),
    || Val::str("The third value in the tuple must be an integer, or one of the strings 'F', 'n', 'N'."),
    || Val::str("strict semantics for mixing floats and Decimals are enabled"),
    || Val::str("Cannot convert %r to Decimal"),
    || Val::str("argument must be int or float."),
    || p::tval(T::ClassMethod),
    || Val::str("sNaN"),
    || Val::str("comparison involving sNaN"),
    || Val::str("comparison involving NaN"),
    || Val::str("Cannot hash a signaling NaN value."),
    || p::builtins::function(S::pow).unwrap_or_default(),
    || p::tval(T::Int),
    || Val::str("cannot convert NaN to integer ratio"),
    || Val::str("cannot convert Infinity to integer ratio"),
    || Val::str("Decimal('%s')"),
    || Val::str("-"),
    || Val::str("Infinity"),
    || Val::str("NaN"),
    || Val::str("."),
    || Val::str("e"),
    || Val::str("E"),
    || Val::str("%+d"),
    || Val::str("-INF + INF"),
    || Val::str("(+-)INF * 0"),
    || Val::str("0 * (+-)INF"),
    || Val::str("(+-)INF/(+-)INF"),
    || Val::str("Division by infinity"),
    || Val::str("0 / 0"),
    || Val::str("x / 0"),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || Val::str("quotient too large in //, % or divmod"),
    || Val::str("divmod(INF, INF)"),
    || Val::str("INF % x"),
    || Val::str("divmod(0, 0)"),
    || Val::str("x // 0"),
    || Val::str("x % 0"),
    || Val::str("0 % 0"),
    || Val::str("remainder_near(infinity, x)"),
    || Val::str("remainder_near(x, 0)"),
    || Val::str("remainder_near(0, 0)"),
    || Val::str("INF // INF"),
    || Val::str("0 // 0"),
    || Val::str("Cannot convert signaling NaN to float"),
    || Val::str("-nan"),
    || Val::str("nan"),
    || Val::str("cannot convert NaN to integer"),
    || Val::str("cannot convert Infinity to integer"),
    || p::tval(T::Property),
    || Val::str("above Emax"),
    || Val::str("1"),
    || Val::str("56789"),
    || Val::str("02468"),
    || Val::str("05"),
    || Val::str("Second argument to round should be integral"),
    || Val::str("cannot round a NaN"),
    || Val::str("cannot round an infinity"),
    || Val::str("INF * 0 in fma"),
    || Val::str("0 * INF in fma"),
    || Val::str("pow() 3rd argument not allowed unless all arguments are integers"),
    || Val::str("pow() 2nd argument cannot be negative when 3rd argument specified"),
    || Val::str("pow() 3rd argument cannot be 0"),
    || Val::str("insufficient precision: pow() 3rd argument must not have more than precision digits"),
    || Val::str("at least one of pow() 1st argument and 2nd argument must be nonzero; 0**0 is not defined"),
    || Val::tuple([Val::Int(2i64), Val::Int(4i64), Val::Int(6i64), Val::Int(8i64)]),
    || Val::str("0 ** 0"),
    || Val::str("x ** y with x negative and y not an integer"),
    || Val::str("quantize with one INF"),
    || Val::str("target exponent out of bounds in quantize"),
    || Val::str("exponent of quantize result too large for current context"),
    || Val::str("quantize result has too many digits for current context"),
    || Val::str("argument should be at least 1 in _round"),
    || Val::str("sqrt(-x), x > 0"),
    || Val::str("ln of a negative value"),
    || Val::str("231"),
    || Val::str("log10 of a negative value"),
    || Val::str("logb(0)"),
    || Val::str("01"),
    || Val::str("Infinite result from next_toward"),
    || Val::str("+Infinity"),
    || Val::str("-Infinity"),
    || Val::str("-Zero"),
    || Val::str("+Zero"),
    || Val::str("-Subnormal"),
    || Val::str("+Subnormal"),
    || Val::str("-Normal"),
    || Val::str("+Normal"),
    || Val::str("type"),
    || Val::str("%"),
    || Val::str("g"),
    || Val::str("G"),
    || Val::str("precision"),
    || Val::str("eE"),
    || Val::str("fF%"),
    || Val::str("gG"),
    || Val::str("no_neg_0"),
    || p::tval(T::Dict),
    || Val::str("%s must be an integer"),
    || Val::str("%s must be in [%s, %d]. got: %s"),
    || Val::str("%s must be in [%d, %s]. got: %s"),
    || Val::str("%s must be in [%d, %d]. got %s"),
    || Val::str("%s must be a signal dict"),
    || Val::str("%s is not a valid signal dict"),
    || Val::str("inf"),
    || Val::str("-inf"),
    || Val::str("%s: invalid rounding mode"),
    || Val::str("'decimal.Context' object has no attribute '%s'"),
    || Val::str("%s cannot be deleted"),
    || {
        Val::str(
            "Context(prec=%(prec)d, rounding=%(rounding)s, Emin=%(Emin)d, Emax=%(Emax)d, capitals=%(capitals)d, clamp=%(clamp)d",
        )
    },
    || Val::str("flags=["),
    || Val::str("]"),
    || Val::str("traps=["),
    || Val::str(")"),
    || p::tval(T::Tuple),
    || p::tval(T::List),
    || Val::str("trailing or leading whitespace and underscores are not permitted."),
    || Val::str("diagnostic info too long in NaN"),
    || Val::str("Unable to convert %s to Decimal"),
    || Val::str("canonical requires a Decimal as an argument."),
    || Val::str("is_canonical requires a Decimal as an argument."),
    || Val::tuple([Val::str("sign"), Val::str("int"), Val::str("exp")]),
    || Val::str("(%r, %r, %r)"),
    || Val::str("Both arguments to _sqrt_nearest should be positive."),
    || Val::str("23025850929940456840179914546843642076011014886"),
    || Val::str("p should be nonnegative"),
    || Val::str("2"),
    || Val::str("3"),
    || Val::str("4"),
    || Val::str("5"),
    || Val::str("6"),
    || Val::str("7"),
    || Val::str("8"),
    || Val::str("The argument to _log10_lb should be nonnegative."),
    || {
        Val::str(
            "        # A numeric string consists of:\n#    \\s*\n    (?P<sign>[-+])?              # an optional sign, followed by either...\n    (\n        (?=\\d|\\.\\d)              # ...a number (with at least one digit)\n        (?P<int>\\d*)             # having a (possibly empty) integer part\n        (\\.(?P<frac>\\d*))?       # followed by an optional fractional part\n        (E(?P<exp>[-+]?\\d+))?    # followed by an optional exponent, or...\n    |\n        Inf(inity)?              # ...an infinity, or...\n    |\n        (?P<signal>s)?           # ...an (optionally signaling)\n        NaN                      # NaN\n        (?P<diag>\\d*)            # with (possibly empty) diagnostic info.\n    )\n#    \\s*\n    \\Z\n",
        )
    },
    || Val::str("0*$"),
    || Val::str("50*$"),
    || {
        Val::str(
            "\\A\n(?:\n   (?P<fill>.)?\n   (?P<align>[<>=^])\n)?\n(?P<sign>[-+ ])?\n(?P<no_neg_0>z)?\n(?P<alt>\\#)?\n(?P<zeropad>0)?\n(?P<minimumwidth>(?!0)\\d+)?\n(?P<thousands_sep>,)?\n(?:\\.(?P<precision>0|(?!0)\\d+))?\n(?P<type>[eEfFgGn%])?\n\\Z\n",
        )
    },
    || Val::str("Invalid format specifier: "),
    || Val::str("fill"),
    || Val::str("align"),
    || Val::str("zeropad"),
    || Val::str("Fill character conflicts with '0' in format specifier: "),
    || Val::str("Alignment conflicts with '0' in format specifier: "),
    || Val::str(" "),
    || Val::str(">"),
    || Val::str("minimumwidth"),
    || Val::str("gGn"),
    || p::stub("locale.localeconv"),
    || Val::str("thousands_sep"),
    || Val::str("Explicit thousands separator conflicts with 'n' type in format specifier: "),
    || Val::str("grouping"),
    || Val::str("decimal_point"),
    || Val::str("Unrecognised alignment field"),
    || p::native_attr(&p::itertools::module(), S::chain),
    || p::stub("locale.CHAR_MAX"),
    || Val::str("unrecognised format for grouping"),
    || Val::str("group length should be positive"),
    || p::builtins::function(S::reversed).unwrap_or_default(),
    || Val::str(" +"),
    || Val::str("alt"),
    || Val::str("{0}{1:+}"),
    || Val::str("Inf"),
    || Val::str("-Inf"),
    || p::native_attr(&p::collections::module(), S::namedtuple),
    || p::stub("locale"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "__xname__",
    "__name__",
    "__version__",
    "__libmpdec_version__",
    "sys",
    "DecimalTuple",
    "ROUND_DOWN",
    "ROUND_HALF_UP",
    "ROUND_HALF_EVEN",
    "ROUND_CEILING",
    "ROUND_FLOOR",
    "ROUND_UP",
    "ROUND_HALF_DOWN",
    "ROUND_05UP",
    "HAVE_THREADS",
    "HAVE_CONTEXTVAR",
    "MAX_PREC",
    "MAX_EMAX",
    "MIN_EMIN",
    "MIN_ETINY",
    "DecimalException",
    "Clamped",
    "InvalidOperation",
    "ConversionSyntax",
    "DivisionByZero",
    "DivisionImpossible",
    "DivisionUndefined",
    "Inexact",
    "InvalidContext",
    "Rounded",
    "Subnormal",
    "Overflow",
    "Underflow",
    "FloatOperation",
    "_signals",
    "_condition_map",
    "_rounding_modes",
    "contextvars",
    "_current_context_var",
    "_context_attributes",
    "Decimal",
    "_ContextManager",
    "Context",
    "_WorkRep",
    "_nbits",
    "_Log10Memoize",
    "_log10_digits",
    "DefaultContext",
    "BasicContext",
    "ExtendedContext",
    "re",
    "_parser",
    "_all_zeros",
    "_exact_half",
    "_parse_format_specifier_regex",
    "_Infinity",
    "_NegativeInfinity",
    "_NaN",
    "_Zero",
    "_One",
    "_NegativeOne",
    "_SignedInfinity",
    "_PyHASH_MODULUS",
    "_PyHASH_INF",
    "_PyHASH_NAN",
    "_PyHASH_10INV",
    "getcontext",
    "setcontext",
    "localcontext",
    "_log10_lb.correction",
    "_dec_from_triple",
    "_normalize",
    "_decimal_lshift_exact",
    "_sqrt_nearest",
    "_rshift_nearest",
    "_div_nearest",
    "_ilog",
    "_dlog10",
    "_dlog",
    "_iexp",
    "_dexp",
    "_dpower",
    "_log10_lb",
    "_convert_other",
    "_convert_for_comparison",
    "_parse_format_specifier",
    "_format_align",
    "_group_lengths",
    "_insert_thousands_sep",
    "_format_sign",
    "_format_number",
];
pub fn lambda_4(mut args: Val) -> R {
    Ok(args.clone())
}
fn lambda_4__v(a: &mut [Val]) -> R {
    lambda_4(std::mem::take(&mut a[0]))
}
static lambda_4__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "<lambda>", module: __NAME, params: &[(S::args, p::Kind::Rest)] };
pub fn DecimalException_handle_5(mut self_: Val, mut context: Val, mut args: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DecimalException_handle_5__v(a: &mut [Val]) -> R {
    DecimalException_handle_5(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static DecimalException_handle_5__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "DecimalException.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn InvalidOperation_handle_6(mut self_: Val, mut context: Val, mut args: Val) -> R {
    let mut ans = Val::Unbound;
    if p::truthy(&args)? {
        ans = _dec_from_triple(
            p::attr(&p::at(&args, 0i64)?, S::_sign)?,
            p::attr(&p::at(&args, 0i64)?, S::_int)?,
            __k(42),
            Val::Bool(true),
        )?;
        return Ok(p::call_method(&ans, S::_fix_nan, Args::from([context.clone()]))?);
    }
    return Ok(__g(58)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn InvalidOperation_handle_6__v(a: &mut [Val]) -> R {
    InvalidOperation_handle_6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static InvalidOperation_handle_6__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "InvalidOperation.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn ConversionSyntax_handle_7(mut self_: Val, mut context: Val, mut args: Val) -> R {
    return Ok(__g(58)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ConversionSyntax_handle_7__v(a: &mut [Val]) -> R {
    ConversionSyntax_handle_7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ConversionSyntax_handle_7__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "ConversionSyntax.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn DivisionByZero_handle_8(mut self_: Val, mut context: Val, mut sign: Val, mut args: Val) -> R {
    return Ok(p::getitem(&__g(62)?, &sign)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DivisionByZero_handle_8__v(a: &mut [Val]) -> R {
    DivisionByZero_handle_8(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static DivisionByZero_handle_8__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "DivisionByZero.handle",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::sign, p::Kind::Normal),
        (S::args, p::Kind::Rest),
    ],
};
pub fn DivisionImpossible_handle_9(mut self_: Val, mut context: Val, mut args: Val) -> R {
    return Ok(__g(58)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DivisionImpossible_handle_9__v(a: &mut [Val]) -> R {
    DivisionImpossible_handle_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static DivisionImpossible_handle_9__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "DivisionImpossible.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn DivisionUndefined_handle_10(mut self_: Val, mut context: Val, mut args: Val) -> R {
    return Ok(__g(58)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DivisionUndefined_handle_10__v(a: &mut [Val]) -> R {
    DivisionUndefined_handle_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static DivisionUndefined_handle_10__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "DivisionUndefined.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn InvalidContext_handle_11(mut self_: Val, mut context: Val, mut args: Val) -> R {
    return Ok(__g(58)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn InvalidContext_handle_11__v(a: &mut [Val]) -> R {
    InvalidContext_handle_11(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static InvalidContext_handle_11__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "InvalidContext.handle",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn Overflow_handle_12(mut self_: Val, mut context: Val, mut sign: Val, mut args: Val) -> R {
    if p::contains(&Val::tuple([__g(8)?, __g(9)?, __g(13)?, __g(12)?]), &p::attr(&context, S::rounding)?)? {
        return Ok(p::getitem(&__g(62)?, &sign)?);
    }
    if p::eq(&sign, 0i64)? {
        if p::eq(&p::attr(&context, S::rounding)?, &__g(10)?)? {
            return Ok(p::getitem(&__g(62)?, &sign)?);
        }
        return Ok(_dec_from_triple(
            sign.clone(),
            p::mul(&__k(44), &p::attr(&context, S::prec)?)?,
            p::add(&p::sub(&p::attr(&context, S::Emax)?, &p::attr(&context, S::prec)?)?, 1i64)?,
            Val::Bool(false),
        )?);
    }
    if p::eq(&sign, 1i64)? {
        if p::eq(&p::attr(&context, S::rounding)?, &__g(11)?)? {
            return Ok(p::getitem(&__g(62)?, &sign)?);
        }
        return Ok(_dec_from_triple(
            sign.clone(),
            p::mul(&__k(44), &p::attr(&context, S::prec)?)?,
            p::add(&p::sub(&p::attr(&context, S::Emax)?, &p::attr(&context, S::prec)?)?, 1i64)?,
            Val::Bool(false),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Overflow_handle_12__v(a: &mut [Val]) -> R {
    Overflow_handle_12(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Overflow_handle_12__D: p::FnDef = p::FnDef {
    name: "handle",
    qualname: "Overflow.handle",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::sign, p::Kind::Normal),
        (S::args, p::Kind::Rest),
    ],
};
pub fn getcontext() -> R {
    let mut context = Val::Unbound;
    let r15_: R<()> = 'try14_: {
        return Ok(p::t!('try14_, p::call_method(&p::t!('try14_, __g(39)), S::get, Args::default())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r15_ {
        Ok(()) => {}
        Err(e16_) => {
            if e16_.is(T::LookupError) {
                context = p::call(&__g(43)?, Args::default())?;
                p::call_method(&__g(39)?, S::set, Args::from([context.clone()]))?;
                return Ok(context.clone());
            } else {
                return Err(e16_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getcontext__v(a: &mut [Val]) -> R {
    getcontext()
}
static getcontext__D: p::FnDef = p::FnDef { name: "getcontext", qualname: "getcontext", module: __NAME, params: &[] };
pub fn getcontext__f() -> Val {
    p::cached(&__G, 67, || p::Func::plain(&getcontext__D, getcontext__v, vec![]))
}
pub fn setcontext(mut context: Val) -> R {
    if p::contains(&Val::tuple([__g(48)?, __g(49)?, __g(50)?]), &context)? {
        context = p::call_method(&context, S::copy, Args::default())?;
        p::call_method(&context, S::clear_flags, Args::default())?;
    }
    p::call_method(&__g(39)?, S::set, Args::from([context.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn setcontext__v(a: &mut [Val]) -> R {
    setcontext(std::mem::take(&mut a[0]))
}
static setcontext__D: p::FnDef =
    p::FnDef { name: "setcontext", qualname: "setcontext", module: __NAME, params: &[(S::context, p::Kind::Normal)] };
pub fn setcontext__f() -> Val {
    p::cached(&__G, 68, || p::Func::plain(&setcontext__D, setcontext__v, vec![]))
}
pub fn localcontext(mut ctx: Val, mut kwargs: Val) -> R {
    let mut ctx_manager = Val::Unbound;
    let mut key = Val::Unbound;
    let mut value = Val::Unbound;
    if ctx.is_none() {
        ctx = getcontext()?;
    }
    ctx_manager = p::call(&__g(42)?, Args::from([ctx.clone()]))?;
    let mut it17_ = p::iter(&p::call_method(&kwargs, S::items, Args::default())?)?;
    'l19_: while let Some(t18_) = it17_.next()? {
        let [t20_, t21_] = p::unpack::<2>(&t18_)?;
        key = t20_;
        value = t21_;
        if !p::contains(&__g(40)?, &key)? {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([{
                        let mut s22_ = String::new();
                        s22_.push_str("'");
                        p::piece(&mut s22_, &key, ' ', "")?;
                        s22_.push_str("' is an invalid keyword argument for this function");
                        Val::str(s22_)
                    }]),
                )?);
                return Err(e);
            }
        }
        p::call(&__k(55), Args::from([p::attr(&ctx_manager, S::new_context)?, key.clone(), value.clone()]))?;
    }
    return Ok(ctx_manager.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn localcontext__v(a: &mut [Val]) -> R {
    localcontext(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static localcontext__D: p::FnDef = p::FnDef {
    name: "localcontext",
    qualname: "localcontext",
    module: __NAME,
    params: &[(S::ctx, p::Kind::Normal), (S::kwargs, p::Kind::Keywords)],
};
pub fn localcontext__f() -> Val {
    p::cached(&__G, 69, || p::Func::plain(&localcontext__D, localcontext__v, vec![Val::None, Val::Unbound]))
}
pub fn Decimal___new___23(mut cls: Val, mut value: Val, mut context: Val) -> R {
    let mut self_ = Val::Unbound;
    let mut m = Val::Unbound;
    let mut intpart = Val::Unbound;
    let mut fracpart = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut diag = Val::Unbound;
    let mut digits = Val::Unbound;
    let mut digit = Val::Unbound;
    self_ = p::call_method(&__k(56), S::__new__, Args::from([cls.clone()]))?;
    if p::is_a(&value, T::Str) {
        m = p::call(
            &__g(52)?,
            Args::from([p::call_method(
                &p::call_method(&value, S::strip, Args::default())?,
                S::replace,
                Args::from([__k(58), __k(59)]),
            )?]),
        )?;
        if m.is_none() {
            if context.is_none() {
                context = getcontext()?;
            }
            return Ok(p::call_method(
                &context,
                S::_raise_error,
                Args::from([__g(24)?, p::modulo(&__k(60), &value)?]),
            )?);
        }
        if p::eq_str(&p::call_method(&m, S::group, Args::from([__k(61)]))?, "-")? {
            let t24_ = Val::Int(1i64);
            p::set_attr(&self_, S::_sign, t24_)?;
        } else {
            let t25_ = Val::Int(0i64);
            p::set_attr(&self_, S::_sign, t25_)?;
        }
        intpart = p::call_method(&m, S::group, Args::from([__k(62)]))?;
        if !intpart.is_none() {
            fracpart = {
                let t26_ = p::call_method(&m, S::group, Args::from([__k(63)]))?;
                if !p::truthy(&t26_)? { __k(59) } else { t26_ }
            };
            exp = p::builtins::to_int(&{
                let t27_ = p::call_method(&m, S::group, Args::from([__k(64)]))?;
                if !p::truthy(&t27_)? { __k(65) } else { t27_ }
            })?;
            let t28_ = Val::Str(p::str(&p::builtins::to_int(&p::add(&intpart, &fracpart)?)?)?);
            p::set_attr(&self_, S::_int, t28_)?;
            let t29_ = p::sub(&exp, p::len(&fracpart)?)?;
            p::set_attr(&self_, S::_exp, t29_)?;
            let t30_ = Val::Bool(false);
            p::set_attr(&self_, S::_is_special, t30_)?;
        } else {
            diag = p::call_method(&m, S::group, Args::from([__k(66)]))?;
            if !diag.is_none() {
                let t31_ = p::call_method(
                    &Val::Str(p::str(&p::builtins::to_int(&{
                        let t32_ = diag.clone();
                        if !p::truthy(&t32_)? { __k(65) } else { t32_ }
                    })?)?),
                    S::lstrip,
                    Args::from([__k(65)]),
                )?;
                p::set_attr(&self_, S::_int, t31_)?;
                if p::truthy(&p::call_method(&m, S::group, Args::from([__k(67)]))?)? {
                    let t33_ = __k(68);
                    p::set_attr(&self_, S::_exp, t33_)?;
                } else {
                    let t34_ = __k(42);
                    p::set_attr(&self_, S::_exp, t34_)?;
                }
            } else {
                let t35_ = __k(65);
                p::set_attr(&self_, S::_int, t35_)?;
                let t36_ = __k(69);
                p::set_attr(&self_, S::_exp, t36_)?;
            }
            let t37_ = Val::Bool(true);
            p::set_attr(&self_, S::_is_special, t37_)?;
        }
        return Ok(self_.clone());
    }
    if p::is_a(&value, T::Int) {
        if p::ge(&value, 0i64)? {
            let t38_ = Val::Int(0i64);
            p::set_attr(&self_, S::_sign, t38_)?;
        } else {
            let t39_ = Val::Int(1i64);
            p::set_attr(&self_, S::_sign, t39_)?;
        }
        let t40_ = Val::Int(0i64);
        p::set_attr(&self_, S::_exp, t40_)?;
        let t41_ = Val::Str(p::str(&p::builtins::abs(&value)?)?);
        p::set_attr(&self_, S::_int, t41_)?;
        let t42_ = Val::Bool(false);
        p::set_attr(&self_, S::_is_special, t42_)?;
        return Ok(self_.clone());
    }
    if p::isinstance(&value, &__g(41)?)? {
        let t43_ = p::attr(&value, S::_exp)?;
        p::set_attr(&self_, S::_exp, t43_)?;
        let t44_ = p::attr(&value, S::_sign)?;
        p::set_attr(&self_, S::_sign, t44_)?;
        let t45_ = p::attr(&value, S::_int)?;
        p::set_attr(&self_, S::_int, t45_)?;
        let t46_ = p::attr(&value, S::_is_special)?;
        p::set_attr(&self_, S::_is_special, t46_)?;
        return Ok(self_.clone());
    }
    if p::isinstance(&value, &__g(44)?)? {
        let t47_ = p::attr(&value, S::sign)?;
        p::set_attr(&self_, S::_sign, t47_)?;
        let t48_ = Val::Str(p::str(&p::attr(&value, S::int)?)?);
        p::set_attr(&self_, S::_int, t48_)?;
        let t49_ = p::builtins::to_int(&p::attr(&value, S::exp)?)?;
        p::set_attr(&self_, S::_exp, t49_)?;
        let t50_ = Val::Bool(false);
        p::set_attr(&self_, S::_is_special, t50_)?;
        return Ok(self_.clone());
    }
    if (p::is_a(&value, T::List) || p::is_a(&value, T::Tuple)) {
        if p::ne(p::len(&value)?, 3i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(70)]))?);
                return Err(e);
            }
        }
        if !(p::is_a(&p::at(&value, 0i64)?, T::Int) && p::contains(&__k(71), &p::at(&value, 0i64)?)?) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(72)]))?);
                return Err(e);
            }
        }
        let t51_ = p::at(&value, 0i64)?;
        p::set_attr(&self_, S::_sign, t51_)?;
        if p::eq_str(&p::at(&value, 2i64)?, "F")? {
            let t52_ = __k(65);
            p::set_attr(&self_, S::_int, t52_)?;
            let t53_ = p::at(&value, 2i64)?;
            p::set_attr(&self_, S::_exp, t53_)?;
            let t54_ = Val::Bool(true);
            p::set_attr(&self_, S::_is_special, t54_)?;
        } else {
            digits = Val::list(vec![]);
            let mut it55_ = p::iter(&p::at(&value, 1i64)?)?;
            'l57_: while let Some(t56_) = it55_.next()? {
                digit = t56_;
                if (p::is_a(&digit, T::Int)
                    && ({
                        let t58_ = 0i64;
                        let t59_ = digit.clone();
                        if !p::le(t58_, &t59_)? { false } else { p::le(&t59_, 9i64)? }
                    }))
                {
                    if (p::truthy(&digits)? || p::ne(&digit, 0i64)?) {
                        p::call_method(&digits, S::append, Args::from([digit.clone()]))?;
                    }
                } else {
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([__k(73)]))?);
                        return Err(e);
                    }
                }
            }
            if p::contains(&__k(74), &p::at(&value, 2i64)?)? {
                let t60_ = p::strs::join("", &p::call(&__k(75), Args::from([__k(76), digits.clone()]))?)?;
                p::set_attr(&self_, S::_int, t60_)?;
                let t61_ = p::at(&value, 2i64)?;
                p::set_attr(&self_, S::_exp, t61_)?;
                let t62_ = Val::Bool(true);
                p::set_attr(&self_, S::_is_special, t62_)?;
            } else {
                if p::is_a(&p::at(&value, 2i64)?, T::Int) {
                    let t63_ = p::strs::join(
                        "",
                        &p::call(
                            &__k(75),
                            Args::from([__k(76), {
                                let t64_ = digits.clone();
                                if !p::truthy(&t64_)? { Val::list(vec![Val::Int(0i64)]) } else { t64_ }
                            }]),
                        )?,
                    )?;
                    p::set_attr(&self_, S::_int, t63_)?;
                    let t65_ = p::at(&value, 2i64)?;
                    p::set_attr(&self_, S::_exp, t65_)?;
                    let t66_ = Val::Bool(false);
                    p::set_attr(&self_, S::_is_special, t66_)?;
                } else {
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([__k(77)]))?);
                        return Err(e);
                    }
                }
            }
        }
        return Ok(self_.clone());
    }
    if p::is_a(&value, T::Float) {
        if context.is_none() {
            context = getcontext()?;
        }
        p::call_method(&context, S::_raise_error, Args::from([__g(34)?, __k(78)]))?;
        value = p::call_method(&__g(41)?, S::from_float, Args::from([value.clone()]))?;
        let t67_ = p::attr(&value, S::_exp)?;
        p::set_attr(&self_, S::_exp, t67_)?;
        let t68_ = p::attr(&value, S::_sign)?;
        p::set_attr(&self_, S::_sign, t68_)?;
        let t69_ = p::attr(&value, S::_int)?;
        p::set_attr(&self_, S::_int, t69_)?;
        let t70_ = p::attr(&value, S::_is_special)?;
        p::set_attr(&self_, S::_is_special, t70_)?;
        return Ok(self_.clone());
    }
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(79), &value)?]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___new___23__v(a: &mut [Val]) -> R {
    Decimal___new___23(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___new___23__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "Decimal.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_from_float_71(mut cls: Val, mut f: Val) -> R {
    let mut sign = Val::Unbound;
    let mut k = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut n = Val::Unbound;
    let mut d = Val::Unbound;
    let mut result = Val::Unbound;
    if p::is_a(&f, T::Int) {
        sign = Val::Int((if p::ge(&f, 0i64)? { 0i64 } else { 1i64 }));
        k = Val::Int(0i64);
        coeff = Val::Str(p::str(&p::builtins::abs(&f)?)?);
    } else {
        if p::is_a(&f, T::Float) {
            if (p::math::isinf_of(&f)? || p::math::isnan_of(&f)?) {
                return Ok(p::call(&cls, Args::from([Val::Str(p::repr(&f)?)]))?);
            }
            if p::eq(&p::math::copysign(Args::from([Val::Float(1.0f64), f.clone()]))?, 1.0f64)? {
                sign = Val::Int(0i64);
            } else {
                sign = Val::Int(1i64);
            }
            let t72_ = p::call_method(&p::builtins::abs(&f)?, S::as_integer_ratio, Args::default())?;
            let [t73_, t74_] = p::unpack::<2>(&t72_)?;
            n = t73_;
            d = t74_;
            k = p::sub(&p::call_method(&d, S::bit_length, Args::default())?, 1i64)?;
            coeff = Val::Str(p::str(&p::mul(&n, &p::pow(5i64, &k)?)?)?);
        } else {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(80)]))?);
                return Err(e);
            }
        }
    }
    result = _dec_from_triple(sign.clone(), coeff.clone(), p::neg(&k)?, Val::Bool(false))?;
    if p::same(&cls, &__g(41)?) {
        return Ok(result.clone());
    } else {
        return Ok(p::call(&cls, Args::from([result.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_from_float_71__v(a: &mut [Val]) -> R {
    Decimal_from_float_71(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_from_float_71__D: p::FnDef = p::FnDef {
    name: "from_float",
    qualname: "Decimal.from_float",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn Decimal__isnan_75(mut self_: Val) -> R {
    let mut exp = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        exp = p::attr(&self_, S::_exp)?;
        if p::eq_str(&exp, "n")? {
            return Ok(Val::Int(1i64));
        } else {
            if p::eq_str(&exp, "N")? {
                return Ok(Val::Int(2i64));
            }
        }
    }
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__isnan_75__v(a: &mut [Val]) -> R {
    Decimal__isnan_75(std::mem::take(&mut a[0]))
}
static Decimal__isnan_75__D: p::FnDef =
    p::FnDef { name: "_isnan", qualname: "Decimal._isnan", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal__isinfinity_76(mut self_: Val) -> R {
    if p::eq_str(&p::attr(&self_, S::_exp)?, "F")? {
        if p::truthy(&p::attr(&self_, S::_sign)?)? {
            return Ok(Val::Int((-1i64)));
        }
        return Ok(Val::Int(1i64));
    }
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__isinfinity_76__v(a: &mut [Val]) -> R {
    Decimal__isinfinity_76(std::mem::take(&mut a[0]))
}
static Decimal__isinfinity_76__D: p::FnDef = p::FnDef {
    name: "_isinfinity",
    qualname: "Decimal._isinfinity",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal__check_nans_77(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut self_is_nan = Val::Unbound;
    let mut other_is_nan = Val::Unbound;
    self_is_nan = p::call_method(&self_, S::_isnan, Args::default())?;
    if other.is_none() {
        other_is_nan = Val::Bool(false);
    } else {
        other_is_nan = p::call_method(&other, S::_isnan, Args::default())?;
    }
    if (p::truthy(&self_is_nan)? || p::truthy(&other_is_nan)?) {
        if context.is_none() {
            context = getcontext()?;
        }
        if p::eq(&self_is_nan, 2i64)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), self_.clone()]))?);
        }
        if p::eq(&other_is_nan, 2i64)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), other.clone()]))?);
        }
        if p::truthy(&self_is_nan)? {
            return Ok(p::call_method(&self_, S::_fix_nan, Args::from([context.clone()]))?);
        }
        return Ok(p::call_method(&other, S::_fix_nan, Args::from([context.clone()]))?);
    }
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__check_nans_77__v(a: &mut [Val]) -> R {
    Decimal__check_nans_77(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__check_nans_77__D: p::FnDef = p::FnDef {
    name: "_check_nans",
    qualname: "Decimal._check_nans",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__compare_check_nans_78(mut self_: Val, mut other: Val, mut context: Val) -> R {
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        if p::truthy(&p::call_method(&self_, S::is_snan, Args::default())?)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(83), self_.clone()]))?);
        } else {
            if p::truthy(&p::call_method(&other, S::is_snan, Args::default())?)? {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(83), other.clone()]))?);
            } else {
                if p::truthy(&p::call_method(&self_, S::is_qnan, Args::default())?)? {
                    return Ok(p::call_method(
                        &context,
                        S::_raise_error,
                        Args::from([__g(23)?, __k(84), self_.clone()]),
                    )?);
                } else {
                    if p::truthy(&p::call_method(&other, S::is_qnan, Args::default())?)? {
                        return Ok(p::call_method(
                            &context,
                            S::_raise_error,
                            Args::from([__g(23)?, __k(84), other.clone()]),
                        )?);
                    }
                }
            }
        }
    }
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__compare_check_nans_78__v(a: &mut [Val]) -> R {
    Decimal__compare_check_nans_78(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__compare_check_nans_78__D: p::FnDef = p::FnDef {
    name: "_compare_check_nans",
    qualname: "Decimal._compare_check_nans",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___bool___79(mut self_: Val) -> R {
    return Ok({
        let t80_ = p::attr(&self_, S::_is_special)?;
        if !p::truthy(&t80_)? { p::ne_v(&p::attr(&self_, S::_int)?, &__k(65))? } else { t80_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___bool___79__v(a: &mut [Val]) -> R {
    Decimal___bool___79(std::mem::take(&mut a[0]))
}
static Decimal___bool___79__D: p::FnDef =
    p::FnDef { name: "__bool__", qualname: "Decimal.__bool__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal__cmp_81(mut self_: Val, mut other: Val) -> R {
    let mut self_inf = Val::Unbound;
    let mut other_inf = Val::Unbound;
    let mut self_adjusted = Val::Unbound;
    let mut other_adjusted = Val::Unbound;
    let mut self_padded = Val::Unbound;
    let mut other_padded = Val::Unbound;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        self_inf = p::call_method(&self_, S::_isinfinity, Args::default())?;
        other_inf = p::call_method(&other, S::_isinfinity, Args::default())?;
        if p::eq(&self_inf, &other_inf)? {
            return Ok(Val::Int(0i64));
        } else {
            if p::lt(&self_inf, &other_inf)? {
                return Ok(Val::Int((-1i64)));
            } else {
                return Ok(Val::Int(1i64));
            }
        }
    }
    if !p::truthy(&self_)? {
        if !p::truthy(&other)? {
            return Ok(Val::Int(0i64));
        } else {
            return Ok(p::neg(&p::pow((-1i64), &p::attr(&other, S::_sign)?)?)?);
        }
    }
    if !p::truthy(&other)? {
        return Ok(p::pow((-1i64), &p::attr(&self_, S::_sign)?)?);
    }
    if p::lt(&p::attr(&other, S::_sign)?, &p::attr(&self_, S::_sign)?)? {
        return Ok(Val::Int((-1i64)));
    }
    if p::lt(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)? {
        return Ok(Val::Int(1i64));
    }
    self_adjusted = p::call_method(&self_, S::adjusted, Args::default())?;
    other_adjusted = p::call_method(&other, S::adjusted, Args::default())?;
    if p::eq(&self_adjusted, &other_adjusted)? {
        self_padded = p::add(
            &p::attr(&self_, S::_int)?,
            &p::mul(&__k(65), &p::sub(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?)?,
        )?;
        other_padded = p::add(
            &p::attr(&other, S::_int)?,
            &p::mul(&__k(65), &p::sub(&p::attr(&other, S::_exp)?, &p::attr(&self_, S::_exp)?)?)?,
        )?;
        if p::eq(&self_padded, &other_padded)? {
            return Ok(Val::Int(0i64));
        } else {
            if p::lt(&self_padded, &other_padded)? {
                return Ok(p::neg(&p::pow((-1i64), &p::attr(&self_, S::_sign)?)?)?);
            } else {
                return Ok(p::pow((-1i64), &p::attr(&self_, S::_sign)?)?);
            }
        }
    } else {
        if p::gt(&self_adjusted, &other_adjusted)? {
            return Ok(p::pow((-1i64), &p::attr(&self_, S::_sign)?)?);
        } else {
            return Ok(p::neg(&p::pow((-1i64), &p::attr(&self_, S::_sign)?)?)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__cmp_81__v(a: &mut [Val]) -> R {
    Decimal__cmp_81(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__cmp_81__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "Decimal._cmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Decimal___eq___82(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let t83_ = _convert_for_comparison(self_.clone(), other.clone(), Val::Bool(true))?;
    let [t84_, t85_] = p::unpack::<2>(&t83_)?;
    self_ = t84_;
    other = t85_;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if p::truthy(&p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::eq_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___eq___82__v(a: &mut [Val]) -> R {
    Decimal___eq___82(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___eq___82__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Decimal.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___lt___86(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let t87_ = _convert_for_comparison(self_.clone(), other.clone(), Val::Bool(false))?;
    let [t88_, t89_] = p::unpack::<2>(&t87_)?;
    self_ = t88_;
    other = t89_;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    ans = p::call_method(&self_, S::_compare_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::lt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___lt___86__v(a: &mut [Val]) -> R {
    Decimal___lt___86(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___lt___86__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "Decimal.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___le___90(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let t91_ = _convert_for_comparison(self_.clone(), other.clone(), Val::Bool(false))?;
    let [t92_, t93_] = p::unpack::<2>(&t91_)?;
    self_ = t92_;
    other = t93_;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    ans = p::call_method(&self_, S::_compare_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::le_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___le___90__v(a: &mut [Val]) -> R {
    Decimal___le___90(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___le___90__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "Decimal.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___gt___94(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let t95_ = _convert_for_comparison(self_.clone(), other.clone(), Val::Bool(false))?;
    let [t96_, t97_] = p::unpack::<2>(&t95_)?;
    self_ = t96_;
    other = t97_;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    ans = p::call_method(&self_, S::_compare_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::gt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___gt___94__v(a: &mut [Val]) -> R {
    Decimal___gt___94(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___gt___94__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "Decimal.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___ge___98(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let t99_ = _convert_for_comparison(self_.clone(), other.clone(), Val::Bool(false))?;
    let [t100_, t101_] = p::unpack::<2>(&t99_)?;
    self_ = t100_;
    other = t101_;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    ans = p::call_method(&self_, S::_compare_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::ge_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___ge___98__v(a: &mut [Val]) -> R {
    Decimal___ge___98(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___ge___98__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "Decimal.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_compare_102(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)?
        || (p::truthy(&other)? && p::truthy(&p::attr(&other, S::_is_special)?)?))
    {
        ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    return Ok(p::call(&__g(41)?, Args::from([p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_compare_102__v(a: &mut [Val]) -> R {
    Decimal_compare_102(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_compare_102__D: p::FnDef = p::FnDef {
    name: "compare",
    qualname: "Decimal.compare",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___hash___103(mut self_: Val) -> R {
    let mut exp_hash = Val::Unbound;
    let mut hash_ = Val::Unbound;
    let mut ans = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::is_snan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(85)]))?);
                return Err(e);
            }
        } else {
            if p::truthy(&p::call_method(&self_, S::is_nan, Args::default())?)? {
                return Ok(p::call_method(&__k(56), S::__hash__, Args::from([self_.clone()]))?);
            } else {
                if p::truthy(&p::attr(&self_, S::_sign)?)? {
                    return Ok(p::neg(&__g(64)?)?);
                } else {
                    return Ok(__g(64)?);
                }
            }
        }
    }
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        exp_hash = p::call(&__k(86), Args::from([Val::Int(10i64), p::attr(&self_, S::_exp)?, __g(63)?]))?;
    } else {
        exp_hash = p::call(&__k(86), Args::from([__g(66)?, p::neg(&p::attr(&self_, S::_exp)?)?, __g(63)?]))?;
    }
    hash_ = p::modulo(&p::mul(&p::builtins::to_int(&p::attr(&self_, S::_int)?)?, &exp_hash)?, &__g(63)?)?;
    ans = (if p::ge(&self_, 0i64)? { hash_.clone() } else { p::neg(&hash_)? });
    return Ok((if p::eq(&ans, (-1i64))? { Val::Int((-2i64)) } else { ans.clone() }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___hash___103__v(a: &mut [Val]) -> R {
    Decimal___hash___103(std::mem::take(&mut a[0]))
}
static Decimal___hash___103__D: p::FnDef =
    p::FnDef { name: "__hash__", qualname: "Decimal.__hash__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_as_tuple_104(mut self_: Val) -> R {
    return Ok(p::call(
        &__g(6)?,
        Args::from([
            p::attr(&self_, S::_sign)?,
            p::construct(T::Tuple, Args::from([p::call(&__k(75), Args::from([__k(87), p::attr(&self_, S::_int)?]))?]))?,
            p::attr(&self_, S::_exp)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_as_tuple_104__v(a: &mut [Val]) -> R {
    Decimal_as_tuple_104(std::mem::take(&mut a[0]))
}
static Decimal_as_tuple_104__D: p::FnDef =
    p::FnDef { name: "as_tuple", qualname: "Decimal.as_tuple", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_as_integer_ratio_105(mut self_: Val) -> R {
    let mut n = Val::Unbound;
    let mut d = Val::Unbound;
    let mut d5 = Val::Unbound;
    let mut d2 = Val::Unbound;
    let mut shift2 = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::is_nan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(88)]))?);
                return Err(e);
            }
        } else {
            {
                let e = p::raised(p::construct(T::OverflowError, Args::from([__k(89)]))?);
                return Err(e);
            }
        }
    }
    if !p::truthy(&self_)? {
        return Ok(__k(71));
    }
    n = p::builtins::to_int(&p::attr(&self_, S::_int)?)?;
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        let t106_ = p::mul(&n, &p::pow(10i64, &p::attr(&self_, S::_exp)?)?)?;
        let t107_ = Val::Int(1i64);
        n = t106_;
        d = t107_;
    } else {
        d5 = p::neg(&p::attr(&self_, S::_exp)?)?;
        'l108_: while (p::gt(&d5, 0i64)? && p::eq(&p::modulo(&n, 5i64)?, 0i64)?) {
            p::augment(p::Op::FloorDiv, Val::Int(5i64), &mut n)?;
            p::augment(p::Op::Sub, Val::Int(1i64), &mut d5)?;
        }
        d2 = p::neg(&p::attr(&self_, S::_exp)?)?;
        shift2 = p::builtins::min2(
            p::sub(&p::call_method(&p::bitand(&n, &p::neg(&n)?)?, S::bit_length, Args::default())?, 1i64)?,
            d2.clone(),
        )?;
        if p::truthy(&shift2)? {
            p::augment(p::Op::Shr, shift2.clone(), &mut n)?;
            p::augment(p::Op::Sub, shift2.clone(), &mut d2)?;
        }
        d = p::shl(&p::pow(5i64, &d5)?, &d2)?;
    }
    if p::truthy(&p::attr(&self_, S::_sign)?)? {
        n = p::neg(&n)?;
    }
    return Ok(Val::tuple([n.clone(), d.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_as_integer_ratio_105__v(a: &mut [Val]) -> R {
    Decimal_as_integer_ratio_105(std::mem::take(&mut a[0]))
}
static Decimal_as_integer_ratio_105__D: p::FnDef = p::FnDef {
    name: "as_integer_ratio",
    qualname: "Decimal.as_integer_ratio",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal___repr___109(mut self_: Val) -> R {
    return Ok(p::modulo(&__k(90), &Val::Str(p::str(&self_)?))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___repr___109__v(a: &mut [Val]) -> R {
    Decimal___repr___109(std::mem::take(&mut a[0]))
}
static Decimal___repr___109__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Decimal.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal___str___110(mut self_: Val, mut eng: Val, mut context: Val) -> R {
    let mut sign = Val::Unbound;
    let mut leftdigits = Val::Unbound;
    let mut dotplace = Val::Unbound;
    let mut intpart = Val::Unbound;
    let mut fracpart = Val::Unbound;
    let mut exp = Val::Unbound;
    sign = p::getitem(&Val::list(vec![__k(59), __k(91)]), &p::attr(&self_, S::_sign)?)?;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::eq_str(&p::attr(&self_, S::_exp)?, "F")? {
            return Ok(p::add(&sign, &__k(92))?);
        } else {
            if p::eq_str(&p::attr(&self_, S::_exp)?, "n")? {
                return Ok(p::add(&p::add(&sign, &__k(93))?, &p::attr(&self_, S::_int)?)?);
            } else {
                return Ok(p::add(&p::add(&sign, &__k(82))?, &p::attr(&self_, S::_int)?)?);
            }
        }
    }
    leftdigits = p::add(&p::attr(&self_, S::_exp)?, p::len(&p::attr(&self_, S::_int)?)?)?;
    if (p::le(&p::attr(&self_, S::_exp)?, 0i64)? && p::gt(&leftdigits, (-6i64))?) {
        dotplace = leftdigits.clone();
    } else {
        if !p::truthy(&eng)? {
            dotplace = Val::Int(1i64);
        } else {
            if p::eq_str(&p::attr(&self_, S::_int)?, "0")? {
                dotplace = p::sub(&p::modulo(&p::add(&leftdigits, 1i64)?, 3i64)?, 1i64)?;
            } else {
                dotplace = p::add(&p::modulo(&p::sub(&leftdigits, 1i64)?, 3i64)?, 1i64)?;
            }
        }
    }
    if p::le(&dotplace, 0i64)? {
        intpart = __k(65);
        fracpart = p::add(&p::add(&__k(94), &p::mul(&__k(65), &p::neg(&dotplace)?)?)?, &p::attr(&self_, S::_int)?)?;
    } else {
        if p::ge(&dotplace, p::len(&p::attr(&self_, S::_int)?)?)? {
            intpart = p::add(
                &p::attr(&self_, S::_int)?,
                &p::mul(&__k(65), &p::sub(&dotplace, p::len(&p::attr(&self_, S::_int)?)?)?)?,
            )?;
            fracpart = __k(59);
        } else {
            intpart = p::slice(&p::attr(&self_, S::_int)?, &Val::None, &dotplace, &Val::None)?;
            fracpart = p::add(&__k(94), &p::slice(&p::attr(&self_, S::_int)?, &dotplace, &Val::None, &Val::None)?)?;
        }
    }
    if p::eq(&leftdigits, &dotplace)? {
        exp = __k(59);
    } else {
        if context.is_none() {
            context = getcontext()?;
        }
        exp = p::add(
            &p::getitem(&Val::list(vec![__k(95), __k(96)]), &p::attr(&context, S::capitals)?)?,
            &p::modulo(&__k(97), &p::sub(&leftdigits, &dotplace)?)?,
        )?;
    }
    return Ok(p::add(&p::add(&p::add(&sign, &intpart)?, &fracpart)?, &exp)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___str___110__v(a: &mut [Val]) -> R {
    Decimal___str___110(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___str___110__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "Decimal.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::eng, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_to_eng_string_111(mut self_: Val, mut context: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::__str__,
        Args::default().with(S::eng, Val::Bool(true)).with(S::context, context.clone()),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_to_eng_string_111__v(a: &mut [Val]) -> R {
    Decimal_to_eng_string_111(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_to_eng_string_111__D: p::FnDef = p::FnDef {
    name: "to_eng_string",
    qualname: "Decimal.to_eng_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___neg___112(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if (!p::truthy(&self_)? && p::ne(&p::attr(&context, S::rounding)?, &__g(11)?)?) {
        ans = p::call_method(&self_, S::copy_abs, Args::default())?;
    } else {
        ans = p::call_method(&self_, S::copy_negate, Args::default())?;
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___neg___112__v(a: &mut [Val]) -> R {
    Decimal___neg___112(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal___neg___112__D: p::FnDef = p::FnDef {
    name: "__neg__",
    qualname: "Decimal.__neg__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___pos___113(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if (!p::truthy(&self_)? && p::ne(&p::attr(&context, S::rounding)?, &__g(11)?)?) {
        ans = p::call_method(&self_, S::copy_abs, Args::default())?;
    } else {
        ans = p::call(&__g(41)?, Args::from([self_.clone()]))?;
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___pos___113__v(a: &mut [Val]) -> R {
    Decimal___pos___113(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal___pos___113__D: p::FnDef = p::FnDef {
    name: "__pos__",
    qualname: "Decimal.__pos__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___abs___114(mut self_: Val, mut round: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    if !p::truthy(&round)? {
        return Ok(p::call_method(&self_, S::copy_abs, Args::default())?);
    }
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    if p::truthy(&p::attr(&self_, S::_sign)?)? {
        ans = p::call_method(&self_, S::__neg__, Args::default().with(S::context, context.clone()))?;
    } else {
        ans = p::call_method(&self_, S::__pos__, Args::default().with(S::context, context.clone()))?;
    }
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___abs___114__v(a: &mut [Val]) -> R {
    Decimal___abs___114(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___abs___114__D: p::FnDef = p::FnDef {
    name: "__abs__",
    qualname: "Decimal.__abs__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::round, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___add___115(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut negativezero = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut op1 = Val::Unbound;
    let mut op2 = Val::Unbound;
    let mut result = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
            if (p::ne(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?
                && p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)?)
            {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(98)]))?);
            }
            return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
        }
        if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
            return Ok(p::call(&__g(41)?, Args::from([other.clone()]))?);
        }
    }
    exp = p::builtins::min2(p::attr(&self_, S::_exp)?, p::attr(&other, S::_exp)?)?;
    negativezero = Val::Int(0i64);
    if (p::eq(&p::attr(&context, S::rounding)?, &__g(11)?)?
        && p::ne(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?)
    {
        negativezero = Val::Int(1i64);
    }
    if (!p::truthy(&self_)? && !p::truthy(&other)?) {
        sign = p::builtins::min2(p::attr(&self_, S::_sign)?, p::attr(&other, S::_sign)?)?;
        if p::truthy(&negativezero)? {
            sign = Val::Int(1i64);
        }
        ans = _dec_from_triple(sign.clone(), __k(65), exp.clone(), Val::Bool(false))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    if !p::truthy(&self_)? {
        exp = p::builtins::max2(
            exp.clone(),
            p::sub(&p::sub(&p::attr(&other, S::_exp)?, &p::attr(&context, S::prec)?)?, 1i64)?,
        )?;
        ans = p::call_method(&other, S::_rescale, Args::from([exp.clone(), p::attr(&context, S::rounding)?]))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    if !p::truthy(&other)? {
        exp = p::builtins::max2(
            exp.clone(),
            p::sub(&p::sub(&p::attr(&self_, S::_exp)?, &p::attr(&context, S::prec)?)?, 1i64)?,
        )?;
        ans = p::call_method(&self_, S::_rescale, Args::from([exp.clone(), p::attr(&context, S::rounding)?]))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    op1 = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    op2 = p::call(&__g(44)?, Args::from([other.clone()]))?;
    let t116_ = _normalize(op1.clone(), op2.clone(), p::attr(&context, S::prec)?)?;
    let [t117_, t118_] = p::unpack::<2>(&t116_)?;
    op1 = t117_;
    op2 = t118_;
    result = p::call(&__g(44)?, Args::default())?;
    if p::ne(&p::attr(&op1, S::sign)?, &p::attr(&op2, S::sign)?)? {
        if p::eq(&p::attr(&op1, S::int)?, &p::attr(&op2, S::int)?)? {
            ans = _dec_from_triple(negativezero.clone(), __k(65), exp.clone(), Val::Bool(false))?;
            ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
            return Ok(ans.clone());
        }
        if p::lt(&p::attr(&op1, S::int)?, &p::attr(&op2, S::int)?)? {
            let t119_ = op2.clone();
            let t120_ = op1.clone();
            op1 = t119_;
            op2 = t120_;
        }
        if p::eq(&p::attr(&op1, S::sign)?, 1i64)? {
            let t121_ = Val::Int(1i64);
            p::set_attr(&result, S::sign, t121_)?;
            let t122_ = p::attr(&op2, S::sign)?;
            let t123_ = p::attr(&op1, S::sign)?;
            p::set_attr(&op1, S::sign, t122_)?;
            p::set_attr(&op2, S::sign, t123_)?;
        } else {
            let t124_ = Val::Int(0i64);
            p::set_attr(&result, S::sign, t124_)?;
        }
    } else {
        if p::eq(&p::attr(&op1, S::sign)?, 1i64)? {
            let t125_ = Val::Int(1i64);
            p::set_attr(&result, S::sign, t125_)?;
            let t126_ = Val::Int(0i64);
            let t127_ = Val::Int(0i64);
            p::set_attr(&op1, S::sign, t126_)?;
            p::set_attr(&op2, S::sign, t127_)?;
        } else {
            let t128_ = Val::Int(0i64);
            p::set_attr(&result, S::sign, t128_)?;
        }
    }
    if p::eq(&p::attr(&op2, S::sign)?, 0i64)? {
        let t129_ = p::add(&p::attr(&op1, S::int)?, &p::attr(&op2, S::int)?)?;
        p::set_attr(&result, S::int, t129_)?;
    } else {
        let t130_ = p::sub(&p::attr(&op1, S::int)?, &p::attr(&op2, S::int)?)?;
        p::set_attr(&result, S::int, t130_)?;
    }
    let t131_ = p::attr(&op1, S::exp)?;
    p::set_attr(&result, S::exp, t131_)?;
    ans = p::call(&__g(41)?, Args::from([result.clone()]))?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___add___115__v(a: &mut [Val]) -> R {
    Decimal___add___115(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___add___115__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "Decimal.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___sub___132(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone()]).with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    return Ok(p::call_method(
        &self_,
        S::__add__,
        Args::from([p::call_method(&other, S::copy_negate, Args::default())?]).with(S::context, context.clone()),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___sub___132__v(a: &mut [Val]) -> R {
    Decimal___sub___132(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___sub___132__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "Decimal.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___rsub___133(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__sub__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rsub___133__v(a: &mut [Val]) -> R {
    Decimal___rsub___133(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rsub___133__D: p::FnDef = p::FnDef {
    name: "__rsub__",
    qualname: "Decimal.__rsub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___mul___134(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut resultsign = Val::Unbound;
    let mut ans = Val::Unbound;
    let mut resultexp = Val::Unbound;
    let mut op1 = Val::Unbound;
    let mut op2 = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    resultsign = p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
            if !p::truthy(&other)? {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(99)]))?);
            }
            return Ok(p::getitem(&__g(62)?, &resultsign)?);
        }
        if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
            if !p::truthy(&self_)? {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(100)]))?);
            }
            return Ok(p::getitem(&__g(62)?, &resultsign)?);
        }
    }
    resultexp = p::add(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?;
    if (!p::truthy(&self_)? || !p::truthy(&other)?) {
        ans = _dec_from_triple(resultsign.clone(), __k(65), resultexp.clone(), Val::Bool(false))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    if p::eq_str(&p::attr(&self_, S::_int)?, "1")? {
        ans = _dec_from_triple(resultsign.clone(), p::attr(&other, S::_int)?, resultexp.clone(), Val::Bool(false))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    if p::eq_str(&p::attr(&other, S::_int)?, "1")? {
        ans = _dec_from_triple(resultsign.clone(), p::attr(&self_, S::_int)?, resultexp.clone(), Val::Bool(false))?;
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
        return Ok(ans.clone());
    }
    op1 = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    op2 = p::call(&__g(44)?, Args::from([other.clone()]))?;
    ans = _dec_from_triple(
        resultsign.clone(),
        Val::Str(p::str(&p::mul(&p::attr(&op1, S::int)?, &p::attr(&op2, S::int)?)?)?),
        resultexp.clone(),
        Val::Bool(false),
    )?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___mul___134__v(a: &mut [Val]) -> R {
    Decimal___mul___134(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___mul___134__D: p::FnDef = p::FnDef {
    name: "__mul__",
    qualname: "Decimal.__mul__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___truediv___135(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sign = Val::Unbound;
    let mut ans = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut shift = Val::Unbound;
    let mut op1 = Val::Unbound;
    let mut op2 = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut ideal_exp = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(Val::NotImplemented);
    }
    if context.is_none() {
        context = getcontext()?;
    }
    sign = p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        if (p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)?
            && p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)?)
        {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(101)]))?);
        }
        if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
            return Ok(p::getitem(&__g(62)?, &sign)?);
        }
        if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(22)?, __k(102)]))?;
            return Ok(_dec_from_triple(
                sign.clone(),
                __k(65),
                p::call_method(&context, S::Etiny, Args::default())?,
                Val::Bool(false),
            )?);
        }
    }
    if !p::truthy(&other)? {
        if !p::truthy(&self_)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(27)?, __k(103)]))?);
        }
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(25)?, __k(104), sign.clone()]))?);
    }
    if !p::truthy(&self_)? {
        exp = p::sub(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?;
        coeff = Val::Int(0i64);
    } else {
        shift = p::add(
            &p::add(
                &p::sub(p::len(&p::attr(&other, S::_int)?)?, p::len(&p::attr(&self_, S::_int)?)?)?,
                &p::attr(&context, S::prec)?,
            )?,
            1i64,
        )?;
        exp = p::sub(&p::sub(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?, &shift)?;
        op1 = p::call(&__g(44)?, Args::from([self_.clone()]))?;
        op2 = p::call(&__g(44)?, Args::from([other.clone()]))?;
        if p::ge(&shift, 0i64)? {
            let t136_ = p::call(
                &__k(105),
                Args::from([p::mul(&p::attr(&op1, S::int)?, &p::pow(10i64, &shift)?)?, p::attr(&op2, S::int)?]),
            )?;
            let [t137_, t138_] = p::unpack::<2>(&t136_)?;
            coeff = t137_;
            remainder = t138_;
        } else {
            let t139_ = p::call(
                &__k(105),
                Args::from([
                    p::attr(&op1, S::int)?,
                    p::mul(&p::attr(&op2, S::int)?, &p::pow(10i64, &p::neg(&shift)?)?)?,
                ]),
            )?;
            let [t140_, t141_] = p::unpack::<2>(&t139_)?;
            coeff = t140_;
            remainder = t141_;
        }
        if p::truthy(&remainder)? {
            if p::eq(&p::modulo(&coeff, 5i64)?, 0i64)? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut coeff)?;
            }
        } else {
            ideal_exp = p::sub(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?;
            'l142_: while (p::lt(&exp, &ideal_exp)? && p::eq(&p::modulo(&coeff, 10i64)?, 0i64)?) {
                p::augment(p::Op::FloorDiv, Val::Int(10i64), &mut coeff)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut exp)?;
            }
        }
    }
    ans = _dec_from_triple(sign.clone(), Val::Str(p::str(&coeff)?), exp.clone(), Val::Bool(false))?;
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___truediv___135__v(a: &mut [Val]) -> R {
    Decimal___truediv___135(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___truediv___135__D: p::FnDef = p::FnDef {
    name: "__truediv__",
    qualname: "Decimal.__truediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__divide_143(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sign = Val::Unbound;
    let mut ideal_exp = Val::Unbound;
    let mut expdiff = Val::Unbound;
    let mut op1 = Val::Unbound;
    let mut op2 = Val::Unbound;
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let mut ans = Val::Unbound;
    sign = p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?;
    if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
        ideal_exp = p::attr(&self_, S::_exp)?;
    } else {
        ideal_exp = p::builtins::min2(p::attr(&self_, S::_exp)?, p::attr(&other, S::_exp)?)?;
    }
    expdiff = p::sub(
        &p::call_method(&self_, S::adjusted, Args::default())?,
        &p::call_method(&other, S::adjusted, Args::default())?,
    )?;
    if (!p::truthy(&self_)?
        || p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)?
        || p::le(&expdiff, (-2i64))?)
    {
        return Ok(Val::tuple([
            _dec_from_triple(sign.clone(), __k(65), Val::Int(0i64), Val::Bool(false))?,
            p::call_method(&self_, S::_rescale, Args::from([ideal_exp.clone(), p::attr(&context, S::rounding)?]))?,
        ]));
    }
    if p::le(&expdiff, &p::attr(&context, S::prec)?)? {
        op1 = p::call(&__g(44)?, Args::from([self_.clone()]))?;
        op2 = p::call(&__g(44)?, Args::from([other.clone()]))?;
        if p::ge(&p::attr(&op1, S::exp)?, &p::attr(&op2, S::exp)?)? {
            let t144_ = op1.clone();
            let t145_ = p::attr(&t144_, S::int)?;
            let t145_ = p::inplace(
                p::Op::Mul,
                &t145_,
                &p::pow(10i64, &p::sub(&p::attr(&op1, S::exp)?, &p::attr(&op2, S::exp)?)?)?,
            )?;
            p::set_attr(&t144_, S::int, t145_)?;
        } else {
            let t146_ = op2.clone();
            let t147_ = p::attr(&t146_, S::int)?;
            let t147_ = p::inplace(
                p::Op::Mul,
                &t147_,
                &p::pow(10i64, &p::sub(&p::attr(&op2, S::exp)?, &p::attr(&op1, S::exp)?)?)?,
            )?;
            p::set_attr(&t146_, S::int, t147_)?;
        }
        let t148_ = p::call(&__k(105), Args::from([p::attr(&op1, S::int)?, p::attr(&op2, S::int)?]))?;
        let [t149_, t150_] = p::unpack::<2>(&t148_)?;
        q = t149_;
        r = t150_;
        if p::lt(&q, &p::pow(10i64, &p::attr(&context, S::prec)?)?)? {
            return Ok(Val::tuple([
                _dec_from_triple(sign.clone(), Val::Str(p::str(&q)?), Val::Int(0i64), Val::Bool(false))?,
                _dec_from_triple(
                    p::attr(&self_, S::_sign)?,
                    Val::Str(p::str(&r)?),
                    ideal_exp.clone(),
                    Val::Bool(false),
                )?,
            ]));
        }
    }
    ans = p::call_method(&context, S::_raise_error, Args::from([__g(26)?, __k(106)]))?;
    return Ok(Val::tuple([ans.clone(), ans.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__divide_143__v(a: &mut [Val]) -> R {
    Decimal__divide_143(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__divide_143__D: p::FnDef = p::FnDef {
    name: "_divide",
    qualname: "Decimal._divide",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___rtruediv___151(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__truediv__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rtruediv___151__v(a: &mut [Val]) -> R {
    Decimal___rtruediv___151(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rtruediv___151__D: p::FnDef = p::FnDef {
    name: "__rtruediv__",
    qualname: "Decimal.__rtruediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___divmod___152(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut quotient = Val::Unbound;
    let mut remainder = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(Val::tuple([ans.clone(), ans.clone()]));
    }
    sign = p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?;
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
            ans = p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(107)]))?;
            return Ok(Val::tuple([ans.clone(), ans.clone()]));
        } else {
            return Ok(Val::tuple([
                p::getitem(&__g(62)?, &sign)?,
                p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(108)]))?,
            ]));
        }
    }
    if !p::truthy(&other)? {
        if !p::truthy(&self_)? {
            ans = p::call_method(&context, S::_raise_error, Args::from([__g(27)?, __k(109)]))?;
            return Ok(Val::tuple([ans.clone(), ans.clone()]));
        } else {
            return Ok(Val::tuple([
                p::call_method(&context, S::_raise_error, Args::from([__g(25)?, __k(110), sign.clone()]))?,
                p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(111)]))?,
            ]));
        }
    }
    let t153_ = p::call_method(&self_, S::_divide, Args::from([other.clone(), context.clone()]))?;
    let [t154_, t155_] = p::unpack::<2>(&t153_)?;
    quotient = t154_;
    remainder = t155_;
    remainder = p::call_method(&remainder, S::_fix, Args::from([context.clone()]))?;
    return Ok(Val::tuple([quotient.clone(), remainder.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___divmod___152__v(a: &mut [Val]) -> R {
    Decimal___divmod___152(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___divmod___152__D: p::FnDef = p::FnDef {
    name: "__divmod__",
    qualname: "Decimal.__divmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___rdivmod___156(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__divmod__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rdivmod___156__v(a: &mut [Val]) -> R {
    Decimal___rdivmod___156(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rdivmod___156__D: p::FnDef = p::FnDef {
    name: "__rdivmod__",
    qualname: "Decimal.__rdivmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___mod___157(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut remainder = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(108)]))?);
    } else {
        if !p::truthy(&other)? {
            if p::truthy(&self_)? {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(111)]))?);
            } else {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(27)?, __k(112)]))?);
            }
        }
    }
    remainder = p::at(&p::call_method(&self_, S::_divide, Args::from([other.clone(), context.clone()]))?, 1i64)?;
    remainder = p::call_method(&remainder, S::_fix, Args::from([context.clone()]))?;
    return Ok(remainder.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___mod___157__v(a: &mut [Val]) -> R {
    Decimal___mod___157(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___mod___157__D: p::FnDef = p::FnDef {
    name: "__mod__",
    qualname: "Decimal.__mod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___rmod___158(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__mod__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rmod___158__v(a: &mut [Val]) -> R {
    Decimal___rmod___158(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rmod___158__D: p::FnDef = p::FnDef {
    name: "__rmod__",
    qualname: "Decimal.__rmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_remainder_near_159(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut ideal_exponent = Val::Unbound;
    let mut expdiff = Val::Unbound;
    let mut op1 = Val::Unbound;
    let mut op2 = Val::Unbound;
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let mut sign = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(113)]))?);
    }
    if !p::truthy(&other)? {
        if p::truthy(&self_)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(114)]))?);
        } else {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(27)?, __k(115)]))?);
        }
    }
    if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
        ans = p::call(&__g(41)?, Args::from([self_.clone()]))?;
        return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    }
    ideal_exponent = p::builtins::min2(p::attr(&self_, S::_exp)?, p::attr(&other, S::_exp)?)?;
    if !p::truthy(&self_)? {
        ans = _dec_from_triple(p::attr(&self_, S::_sign)?, __k(65), ideal_exponent.clone(), Val::Bool(false))?;
        return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    }
    expdiff = p::sub(
        &p::call_method(&self_, S::adjusted, Args::default())?,
        &p::call_method(&other, S::adjusted, Args::default())?,
    )?;
    if p::ge(&expdiff, &p::add(&p::attr(&context, S::prec)?, 1i64)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(26)?]))?);
    }
    if p::le(&expdiff, (-2i64))? {
        ans =
            p::call_method(&self_, S::_rescale, Args::from([ideal_exponent.clone(), p::attr(&context, S::rounding)?]))?;
        return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    }
    op1 = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    op2 = p::call(&__g(44)?, Args::from([other.clone()]))?;
    if p::ge(&p::attr(&op1, S::exp)?, &p::attr(&op2, S::exp)?)? {
        let t160_ = op1.clone();
        let t161_ = p::attr(&t160_, S::int)?;
        let t161_ = p::inplace(
            p::Op::Mul,
            &t161_,
            &p::pow(10i64, &p::sub(&p::attr(&op1, S::exp)?, &p::attr(&op2, S::exp)?)?)?,
        )?;
        p::set_attr(&t160_, S::int, t161_)?;
    } else {
        let t162_ = op2.clone();
        let t163_ = p::attr(&t162_, S::int)?;
        let t163_ = p::inplace(
            p::Op::Mul,
            &t163_,
            &p::pow(10i64, &p::sub(&p::attr(&op2, S::exp)?, &p::attr(&op1, S::exp)?)?)?,
        )?;
        p::set_attr(&t162_, S::int, t163_)?;
    }
    let t164_ = p::call(&__k(105), Args::from([p::attr(&op1, S::int)?, p::attr(&op2, S::int)?]))?;
    let [t165_, t166_] = p::unpack::<2>(&t164_)?;
    q = t165_;
    r = t166_;
    if p::gt(&p::add(&p::mul(2i64, &r)?, &p::bitand(&q, 1i64)?)?, &p::attr(&op2, S::int)?)? {
        p::augment(p::Op::Sub, p::attr(&op2, S::int)?, &mut r)?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut q)?;
    }
    if p::ge(&q, &p::pow(10i64, &p::attr(&context, S::prec)?)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(26)?]))?);
    }
    sign = p::attr(&self_, S::_sign)?;
    if p::lt(&r, 0i64)? {
        sign = p::sub(1i64, &sign)?;
        r = p::neg(&r)?;
    }
    ans = _dec_from_triple(sign.clone(), Val::Str(p::str(&r)?), ideal_exponent.clone(), Val::Bool(false))?;
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_remainder_near_159__v(a: &mut [Val]) -> R {
    Decimal_remainder_near_159(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_remainder_near_159__D: p::FnDef = p::FnDef {
    name: "remainder_near",
    qualname: "Decimal.remainder_near",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___floordiv___167(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(116)]))?);
        } else {
            return Ok(p::getitem(&__g(62)?, &p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?)?);
        }
    }
    if !p::truthy(&other)? {
        if p::truthy(&self_)? {
            return Ok(p::call_method(
                &context,
                S::_raise_error,
                Args::from([__g(25)?, __k(110), p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?]),
            )?);
        } else {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(27)?, __k(117)]))?);
        }
    }
    return Ok(p::at(&p::call_method(&self_, S::_divide, Args::from([other.clone(), context.clone()]))?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___floordiv___167__v(a: &mut [Val]) -> R {
    Decimal___floordiv___167(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___floordiv___167__D: p::FnDef = p::FnDef {
    name: "__floordiv__",
    qualname: "Decimal.__floordiv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___rfloordiv___168(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__floordiv__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rfloordiv___168__v(a: &mut [Val]) -> R {
    Decimal___rfloordiv___168(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rfloordiv___168__D: p::FnDef = p::FnDef {
    name: "__rfloordiv__",
    qualname: "Decimal.__rfloordiv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___float___169(mut self_: Val) -> R {
    let mut s = Val::Unbound;
    if p::truthy(&p::call_method(&self_, S::_isnan, Args::default())?)? {
        if p::truthy(&p::call_method(&self_, S::is_snan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(118)]))?);
                return Err(e);
            }
        }
        s = (if p::truthy(&p::attr(&self_, S::_sign)?)? { __k(119) } else { __k(120) });
    } else {
        s = Val::Str(p::str(&self_)?);
    }
    return Ok(p::builtins::float(&s)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___float___169__v(a: &mut [Val]) -> R {
    Decimal___float___169(std::mem::take(&mut a[0]))
}
static Decimal___float___169__D: p::FnDef = p::FnDef {
    name: "__float__",
    qualname: "Decimal.__float__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal___int___170(mut self_: Val) -> R {
    let mut s = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::_isnan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(121)]))?);
                return Err(e);
            }
        } else {
            if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
                {
                    let e = p::raised(p::construct(T::OverflowError, Args::from([__k(122)]))?);
                    return Err(e);
                }
            }
        }
    }
    s = p::pow((-1i64), &p::attr(&self_, S::_sign)?)?;
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        return Ok(p::mul(
            &p::mul(&s, &p::builtins::to_int(&p::attr(&self_, S::_int)?)?)?,
            &p::pow(10i64, &p::attr(&self_, S::_exp)?)?,
        )?);
    } else {
        return Ok(p::mul(
            &s,
            &p::builtins::to_int(&{
                let t171_ = p::slice(&p::attr(&self_, S::_int)?, &Val::None, &p::attr(&self_, S::_exp)?, &Val::None)?;
                if !p::truthy(&t171_)? { __k(65) } else { t171_ }
            })?,
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___int___170__v(a: &mut [Val]) -> R {
    Decimal___int___170(std::mem::take(&mut a[0]))
}
static Decimal___int___170__D: p::FnDef =
    p::FnDef { name: "__int__", qualname: "Decimal.__int__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_real_172(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_real_172__v(a: &mut [Val]) -> R {
    Decimal_real_172(std::mem::take(&mut a[0]))
}
static Decimal_real_172__D: p::FnDef =
    p::FnDef { name: "real", qualname: "Decimal.real", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_imag_173(mut self_: Val) -> R {
    return Ok(p::call(&__g(41)?, Args::from([Val::Int(0i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_imag_173__v(a: &mut [Val]) -> R {
    Decimal_imag_173(std::mem::take(&mut a[0]))
}
static Decimal_imag_173__D: p::FnDef =
    p::FnDef { name: "imag", qualname: "Decimal.imag", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_conjugate_174(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_conjugate_174__v(a: &mut [Val]) -> R {
    Decimal_conjugate_174(std::mem::take(&mut a[0]))
}
static Decimal_conjugate_174__D: p::FnDef = p::FnDef {
    name: "conjugate",
    qualname: "Decimal.conjugate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal___complex___175(mut self_: Val) -> R {
    return Ok(p::construct(T::Complex, Args::from([p::builtins::float(&self_)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___complex___175__v(a: &mut [Val]) -> R {
    Decimal___complex___175(std::mem::take(&mut a[0]))
}
static Decimal___complex___175__D: p::FnDef = p::FnDef {
    name: "__complex__",
    qualname: "Decimal.__complex__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal__fix_nan_176(mut self_: Val, mut context: Val) -> R {
    let mut payload = Val::Unbound;
    let mut max_payload_len = Val::Unbound;
    payload = p::attr(&self_, S::_int)?;
    max_payload_len = p::sub(&p::attr(&context, S::prec)?, &p::attr(&context, S::clamp)?)?;
    if p::gt(p::len(&payload)?, &max_payload_len)? {
        payload = p::call_method(
            &p::slice(&payload, &p::sub(p::len(&payload)?, &max_payload_len)?, &Val::None, &Val::None)?,
            S::lstrip,
            Args::from([__k(65)]),
        )?;
        return Ok(_dec_from_triple(
            p::attr(&self_, S::_sign)?,
            payload.clone(),
            p::attr(&self_, S::_exp)?,
            Val::Bool(true),
        )?);
    }
    return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__fix_nan_176__v(a: &mut [Val]) -> R {
    Decimal__fix_nan_176(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__fix_nan_176__D: p::FnDef = p::FnDef {
    name: "_fix_nan",
    qualname: "Decimal._fix_nan",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__fix_177(mut self_: Val, mut context: Val) -> R {
    let mut Etiny = Val::Unbound;
    let mut Etop = Val::Unbound;
    let mut exp_max = Val::Unbound;
    let mut new_exp = Val::Unbound;
    let mut exp_min = Val::Unbound;
    let mut ans = Val::Unbound;
    let mut self_is_subnormal = Val::Unbound;
    let mut digits = Val::Unbound;
    let mut rounding_method = Val::Unbound;
    let mut changed = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut self_padded = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::_isnan, Args::default())?)? {
            return Ok(p::call_method(&self_, S::_fix_nan, Args::from([context.clone()]))?);
        } else {
            return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
        }
    }
    Etiny = p::call_method(&context, S::Etiny, Args::default())?;
    Etop = p::call_method(&context, S::Etop, Args::default())?;
    if !p::truthy(&self_)? {
        exp_max =
            p::getitem(&Val::list(vec![p::attr(&context, S::Emax)?, Etop.clone()]), &p::attr(&context, S::clamp)?)?;
        new_exp = p::builtins::min2(p::builtins::max2(p::attr(&self_, S::_exp)?, Etiny.clone())?, exp_max.clone())?;
        if p::ne(&new_exp, &p::attr(&self_, S::_exp)?)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(22)?]))?;
            return Ok(_dec_from_triple(p::attr(&self_, S::_sign)?, __k(65), new_exp.clone(), Val::Bool(false))?);
        } else {
            return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
        }
    }
    exp_min = p::sub(
        &p::add(p::len(&p::attr(&self_, S::_int)?)?, &p::attr(&self_, S::_exp)?)?,
        &p::attr(&context, S::prec)?,
    )?;
    if p::gt(&exp_min, &Etop)? {
        ans = p::call_method(&context, S::_raise_error, Args::from([__g(32)?, __k(124), p::attr(&self_, S::_sign)?]))?;
        p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
        p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
        return Ok(ans.clone());
    }
    self_is_subnormal = p::lt_v(&exp_min, &Etiny)?;
    if p::truthy(&self_is_subnormal)? {
        exp_min = Etiny.clone();
    }
    if p::lt(&p::attr(&self_, S::_exp)?, &exp_min)? {
        digits = p::sub(&p::add(p::len(&p::attr(&self_, S::_int)?)?, &p::attr(&self_, S::_exp)?)?, &exp_min)?;
        if p::lt(&digits, 0i64)? {
            self_ = _dec_from_triple(p::attr(&self_, S::_sign)?, __k(125), p::sub(&exp_min, 1i64)?, Val::Bool(false))?;
            digits = Val::Int(0i64);
        }
        rounding_method = p::getitem(&p::attr(&self_, S::_pick_rounding_function)?, &p::attr(&context, S::rounding)?)?;
        changed = p::call(&rounding_method, Args::from([self_.clone(), digits.clone()]))?;
        coeff = {
            let t178_ = p::slice(&p::attr(&self_, S::_int)?, &Val::None, &digits, &Val::None)?;
            if !p::truthy(&t178_)? { __k(65) } else { t178_ }
        };
        if p::gt(&changed, 0i64)? {
            coeff = Val::Str(p::str(&p::add(&p::builtins::to_int(&coeff)?, 1i64)?)?);
            if p::gt(p::len(&coeff)?, &p::attr(&context, S::prec)?)? {
                coeff = p::slice(&coeff, &Val::None, &Val::Int((-1i64)), &Val::None)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut exp_min)?;
            }
        }
        if p::gt(&exp_min, &Etop)? {
            ans = p::call_method(
                &context,
                S::_raise_error,
                Args::from([__g(32)?, __k(124), p::attr(&self_, S::_sign)?]),
            )?;
        } else {
            ans = _dec_from_triple(p::attr(&self_, S::_sign)?, coeff.clone(), exp_min.clone(), Val::Bool(false))?;
        }
        if (p::truthy(&changed)? && p::truthy(&self_is_subnormal)?) {
            p::call_method(&context, S::_raise_error, Args::from([__g(33)?]))?;
        }
        if p::truthy(&self_is_subnormal)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(31)?]))?;
        }
        if p::truthy(&changed)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
        }
        p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
        if !p::truthy(&ans)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(22)?]))?;
        }
        return Ok(ans.clone());
    }
    if p::truthy(&self_is_subnormal)? {
        p::call_method(&context, S::_raise_error, Args::from([__g(31)?]))?;
    }
    if (p::eq(&p::attr(&context, S::clamp)?, 1i64)? && p::gt(&p::attr(&self_, S::_exp)?, &Etop)?) {
        p::call_method(&context, S::_raise_error, Args::from([__g(22)?]))?;
        self_padded =
            p::add(&p::attr(&self_, S::_int)?, &p::mul(&__k(65), &p::sub(&p::attr(&self_, S::_exp)?, &Etop)?)?)?;
        return Ok(_dec_from_triple(p::attr(&self_, S::_sign)?, self_padded.clone(), Etop.clone(), Val::Bool(false))?);
    }
    return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__fix_177__v(a: &mut [Val]) -> R {
    Decimal__fix_177(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__fix_177__D: p::FnDef = p::FnDef {
    name: "_fix",
    qualname: "Decimal._fix",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__round_down_179(mut self_: Val, mut prec: Val) -> R {
    if p::truthy(&p::call(&__g(53)?, Args::from([p::attr(&self_, S::_int)?, prec.clone()]))?)? {
        return Ok(Val::Int(0i64));
    } else {
        return Ok(Val::Int((-1i64)));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_down_179__v(a: &mut [Val]) -> R {
    Decimal__round_down_179(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_down_179__D: p::FnDef = p::FnDef {
    name: "_round_down",
    qualname: "Decimal._round_down",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_up_180(mut self_: Val, mut prec: Val) -> R {
    return Ok(p::neg(&p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_up_180__v(a: &mut [Val]) -> R {
    Decimal__round_up_180(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_up_180__D: p::FnDef = p::FnDef {
    name: "_round_up",
    qualname: "Decimal._round_up",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_half_up_181(mut self_: Val, mut prec: Val) -> R {
    if p::contains(&__k(126), &p::getitem(&p::attr(&self_, S::_int)?, &prec)?)? {
        return Ok(Val::Int(1i64));
    } else {
        if p::truthy(&p::call(&__g(53)?, Args::from([p::attr(&self_, S::_int)?, prec.clone()]))?)? {
            return Ok(Val::Int(0i64));
        } else {
            return Ok(Val::Int((-1i64)));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_half_up_181__v(a: &mut [Val]) -> R {
    Decimal__round_half_up_181(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_half_up_181__D: p::FnDef = p::FnDef {
    name: "_round_half_up",
    qualname: "Decimal._round_half_up",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_half_down_182(mut self_: Val, mut prec: Val) -> R {
    if p::truthy(&p::call(&__g(54)?, Args::from([p::attr(&self_, S::_int)?, prec.clone()]))?)? {
        return Ok(Val::Int((-1i64)));
    } else {
        return Ok(p::call_method(&self_, S::_round_half_up, Args::from([prec.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_half_down_182__v(a: &mut [Val]) -> R {
    Decimal__round_half_down_182(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_half_down_182__D: p::FnDef = p::FnDef {
    name: "_round_half_down",
    qualname: "Decimal._round_half_down",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_half_even_183(mut self_: Val, mut prec: Val) -> R {
    if (p::truthy(&p::call(&__g(54)?, Args::from([p::attr(&self_, S::_int)?, prec.clone()]))?)?
        && (p::eq(&prec, 0i64)?
            || p::contains(&__k(127), &p::getitem(&p::attr(&self_, S::_int)?, &p::sub(&prec, 1i64)?)?)?))
    {
        return Ok(Val::Int((-1i64)));
    } else {
        return Ok(p::call_method(&self_, S::_round_half_up, Args::from([prec.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_half_even_183__v(a: &mut [Val]) -> R {
    Decimal__round_half_even_183(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_half_even_183__D: p::FnDef = p::FnDef {
    name: "_round_half_even",
    qualname: "Decimal._round_half_even",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_ceiling_184(mut self_: Val, mut prec: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_sign)?)? {
        return Ok(p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?);
    } else {
        return Ok(p::neg(&p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_ceiling_184__v(a: &mut [Val]) -> R {
    Decimal__round_ceiling_184(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_ceiling_184__D: p::FnDef = p::FnDef {
    name: "_round_ceiling",
    qualname: "Decimal._round_ceiling",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_floor_185(mut self_: Val, mut prec: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::_sign)?)? {
        return Ok(p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?);
    } else {
        return Ok(p::neg(&p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_floor_185__v(a: &mut [Val]) -> R {
    Decimal__round_floor_185(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_floor_185__D: p::FnDef = p::FnDef {
    name: "_round_floor",
    qualname: "Decimal._round_floor",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal__round_05up_186(mut self_: Val, mut prec: Val) -> R {
    if (p::truthy(&prec)? && !p::contains(&__k(128), &p::getitem(&p::attr(&self_, S::_int)?, &p::sub(&prec, 1i64)?)?)?)
    {
        return Ok(p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?);
    } else {
        return Ok(p::neg(&p::call_method(&self_, S::_round_down, Args::from([prec.clone()]))?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_05up_186__v(a: &mut [Val]) -> R {
    Decimal__round_05up_186(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal__round_05up_186__D: p::FnDef = p::FnDef {
    name: "_round_05up",
    qualname: "Decimal._round_05up",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn Decimal___round___187(mut self_: Val, mut n: Val) -> R {
    let mut exp = Val::Unbound;
    if !n.is_none() {
        if !p::is_a(&n, T::Int) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(129)]))?);
                return Err(e);
            }
        }
        exp = _dec_from_triple(Val::Int(0i64), __k(125), p::neg(&n)?, Val::Bool(false))?;
        return Ok(p::call_method(&self_, S::quantize, Args::from([exp.clone()]))?);
    }
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::is_nan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(130)]))?);
                return Err(e);
            }
        } else {
            {
                let e = p::raised(p::construct(T::OverflowError, Args::from([__k(131)]))?);
                return Err(e);
            }
        }
    }
    return Ok(p::builtins::to_int(&p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), __g(9)?]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___round___187__v(a: &mut [Val]) -> R {
    Decimal___round___187(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal___round___187__D: p::FnDef = p::FnDef {
    name: "__round__",
    qualname: "Decimal.__round__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn Decimal___floor___188(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::is_nan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(130)]))?);
                return Err(e);
            }
        } else {
            {
                let e = p::raised(p::construct(T::OverflowError, Args::from([__k(131)]))?);
                return Err(e);
            }
        }
    }
    return Ok(p::builtins::to_int(&p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), __g(11)?]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___floor___188__v(a: &mut [Val]) -> R {
    Decimal___floor___188(std::mem::take(&mut a[0]))
}
static Decimal___floor___188__D: p::FnDef = p::FnDef {
    name: "__floor__",
    qualname: "Decimal.__floor__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal___ceil___189(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        if p::truthy(&p::call_method(&self_, S::is_nan, Args::default())?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(130)]))?);
                return Err(e);
            }
        } else {
            {
                let e = p::raised(p::construct(T::OverflowError, Args::from([__k(131)]))?);
                return Err(e);
            }
        }
    }
    return Ok(p::builtins::to_int(&p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), __g(10)?]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___ceil___189__v(a: &mut [Val]) -> R {
    Decimal___ceil___189(std::mem::take(&mut a[0]))
}
static Decimal___ceil___189__D: p::FnDef =
    p::FnDef { name: "__ceil__", qualname: "Decimal.__ceil__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_fma_190(mut self_: Val, mut other: Val, mut third: Val, mut context: Val) -> R {
    let mut product = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    third = _convert_other(third.clone(), Val::Bool(true), Val::Bool(false))?;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        if context.is_none() {
            context = getcontext()?;
        }
        if p::eq_str(&p::attr(&self_, S::_exp)?, "N")? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), self_.clone()]))?);
        }
        if p::eq_str(&p::attr(&other, S::_exp)?, "N")? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), other.clone()]))?);
        }
        if p::eq_str(&p::attr(&self_, S::_exp)?, "n")? {
            product = self_.clone();
        } else {
            if p::eq_str(&p::attr(&other, S::_exp)?, "n")? {
                product = other.clone();
            } else {
                if p::eq_str(&p::attr(&self_, S::_exp)?, "F")? {
                    if !p::truthy(&other)? {
                        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(132)]))?);
                    }
                    product =
                        p::getitem(&__g(62)?, &p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?)?;
                } else {
                    if p::eq_str(&p::attr(&other, S::_exp)?, "F")? {
                        if !p::truthy(&self_)? {
                            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(133)]))?);
                        }
                        product = p::getitem(
                            &__g(62)?,
                            &p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?,
                        )?;
                    }
                }
            }
        }
    } else {
        product = _dec_from_triple(
            p::bitxor(&p::attr(&self_, S::_sign)?, &p::attr(&other, S::_sign)?)?,
            Val::Str(p::str(&p::mul(
                &p::builtins::to_int(&p::attr(&self_, S::_int)?)?,
                &p::builtins::to_int(&p::attr(&other, S::_int)?)?,
            )?)?),
            p::add(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?,
            Val::Bool(false),
        )?;
    }
    return Ok(p::call_method(
        &(*p::bound(&product, "product")?),
        S::__add__,
        Args::from([third.clone(), context.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_fma_190__v(a: &mut [Val]) -> R {
    Decimal_fma_190(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal_fma_190__D: p::FnDef = p::FnDef {
    name: "fma",
    qualname: "Decimal.fma",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::other, p::Kind::Normal),
        (S::third, p::Kind::Normal),
        (S::context, p::Kind::Normal),
    ],
};
pub fn Decimal__power_modulo_191(mut self_: Val, mut other: Val, mut modulo: Val, mut context: Val) -> R {
    let mut self_is_nan = Val::Unbound;
    let mut other_is_nan = Val::Unbound;
    let mut modulo_is_nan = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut base = Val::Unbound;
    let mut exponent = Val::Unbound;
    let mut i = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    modulo = _convert_other(modulo.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&modulo, &Val::NotImplemented) {
        return Ok(modulo.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    self_is_nan = p::call_method(&self_, S::_isnan, Args::default())?;
    other_is_nan = p::call_method(&other, S::_isnan, Args::default())?;
    modulo_is_nan = p::call_method(&modulo, S::_isnan, Args::default())?;
    if (p::truthy(&self_is_nan)? || p::truthy(&other_is_nan)? || p::truthy(&modulo_is_nan)?) {
        if p::eq(&self_is_nan, 2i64)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), self_.clone()]))?);
        }
        if p::eq(&other_is_nan, 2i64)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), other.clone()]))?);
        }
        if p::eq(&modulo_is_nan, 2i64)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(82), modulo.clone()]))?);
        }
        if p::truthy(&self_is_nan)? {
            return Ok(p::call_method(&self_, S::_fix_nan, Args::from([context.clone()]))?);
        }
        if p::truthy(&other_is_nan)? {
            return Ok(p::call_method(&other, S::_fix_nan, Args::from([context.clone()]))?);
        }
        return Ok(p::call_method(&modulo, S::_fix_nan, Args::from([context.clone()]))?);
    }
    if !(p::truthy(&p::call_method(&self_, S::_isinteger, Args::default())?)?
        && p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)?
        && p::truthy(&p::call_method(&modulo, S::_isinteger, Args::default())?)?)
    {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(134)]))?);
    }
    if p::lt(&other, 0i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(135)]))?);
    }
    if !p::truthy(&modulo)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(136)]))?);
    }
    if p::ge(&p::call_method(&modulo, S::adjusted, Args::default())?, &p::attr(&context, S::prec)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(137)]))?);
    }
    if (!p::truthy(&other)? && !p::truthy(&self_)?) {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(138)]))?);
    }
    if p::truthy(&p::call_method(&other, S::_iseven, Args::default())?)? {
        sign = Val::Int(0i64);
    } else {
        sign = p::attr(&self_, S::_sign)?;
    }
    modulo = p::builtins::abs(&p::builtins::to_int(&modulo)?)?;
    base = p::call(&__g(44)?, Args::from([p::call_method(&self_, S::to_integral_value, Args::default())?]))?;
    exponent = p::call(&__g(44)?, Args::from([p::call_method(&other, S::to_integral_value, Args::default())?]))?;
    base = p::modulo(
        &p::mul(
            &p::modulo(&p::attr(&base, S::int)?, &modulo)?,
            &p::call(&__k(86), Args::from([Val::Int(10i64), p::attr(&base, S::exp)?, modulo.clone()]))?,
        )?,
        &modulo,
    )?;
    let mut it192_ = p::range_iter(&[p::attr(&exponent, S::exp)?])?;
    'l194_: while let Some(t193_) = it192_.next()? {
        i = t193_;
        base = p::call(&__k(86), Args::from([base.clone(), Val::Int(10i64), modulo.clone()]))?;
    }
    base = p::call(&__k(86), Args::from([base.clone(), p::attr(&exponent, S::int)?, modulo.clone()]))?;
    return Ok(_dec_from_triple(sign.clone(), Val::Str(p::str(&base)?), Val::Int(0i64), Val::Bool(false))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__power_modulo_191__v(a: &mut [Val]) -> R {
    Decimal__power_modulo_191(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal__power_modulo_191__D: p::FnDef = p::FnDef {
    name: "_power_modulo",
    qualname: "Decimal._power_modulo",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::other, p::Kind::Normal),
        (S::modulo, p::Kind::Normal),
        (S::context, p::Kind::Normal),
    ],
};
pub fn Decimal__power_exact_195(mut self_: Val, mut other: Val, mut p_: Val) -> R {
    let mut x = Val::Unbound;
    let mut xc = Val::Unbound;
    let mut xe = Val::Unbound;
    let mut y = Val::Unbound;
    let mut yc = Val::Unbound;
    let mut ye = Val::Unbound;
    let mut exponent = Val::Unbound;
    let mut ideal_exponent = Val::Unbound;
    let mut zeros = Val::Unbound;
    let mut last_digit = Val::Unbound;
    let mut e = Val::Unbound;
    let mut emax = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut strxc = Val::Unbound;
    let mut m = Val::Unbound;
    let mut n = Val::Unbound;
    let mut xc_bits = Val::Unbound;
    let mut rem = Val::Unbound;
    let mut a = Val::Unbound;
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let mut str_xc = Val::Unbound;
    x = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    let t196_ = p::attr(&x, S::int)?;
    let t197_ = p::attr(&x, S::exp)?;
    xc = t196_;
    xe = t197_;
    'l198_: while p::eq(&p::modulo(&xc, 10i64)?, 0i64)? {
        p::augment(p::Op::FloorDiv, Val::Int(10i64), &mut xc)?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut xe)?;
    }
    y = p::call(&__g(44)?, Args::from([other.clone()]))?;
    let t199_ = p::attr(&y, S::int)?;
    let t200_ = p::attr(&y, S::exp)?;
    yc = t199_;
    ye = t200_;
    'l201_: while p::eq(&p::modulo(&yc, 10i64)?, 0i64)? {
        p::augment(p::Op::FloorDiv, Val::Int(10i64), &mut yc)?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut ye)?;
    }
    if p::eq(&xc, 1i64)? {
        p::augment(p::Op::Mul, yc.clone(), &mut xe)?;
        'l202_: while p::eq(&p::modulo(&xe, 10i64)?, 0i64)? {
            p::augment(p::Op::FloorDiv, Val::Int(10i64), &mut xe)?;
            p::augment(p::Op::Add, Val::Int(1i64), &mut ye)?;
        }
        if p::lt(&ye, 0i64)? {
            return Ok(Val::None);
        }
        exponent = p::mul(&xe, &p::pow(10i64, &ye)?)?;
        if p::eq(&p::attr(&y, S::sign)?, 1i64)? {
            exponent = p::neg(&exponent)?;
        }
        if (p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)?
            && p::eq(&p::attr(&other, S::_sign)?, 0i64)?)
        {
            ideal_exponent = p::mul(&p::attr(&self_, S::_exp)?, &p::builtins::to_int(&other)?)?;
            zeros = p::builtins::min2(p::sub(&exponent, &ideal_exponent)?, p::sub(&p_, 1i64)?)?;
        } else {
            zeros = Val::Int(0i64);
        }
        return Ok(_dec_from_triple(
            Val::Int(0i64),
            p::add(&__k(125), &p::mul(&__k(65), &zeros)?)?,
            p::sub(&exponent, &zeros)?,
            Val::Bool(false),
        )?);
    }
    if p::eq(&p::attr(&y, S::sign)?, 1i64)? {
        last_digit = p::modulo(&xc, 10i64)?;
        if p::contains(&__k(139), &last_digit)? {
            if p::ne(&p::bitand(&xc, &p::neg(&xc)?)?, &xc)? {
                return Ok(Val::None);
            }
            e = p::sub(&p::call(&__g(45)?, Args::from([xc.clone()]))?, 1i64)?;
            emax = p::floordiv(&p::mul(&p_, 93i64)?, 65i64)?;
            if p::ge(&ye, p::len(&Val::Str(p::str(&emax)?))?)? {
                return Ok(Val::None);
            }
            e = _decimal_lshift_exact(p::mul(&e, &yc)?, ye.clone())?;
            xe = _decimal_lshift_exact(p::mul(&xe, &yc)?, ye.clone())?;
            if (e.is_none() || xe.is_none()) {
                return Ok(Val::None);
            }
            if p::gt(&e, &emax)? {
                return Ok(Val::None);
            }
            xc = p::pow(5i64, &e)?;
        } else {
            if p::eq(&last_digit, 5i64)? {
                e = p::floordiv(&p::mul(&p::call(&__g(45)?, Args::from([xc.clone()]))?, 28i64)?, 65i64)?;
                let t203_ = p::call(&__k(105), Args::from([p::pow(5i64, &e)?, xc.clone()]))?;
                let [t204_, t205_] = p::unpack::<2>(&t203_)?;
                xc = t204_;
                remainder = t205_;
                if p::truthy(&remainder)? {
                    return Ok(Val::None);
                }
                'l206_: while p::eq(&p::modulo(&xc, 5i64)?, 0i64)? {
                    p::augment(p::Op::FloorDiv, Val::Int(5i64), &mut xc)?;
                    p::augment(p::Op::Sub, Val::Int(1i64), &mut e)?;
                }
                emax = p::floordiv(&p::mul(&p_, 10i64)?, 3i64)?;
                if p::ge(&ye, p::len(&Val::Str(p::str(&emax)?))?)? {
                    return Ok(Val::None);
                }
                e = _decimal_lshift_exact(p::mul(&e, &yc)?, ye.clone())?;
                xe = _decimal_lshift_exact(p::mul(&xe, &yc)?, ye.clone())?;
                if (e.is_none() || xe.is_none()) {
                    return Ok(Val::None);
                }
                if p::gt(&e, &emax)? {
                    return Ok(Val::None);
                }
                xc = p::pow(2i64, &e)?;
            } else {
                return Ok(Val::None);
            }
        }
        if !p::gt(&xc, 1i64)? {
            return Err(p::raised(
                p::construct(T::AssertionError, Args::from([self_.clone()])).unwrap_or_else(|e| e.val()),
            ));
        }
        if !p::ne(&p::modulo(&xc, 10i64)?, 0i64)? {
            return Err(p::raised(
                p::construct(T::AssertionError, Args::from([self_.clone()])).unwrap_or_else(|e| e.val()),
            ));
        }
        strxc = Val::Str(p::str(&xc)?);
        if p::gt(p::len(&strxc)?, &p_)? {
            return Ok(Val::None);
        }
        xe = p::sub(&p::neg(&e)?, &xe)?;
        return Ok(_dec_from_triple(Val::Int(0i64), strxc.clone(), xe.clone(), Val::Bool(false))?);
    }
    if p::ge(&ye, 0i64)? {
        let t207_ = p::mul(&yc, &p::pow(10i64, &ye)?)?;
        let t208_ = Val::Int(1i64);
        m = t207_;
        n = t208_;
    } else {
        if (p::ne(&xe, 0i64)?
            && p::le(p::len(&Val::Str(p::str(&p::builtins::abs(&p::mul(&yc, &xe)?)?)?))?, &p::neg(&ye)?)?)
        {
            return Ok(Val::None);
        }
        xc_bits = p::call(&__g(45)?, Args::from([xc.clone()]))?;
        if p::le(p::len(&Val::Str(p::str(&p::mul(&p::builtins::abs(&yc)?, &xc_bits)?)?))?, &p::neg(&ye)?)? {
            return Ok(Val::None);
        }
        let t209_ = yc.clone();
        let t210_ = p::pow(10i64, &p::neg(&ye)?)?;
        m = t209_;
        n = t210_;
        'l213_: while ({
            let t211_ = p::modulo(&m, 2i64)?;
            let t212_ = p::modulo(&n, 2i64)?;
            if !p::eq(&t211_, &t212_)? { false } else { p::eq(&t212_, 0i64)? }
        }) {
            p::augment(p::Op::FloorDiv, Val::Int(2i64), &mut m)?;
            p::augment(p::Op::FloorDiv, Val::Int(2i64), &mut n)?;
        }
        'l216_: while ({
            let t214_ = p::modulo(&m, 5i64)?;
            let t215_ = p::modulo(&n, 5i64)?;
            if !p::eq(&t214_, &t215_)? { false } else { p::eq(&t215_, 0i64)? }
        }) {
            p::augment(p::Op::FloorDiv, Val::Int(5i64), &mut m)?;
            p::augment(p::Op::FloorDiv, Val::Int(5i64), &mut n)?;
        }
    }
    if p::gt(&n, 1i64)? {
        if p::le(&(*p::bound(&xc_bits, "xc_bits")?), &n)? {
            return Ok(Val::None);
        }
        let t217_ = p::call(&__k(105), Args::from([xe.clone(), n.clone()]))?;
        let [t218_, t219_] = p::unpack::<2>(&t217_)?;
        xe = t218_;
        rem = t219_;
        if p::ne(&rem, 0i64)? {
            return Ok(Val::None);
        }
        a = p::shl(1i64, &p::neg(&p::floordiv(&p::neg(&p::call(&__g(45)?, Args::from([xc.clone()]))?)?, &n)?)?)?;
        'l220_: loop {
            let t221_ = p::call(&__k(105), Args::from([xc.clone(), p::pow(&a, &p::sub(&n, 1i64)?)?]))?;
            let [t222_, t223_] = p::unpack::<2>(&t221_)?;
            q = t222_;
            r = t223_;
            if p::le(&a, &q)? {
                break 'l220_;
            } else {
                a = p::floordiv(&p::add(&p::mul(&a, &p::sub(&n, 1i64)?)?, &q)?, &n)?;
            }
        }
        if !(p::eq(&a, &(*p::bound(&q, "q")?))? && p::eq(&(*p::bound(&r, "r")?), 0i64)?) {
            return Ok(Val::None);
        }
        xc = a.clone();
    }
    if (p::gt(&xc, 1i64)? && p::gt(&m, &p::floordiv(&p::mul(&p_, 100i64)?, &_log10_lb(xc.clone(), __g(70)?)?)?)?) {
        return Ok(Val::None);
    }
    xc = p::pow(&xc, &m)?;
    p::augment(p::Op::Mul, m.clone(), &mut xe)?;
    if !p::gt(&xc, 1i64)? {
        return Err(p::raised(
            p::construct(T::AssertionError, Args::from([self_.clone()])).unwrap_or_else(|e| e.val()),
        ));
    }
    if !p::ne(&p::modulo(&xc, 10i64)?, 0i64)? {
        return Err(p::raised(
            p::construct(T::AssertionError, Args::from([self_.clone()])).unwrap_or_else(|e| e.val()),
        ));
    }
    str_xc = Val::Str(p::str(&xc)?);
    if p::gt(p::len(&str_xc)?, &p_)? {
        return Ok(Val::None);
    }
    if (p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)?
        && p::eq(&p::attr(&other, S::_sign)?, 0i64)?)
    {
        ideal_exponent = p::mul(&p::attr(&self_, S::_exp)?, &p::builtins::to_int(&other)?)?;
        zeros = p::builtins::min2(p::sub(&xe, &ideal_exponent)?, p::sub(&p_, p::len(&str_xc)?)?)?;
    } else {
        zeros = Val::Int(0i64);
    }
    return Ok(_dec_from_triple(
        Val::Int(0i64),
        p::add(&str_xc, &p::mul(&__k(65), &zeros)?)?,
        p::sub(&xe, &zeros)?,
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__power_exact_195__v(a: &mut [Val]) -> R {
    Decimal__power_exact_195(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__power_exact_195__D: p::FnDef = p::FnDef {
    name: "_power_exact",
    qualname: "Decimal._power_exact",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::p, p::Kind::Normal)],
};
pub fn Decimal___pow___224(mut self_: Val, mut other: Val, mut modulo: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut result_sign = Val::Unbound;
    let mut multiplier = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut self_adj = Val::Unbound;
    let mut exact = Val::Unbound;
    let mut bound = Val::Unbound;
    let mut Etiny = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut x = Val::Unbound;
    let mut xc = Val::Unbound;
    let mut xe = Val::Unbound;
    let mut y = Val::Unbound;
    let mut yc = Val::Unbound;
    let mut ye = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut expdiff = Val::Unbound;
    let mut newcontext = Val::Unbound;
    let mut exception = Val::Unbound;
    if !modulo.is_none() {
        return Ok(p::call_method(
            &self_,
            S::_power_modulo,
            Args::from([other.clone(), modulo.clone(), context.clone()]),
        )?);
    }
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if !p::truthy(&other)? {
        if !p::truthy(&self_)? {
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(140)]))?);
        } else {
            return Ok(__g(60)?);
        }
    }
    result_sign = Val::Int(0i64);
    if p::eq(&p::attr(&self_, S::_sign)?, 1i64)? {
        if p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)? {
            if !p::truthy(&p::call_method(&other, S::_iseven, Args::default())?)? {
                result_sign = Val::Int(1i64);
            }
        } else {
            if p::truthy(&self_)? {
                return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(141)]))?);
            }
        }
        self_ = p::call_method(&self_, S::copy_negate, Args::default())?;
    }
    if !p::truthy(&self_)? {
        if p::eq(&p::attr(&other, S::_sign)?, 0i64)? {
            return Ok(_dec_from_triple(result_sign.clone(), __k(65), Val::Int(0i64), Val::Bool(false))?);
        } else {
            return Ok(p::getitem(&__g(62)?, &result_sign)?);
        }
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        if p::eq(&p::attr(&other, S::_sign)?, 0i64)? {
            return Ok(p::getitem(&__g(62)?, &result_sign)?);
        } else {
            return Ok(_dec_from_triple(result_sign.clone(), __k(65), Val::Int(0i64), Val::Bool(false))?);
        }
    }
    if p::eq(&self_, &__g(60)?)? {
        if p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)? {
            if p::eq(&p::attr(&other, S::_sign)?, 1i64)? {
                multiplier = Val::Int(0i64);
            } else {
                if p::gt(&other, &p::attr(&context, S::prec)?)? {
                    multiplier = p::attr(&context, S::prec)?;
                } else {
                    multiplier = p::builtins::to_int(&other)?;
                }
            }
            exp = p::mul(&p::attr(&self_, S::_exp)?, &multiplier)?;
            if p::lt(&exp, &p::sub(1i64, &p::attr(&context, S::prec)?)?)? {
                exp = p::sub(1i64, &p::attr(&context, S::prec)?)?;
                p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
            }
        } else {
            p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
            p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
            exp = p::sub(1i64, &p::attr(&context, S::prec)?)?;
        }
        return Ok(_dec_from_triple(
            result_sign.clone(),
            p::add(&__k(125), &p::mul(&__k(65), &p::neg(&exp)?)?)?,
            exp.clone(),
            Val::Bool(false),
        )?);
    }
    self_adj = p::call_method(&self_, S::adjusted, Args::default())?;
    if p::truthy(&p::call_method(&other, S::_isinfinity, Args::default())?)? {
        if p::eq(&p::eq_v(&p::attr(&other, S::_sign)?, 0i64)?, &p::lt_v(&self_adj, 0i64)?)? {
            return Ok(_dec_from_triple(result_sign.clone(), __k(65), Val::Int(0i64), Val::Bool(false))?);
        } else {
            return Ok(p::getitem(&__g(62)?, &result_sign)?);
        }
    }
    ans = Val::None;
    exact = Val::Bool(false);
    bound = p::add(
        &p::call_method(&self_, S::_log10_exp_bound, Args::default())?,
        &p::call_method(&other, S::adjusted, Args::default())?,
    )?;
    if p::eq(&p::ge_v(&self_adj, 0i64)?, &p::eq_v(&p::attr(&other, S::_sign)?, 0i64)?)? {
        if p::ge(&bound, p::len(&Val::Str(p::str(&p::attr(&context, S::Emax)?)?))?)? {
            ans = _dec_from_triple(
                result_sign.clone(),
                __k(125),
                p::add(&p::attr(&context, S::Emax)?, 1i64)?,
                Val::Bool(false),
            )?;
        }
    } else {
        Etiny = p::call_method(&context, S::Etiny, Args::default())?;
        if p::ge(&bound, p::len(&Val::Str(p::str(&p::neg(&Etiny)?)?))?)? {
            ans = _dec_from_triple(result_sign.clone(), __k(125), p::sub(&Etiny, 1i64)?, Val::Bool(false))?;
        }
    }
    if ans.is_none() {
        ans = p::call_method(
            &self_,
            S::_power_exact,
            Args::from([other.clone(), p::add(&p::attr(&context, S::prec)?, 1i64)?]),
        )?;
        if !ans.is_none() {
            if p::eq(&result_sign, 1i64)? {
                ans = _dec_from_triple(
                    Val::Int(1i64),
                    p::attr(&ans, S::_int)?,
                    p::attr(&ans, S::_exp)?,
                    Val::Bool(false),
                )?;
            }
            exact = Val::Bool(true);
        }
    }
    if ans.is_none() {
        p_ = p::attr(&context, S::prec)?;
        x = p::call(&__g(44)?, Args::from([self_.clone()]))?;
        let t225_ = p::attr(&x, S::int)?;
        let t226_ = p::attr(&x, S::exp)?;
        xc = t225_;
        xe = t226_;
        y = p::call(&__g(44)?, Args::from([other.clone()]))?;
        let t227_ = p::attr(&y, S::int)?;
        let t228_ = p::attr(&y, S::exp)?;
        yc = t227_;
        ye = t228_;
        if p::eq(&p::attr(&y, S::sign)?, 1i64)? {
            yc = p::neg(&yc)?;
        }
        extra = Val::Int(3i64);
        'l229_: loop {
            let t230_ = _dpower(xc.clone(), xe.clone(), yc.clone(), ye.clone(), p::add(&p_, &extra)?)?;
            let [t231_, t232_] = p::unpack::<2>(&t230_)?;
            coeff = t231_;
            exp = t232_;
            if p::truthy(&p::modulo(
                &coeff,
                &p::mul(5i64, &p::pow(10i64, &p::sub(&p::sub(p::len(&Val::Str(p::str(&coeff)?))?, &p_)?, 1i64)?)?)?,
            )?)? {
                break 'l229_;
            }
            p::augment(p::Op::Add, Val::Int(3i64), &mut extra)?;
        }
        ans = _dec_from_triple(
            result_sign.clone(),
            Val::Str(p::str(&(*p::bound(&coeff, "coeff")?))?),
            (*p::bound(&exp, "exp")?).clone(),
            Val::Bool(false),
        )?;
    }
    if (p::truthy(&exact)? && !p::truthy(&p::call_method(&other, S::_isinteger, Args::default())?)?) {
        if p::le(p::len(&p::attr(&ans, S::_int)?)?, &p::attr(&context, S::prec)?)? {
            expdiff = p::sub(&p::add(&p::attr(&context, S::prec)?, 1i64)?, p::len(&p::attr(&ans, S::_int)?)?)?;
            ans = _dec_from_triple(
                p::attr(&ans, S::_sign)?,
                p::add(&p::attr(&ans, S::_int)?, &p::mul(&__k(65), &expdiff)?)?,
                p::sub(&p::attr(&ans, S::_exp)?, &expdiff)?,
                Val::Bool(false),
            )?;
        }
        newcontext = p::call_method(&context, S::copy, Args::default())?;
        p::call_method(&newcontext, S::clear_flags, Args::default())?;
        let mut it233_ = p::iter(&__g(35)?)?;
        'l235_: while let Some(t234_) = it233_.next()? {
            exception = t234_;
            let t236_ = Val::Int(0i64);
            p::setitem(&p::attr(&newcontext, S::traps)?, &exception, t236_)?;
        }
        ans = p::call_method(&ans, S::_fix, Args::from([newcontext.clone()]))?;
        p::call_method(&newcontext, S::_raise_error, Args::from([__g(28)?]))?;
        if p::truthy(&p::getitem(&p::attr(&newcontext, S::flags)?, &__g(31)?)?)? {
            p::call_method(&newcontext, S::_raise_error, Args::from([__g(33)?]))?;
        }
        if p::truthy(&p::getitem(&p::attr(&newcontext, S::flags)?, &__g(32)?)?)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(32)?, __k(124), p::attr(&ans, S::_sign)?]))?;
        }
        let mut it237_ = p::iter(&Val::tuple([__g(33)?, __g(31)?, __g(28)?, __g(30)?, __g(22)?]))?;
        'l239_: while let Some(t238_) = it237_.next()? {
            exception = t238_;
            if p::truthy(&p::getitem(&p::attr(&newcontext, S::flags)?, &exception)?)? {
                p::call_method(&context, S::_raise_error, Args::from([exception.clone()]))?;
            }
        }
    } else {
        ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    }
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___pow___224__v(a: &mut [Val]) -> R {
    Decimal___pow___224(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal___pow___224__D: p::FnDef = p::FnDef {
    name: "__pow__",
    qualname: "Decimal.__pow__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::other, p::Kind::Normal),
        (S::modulo, p::Kind::Normal),
        (S::context, p::Kind::Normal),
    ],
};
pub fn Decimal___rpow___240(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(false), Val::Bool(false))?;
    if p::same(&other, &Val::NotImplemented) {
        return Ok(other.clone());
    }
    return Ok(p::call_method(&other, S::__pow__, Args::from([self_.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___rpow___240__v(a: &mut [Val]) -> R {
    Decimal___rpow___240(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal___rpow___240__D: p::FnDef = p::FnDef {
    name: "__rpow__",
    qualname: "Decimal.__rpow__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_normalize_241(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut dup = Val::Unbound;
    let mut exp_max = Val::Unbound;
    let mut end = Val::Unbound;
    let mut exp = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
    }
    dup = p::call_method(&self_, S::_fix, Args::from([context.clone()]))?;
    if p::truthy(&p::call_method(&dup, S::_isinfinity, Args::default())?)? {
        return Ok(dup.clone());
    }
    if !p::truthy(&dup)? {
        return Ok(_dec_from_triple(p::attr(&dup, S::_sign)?, __k(65), Val::Int(0i64), Val::Bool(false))?);
    }
    exp_max = p::getitem(
        &Val::list(vec![p::attr(&context, S::Emax)?, p::call_method(&context, S::Etop, Args::default())?]),
        &p::attr(&context, S::clamp)?,
    )?;
    end = Val::Int(p::len(&p::attr(&dup, S::_int)?)?);
    exp = p::attr(&dup, S::_exp)?;
    'l242_: while (p::eq_str(&p::getitem(&p::attr(&dup, S::_int)?, &p::sub(&end, 1i64)?)?, "0")?
        && p::lt(&exp, &exp_max)?)
    {
        p::augment(p::Op::Add, Val::Int(1i64), &mut exp)?;
        p::augment(p::Op::Sub, Val::Int(1i64), &mut end)?;
    }
    return Ok(_dec_from_triple(
        p::attr(&dup, S::_sign)?,
        p::slice(&p::attr(&dup, S::_int)?, &Val::None, &end, &Val::None)?,
        exp.clone(),
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_normalize_241__v(a: &mut [Val]) -> R {
    Decimal_normalize_241(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_normalize_241__D: p::FnDef = p::FnDef {
    name: "normalize",
    qualname: "Decimal.normalize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_quantize_243(mut self_: Val, mut exp: Val, mut rounding: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut self_adjusted = Val::Unbound;
    exp = _convert_other(exp.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    if rounding.is_none() {
        rounding = p::attr(&context, S::rounding)?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&exp, S::_is_special)?)?) {
        ans = p::call_method(&self_, S::_check_nans, Args::from([exp.clone(), context.clone()]))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        if (p::truthy(&p::call_method(&exp, S::_isinfinity, Args::default())?)?
            || p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)?)
        {
            if (p::truthy(&p::call_method(&exp, S::_isinfinity, Args::default())?)?
                && p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)?)
            {
                return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
            }
            return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(142)]))?);
        }
    }
    if !({
        let t244_ = p::call_method(&context, S::Etiny, Args::default())?;
        let t245_ = p::attr(&exp, S::_exp)?;
        if !p::le(&t244_, &t245_)? { false } else { p::le(&t245_, &p::attr(&context, S::Emax)?)? }
    }) {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(143)]))?);
    }
    if !p::truthy(&self_)? {
        ans = _dec_from_triple(p::attr(&self_, S::_sign)?, __k(65), p::attr(&exp, S::_exp)?, Val::Bool(false))?;
        return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    }
    self_adjusted = p::call_method(&self_, S::adjusted, Args::default())?;
    if p::gt(&self_adjusted, &p::attr(&context, S::Emax)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(144)]))?);
    }
    if p::gt(&p::add(&p::sub(&self_adjusted, &p::attr(&exp, S::_exp)?)?, 1i64)?, &p::attr(&context, S::prec)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(145)]))?);
    }
    ans = p::call_method(&self_, S::_rescale, Args::from([p::attr(&exp, S::_exp)?, rounding.clone()]))?;
    if p::gt(&p::call_method(&ans, S::adjusted, Args::default())?, &p::attr(&context, S::Emax)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(144)]))?);
    }
    if p::gt(p::len(&p::attr(&ans, S::_int)?)?, &p::attr(&context, S::prec)?)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(145)]))?);
    }
    if (p::truthy(&ans)? && p::lt(&p::call_method(&ans, S::adjusted, Args::default())?, &p::attr(&context, S::Emin)?)?)
    {
        p::call_method(&context, S::_raise_error, Args::from([__g(31)?]))?;
    }
    if p::gt(&p::attr(&ans, S::_exp)?, &p::attr(&self_, S::_exp)?)? {
        if p::ne(&ans, &self_)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
        }
        p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
    }
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_quantize_243__v(a: &mut [Val]) -> R {
    Decimal_quantize_243(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal_quantize_243__D: p::FnDef = p::FnDef {
    name: "quantize",
    qualname: "Decimal.quantize",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::exp, p::Kind::Normal),
        (S::rounding, p::Kind::Normal),
        (S::context, p::Kind::Normal),
    ],
};
pub fn Decimal_same_quantum_246(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        return Ok({
            let t249_ = {
                let t247_ = p::call_method(&self_, S::is_nan, Args::default())?;
                if p::truthy(&t247_)? { p::call_method(&other, S::is_nan, Args::default())? } else { t247_ }
            };
            if !p::truthy(&t249_)? {
                {
                    let t248_ = p::call_method(&self_, S::is_infinite, Args::default())?;
                    if p::truthy(&t248_)? { p::call_method(&other, S::is_infinite, Args::default())? } else { t248_ }
                }
            } else {
                t249_
            }
        });
    }
    return Ok(p::eq_v(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_same_quantum_246__v(a: &mut [Val]) -> R {
    Decimal_same_quantum_246(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_same_quantum_246__D: p::FnDef = p::FnDef {
    name: "same_quantum",
    qualname: "Decimal.same_quantum",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__rescale_250(mut self_: Val, mut exp: Val, mut rounding: Val) -> R {
    let mut digits = Val::Unbound;
    let mut this_function = Val::Unbound;
    let mut changed = Val::Unbound;
    let mut coeff = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    if !p::truthy(&self_)? {
        return Ok(_dec_from_triple(p::attr(&self_, S::_sign)?, __k(65), exp.clone(), Val::Bool(false))?);
    }
    if p::ge(&p::attr(&self_, S::_exp)?, &exp)? {
        return Ok(_dec_from_triple(
            p::attr(&self_, S::_sign)?,
            p::add(&p::attr(&self_, S::_int)?, &p::mul(&__k(65), &p::sub(&p::attr(&self_, S::_exp)?, &exp)?)?)?,
            exp.clone(),
            Val::Bool(false),
        )?);
    }
    digits = p::sub(&p::add(p::len(&p::attr(&self_, S::_int)?)?, &p::attr(&self_, S::_exp)?)?, &exp)?;
    if p::lt(&digits, 0i64)? {
        self_ = _dec_from_triple(p::attr(&self_, S::_sign)?, __k(125), p::sub(&exp, 1i64)?, Val::Bool(false))?;
        digits = Val::Int(0i64);
    }
    this_function = p::getitem(&p::attr(&self_, S::_pick_rounding_function)?, &rounding)?;
    changed = p::call(&this_function, Args::from([self_.clone(), digits.clone()]))?;
    coeff = {
        let t251_ = p::slice(&p::attr(&self_, S::_int)?, &Val::None, &digits, &Val::None)?;
        if !p::truthy(&t251_)? { __k(65) } else { t251_ }
    };
    if p::eq(&changed, 1i64)? {
        coeff = Val::Str(p::str(&p::add(&p::builtins::to_int(&coeff)?, 1i64)?)?);
    }
    return Ok(_dec_from_triple(p::attr(&self_, S::_sign)?, coeff.clone(), exp.clone(), Val::Bool(false))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__rescale_250__v(a: &mut [Val]) -> R {
    Decimal__rescale_250(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__rescale_250__D: p::FnDef = p::FnDef {
    name: "_rescale",
    qualname: "Decimal._rescale",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::exp, p::Kind::Normal), (S::rounding, p::Kind::Normal)],
};
pub fn Decimal__round_252(mut self_: Val, mut places: Val, mut rounding: Val) -> R {
    let mut ans = Val::Unbound;
    if p::le(&places, 0i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(146)]))?);
            return Err(e);
        }
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || !p::truthy(&self_)?) {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    ans = p::call_method(
        &self_,
        S::_rescale,
        Args::from([
            p::sub(&p::add(&p::call_method(&self_, S::adjusted, Args::default())?, 1i64)?, &places)?,
            rounding.clone(),
        ]),
    )?;
    if p::ne(
        &p::call_method(&ans, S::adjusted, Args::default())?,
        &p::call_method(&self_, S::adjusted, Args::default())?,
    )? {
        ans = p::call_method(
            &ans,
            S::_rescale,
            Args::from([
                p::sub(&p::add(&p::call_method(&ans, S::adjusted, Args::default())?, 1i64)?, &places)?,
                rounding.clone(),
            ]),
        )?;
    }
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__round_252__v(a: &mut [Val]) -> R {
    Decimal__round_252(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal__round_252__D: p::FnDef = p::FnDef {
    name: "_round",
    qualname: "Decimal._round",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::places, p::Kind::Normal), (S::rounding, p::Kind::Normal)],
};
pub fn Decimal_to_integral_exact_253(mut self_: Val, mut rounding: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    if !p::truthy(&self_)? {
        return Ok(_dec_from_triple(p::attr(&self_, S::_sign)?, __k(65), Val::Int(0i64), Val::Bool(false))?);
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if rounding.is_none() {
        rounding = p::attr(&context, S::rounding)?;
    }
    ans = p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), rounding.clone()]))?;
    if p::ne(&ans, &self_)? {
        p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
    }
    p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_to_integral_exact_253__v(a: &mut [Val]) -> R {
    Decimal_to_integral_exact_253(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_to_integral_exact_253__D: p::FnDef = p::FnDef {
    name: "to_integral_exact",
    qualname: "Decimal.to_integral_exact",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::rounding, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_to_integral_value_254(mut self_: Val, mut rounding: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    if rounding.is_none() {
        rounding = p::attr(&context, S::rounding)?;
    }
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    } else {
        return Ok(p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), rounding.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_to_integral_value_254__v(a: &mut [Val]) -> R {
    Decimal_to_integral_value_254(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_to_integral_value_254__D: p::FnDef = p::FnDef {
    name: "to_integral_value",
    qualname: "Decimal.to_integral_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::rounding, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_sqrt_255(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut prec = Val::Unbound;
    let mut op = Val::Unbound;
    let mut e = Val::Unbound;
    let mut c = Val::Unbound;
    let mut l = Val::Unbound;
    let mut shift = Val::Unbound;
    let mut exact = Val::Unbound;
    let mut remainder = Val::Unbound;
    let mut n = Val::Unbound;
    let mut q = Val::Unbound;
    let mut rounding = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
        if p::truthy(&ans)? {
            return Ok(ans.clone());
        }
        if (p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)?
            && p::eq(&p::attr(&self_, S::_sign)?, 0i64)?)
        {
            return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
        }
    }
    if !p::truthy(&self_)? {
        ans = _dec_from_triple(
            p::attr(&self_, S::_sign)?,
            __k(65),
            p::floordiv(&p::attr(&self_, S::_exp)?, 2i64)?,
            Val::Bool(false),
        )?;
        return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    }
    if p::eq(&p::attr(&self_, S::_sign)?, 1i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(147)]))?);
    }
    prec = p::add(&p::attr(&context, S::prec)?, 1i64)?;
    op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    e = p::shr(&p::attr(&op, S::exp)?, 1i64)?;
    if p::truthy(&p::bitand(&p::attr(&op, S::exp)?, 1i64)?)? {
        c = p::mul(&p::attr(&op, S::int)?, 10i64)?;
        l = p::add(&p::shr(p::len(&p::attr(&self_, S::_int)?)?, 1i64)?, 1i64)?;
    } else {
        c = p::attr(&op, S::int)?;
        l = p::shr(&p::add(p::len(&p::attr(&self_, S::_int)?)?, 1i64)?, 1i64)?;
    }
    shift = p::sub(&prec, &l)?;
    if p::ge(&shift, 0i64)? {
        p::augment(p::Op::Mul, p::pow(100i64, &shift)?, &mut c)?;
        exact = Val::Bool(true);
    } else {
        let t256_ = p::call(&__k(105), Args::from([c.clone(), p::pow(100i64, &p::neg(&shift)?)?]))?;
        let [t257_, t258_] = p::unpack::<2>(&t256_)?;
        c = t257_;
        remainder = t258_;
        exact = Val::Bool(!p::truthy(&remainder)?);
    }
    p::augment(p::Op::Sub, shift.clone(), &mut e)?;
    n = p::pow(10i64, &prec)?;
    'l259_: loop {
        q = p::floordiv(&c, &n)?;
        if p::le(&n, &q)? {
            break 'l259_;
        } else {
            n = p::shr(&p::add(&n, &q)?, 1i64)?;
        }
    }
    exact = {
        let t260_ = exact.clone();
        if p::truthy(&t260_)? { p::eq_v(&p::mul(&n, &n)?, &c)? } else { t260_ }
    };
    if p::truthy(&exact)? {
        if p::ge(&shift, 0i64)? {
            p::augment(p::Op::FloorDiv, p::pow(10i64, &shift)?, &mut n)?;
        } else {
            p::augment(p::Op::Mul, p::pow(10i64, &p::neg(&shift)?)?, &mut n)?;
        }
        p::augment(p::Op::Add, shift.clone(), &mut e)?;
    } else {
        if p::eq(&p::modulo(&n, 5i64)?, 0i64)? {
            p::augment(p::Op::Add, Val::Int(1i64), &mut n)?;
        }
    }
    ans = _dec_from_triple(Val::Int(0i64), Val::Str(p::str(&n)?), e.clone(), Val::Bool(false))?;
    context = p::call_method(&context, S::_shallow_copy, Args::default())?;
    rounding = p::call_method(&context, S::_set_rounding, Args::from([__g(9)?]))?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    let t261_ = rounding.clone();
    p::set_attr(&context, S::rounding, t261_)?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_sqrt_255__v(a: &mut [Val]) -> R {
    Decimal_sqrt_255(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_sqrt_255__D: p::FnDef = p::FnDef {
    name: "sqrt",
    qualname: "Decimal.sqrt",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_max_262(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sn = Val::Unbound;
    let mut on = Val::Unbound;
    let mut c = Val::Unbound;
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        sn = p::call_method(&self_, S::_isnan, Args::default())?;
        on = p::call_method(&other, S::_isnan, Args::default())?;
        if (p::truthy(&sn)? || p::truthy(&on)?) {
            if (p::eq(&on, 1i64)? && p::eq(&sn, 0i64)?) {
                return Ok(p::call_method(&self_, S::_fix, Args::from([context.clone()]))?);
            }
            if (p::eq(&sn, 1i64)? && p::eq(&on, 0i64)?) {
                return Ok(p::call_method(&other, S::_fix, Args::from([context.clone()]))?);
            }
            return Ok(p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?);
        }
    }
    c = p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?;
    if p::eq(&c, 0i64)? {
        c = p::call_method(&self_, S::compare_total, Args::from([other.clone()]))?;
    }
    if p::eq(&c, (-1i64))? {
        ans = other.clone();
    } else {
        ans = self_.clone();
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_max_262__v(a: &mut [Val]) -> R {
    Decimal_max_262(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_max_262__D: p::FnDef = p::FnDef {
    name: "max",
    qualname: "Decimal.max",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_min_263(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sn = Val::Unbound;
    let mut on = Val::Unbound;
    let mut c = Val::Unbound;
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        sn = p::call_method(&self_, S::_isnan, Args::default())?;
        on = p::call_method(&other, S::_isnan, Args::default())?;
        if (p::truthy(&sn)? || p::truthy(&on)?) {
            if (p::eq(&on, 1i64)? && p::eq(&sn, 0i64)?) {
                return Ok(p::call_method(&self_, S::_fix, Args::from([context.clone()]))?);
            }
            if (p::eq(&sn, 1i64)? && p::eq(&on, 0i64)?) {
                return Ok(p::call_method(&other, S::_fix, Args::from([context.clone()]))?);
            }
            return Ok(p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?);
        }
    }
    c = p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?;
    if p::eq(&c, 0i64)? {
        c = p::call_method(&self_, S::compare_total, Args::from([other.clone()]))?;
    }
    if p::eq(&c, (-1i64))? {
        ans = self_.clone();
    } else {
        ans = other.clone();
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_min_263__v(a: &mut [Val]) -> R {
    Decimal_min_263(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_min_263__D: p::FnDef = p::FnDef {
    name: "min",
    qualname: "Decimal.min",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__isinteger_264(mut self_: Val) -> R {
    let mut rest = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        return Ok(Val::Bool(false));
    }
    if p::ge(&p::attr(&self_, S::_exp)?, 0i64)? {
        return Ok(Val::Bool(true));
    }
    rest = p::slice(&p::attr(&self_, S::_int)?, &p::attr(&self_, S::_exp)?, &Val::None, &Val::None)?;
    return Ok(p::eq_v(&rest, &p::mul(&__k(65), p::len(&rest)?)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__isinteger_264__v(a: &mut [Val]) -> R {
    Decimal__isinteger_264(std::mem::take(&mut a[0]))
}
static Decimal__isinteger_264__D: p::FnDef = p::FnDef {
    name: "_isinteger",
    qualname: "Decimal._isinteger",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal__iseven_265(mut self_: Val) -> R {
    if (!p::truthy(&self_)? || p::gt(&p::attr(&self_, S::_exp)?, 0i64)?) {
        return Ok(Val::Bool(true));
    }
    return Ok(Val::Bool(p::contains(
        &__k(127),
        &p::getitem(&p::attr(&self_, S::_int)?, &p::add((-1i64), &p::attr(&self_, S::_exp)?)?)?,
    )?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__iseven_265__v(a: &mut [Val]) -> R {
    Decimal__iseven_265(std::mem::take(&mut a[0]))
}
static Decimal__iseven_265__D: p::FnDef =
    p::FnDef { name: "_iseven", qualname: "Decimal._iseven", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_adjusted_266(mut self_: Val) -> R {
    let r268_: R<()> = 'try267_: {
        return Ok(
            p::t!('try267_, p::sub(&p::t!('try267_, p::add(&p::t!('try267_, p::attr(&self_, S::_exp)), p::t!('try267_, p::len(&p::t!('try267_, p::attr(&self_, S::_int)))))), 1i64)),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r268_ {
        Ok(()) => {}
        Err(e269_) => {
            if e269_.is(T::TypeError) {
                return Ok(Val::Int(0i64));
            } else {
                return Err(e269_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_adjusted_266__v(a: &mut [Val]) -> R {
    Decimal_adjusted_266(std::mem::take(&mut a[0]))
}
static Decimal_adjusted_266__D: p::FnDef =
    p::FnDef { name: "adjusted", qualname: "Decimal.adjusted", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_canonical_270(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_canonical_270__v(a: &mut [Val]) -> R {
    Decimal_canonical_270(std::mem::take(&mut a[0]))
}
static Decimal_canonical_270__D: p::FnDef = p::FnDef {
    name: "canonical",
    qualname: "Decimal.canonical",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_compare_signal_271(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    ans = p::call_method(&self_, S::_compare_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    return Ok(p::call_method(&self_, S::compare, Args::from([other.clone()]).with(S::context, context.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_compare_signal_271__v(a: &mut [Val]) -> R {
    Decimal_compare_signal_271(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_compare_signal_271__D: p::FnDef = p::FnDef {
    name: "compare_signal",
    qualname: "Decimal.compare_signal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_compare_total_272(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sign = Val::Unbound;
    let mut self_nan = Val::Unbound;
    let mut other_nan = Val::Unbound;
    let mut self_key = Val::Unbound;
    let mut other_key = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (p::truthy(&p::attr(&self_, S::_sign)?)? && !p::truthy(&p::attr(&other, S::_sign)?)?) {
        return Ok(__g(61)?);
    }
    if (!p::truthy(&p::attr(&self_, S::_sign)?)? && p::truthy(&p::attr(&other, S::_sign)?)?) {
        return Ok(__g(60)?);
    }
    sign = p::attr(&self_, S::_sign)?;
    self_nan = p::call_method(&self_, S::_isnan, Args::default())?;
    other_nan = p::call_method(&other, S::_isnan, Args::default())?;
    if (p::truthy(&self_nan)? || p::truthy(&other_nan)?) {
        if p::eq(&self_nan, &other_nan)? {
            self_key = Val::tuple([Val::Int(p::len(&p::attr(&self_, S::_int)?)?), p::attr(&self_, S::_int)?]);
            other_key = Val::tuple([Val::Int(p::len(&p::attr(&other, S::_int)?)?), p::attr(&other, S::_int)?]);
            if p::lt(&self_key, &other_key)? {
                if p::truthy(&sign)? {
                    return Ok(__g(60)?);
                } else {
                    return Ok(__g(61)?);
                }
            }
            if p::gt(&self_key, &other_key)? {
                if p::truthy(&sign)? {
                    return Ok(__g(61)?);
                } else {
                    return Ok(__g(60)?);
                }
            }
            return Ok(__g(59)?);
        }
        if p::truthy(&sign)? {
            if p::eq(&self_nan, 1i64)? {
                return Ok(__g(61)?);
            }
            if p::eq(&other_nan, 1i64)? {
                return Ok(__g(60)?);
            }
            if p::eq(&self_nan, 2i64)? {
                return Ok(__g(61)?);
            }
            if p::eq(&other_nan, 2i64)? {
                return Ok(__g(60)?);
            }
        } else {
            if p::eq(&self_nan, 1i64)? {
                return Ok(__g(60)?);
            }
            if p::eq(&other_nan, 1i64)? {
                return Ok(__g(61)?);
            }
            if p::eq(&self_nan, 2i64)? {
                return Ok(__g(60)?);
            }
            if p::eq(&other_nan, 2i64)? {
                return Ok(__g(61)?);
            }
        }
    }
    if p::lt(&self_, &other)? {
        return Ok(__g(61)?);
    }
    if p::gt(&self_, &other)? {
        return Ok(__g(60)?);
    }
    if p::lt(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)? {
        if p::truthy(&sign)? {
            return Ok(__g(60)?);
        } else {
            return Ok(__g(61)?);
        }
    }
    if p::gt(&p::attr(&self_, S::_exp)?, &p::attr(&other, S::_exp)?)? {
        if p::truthy(&sign)? {
            return Ok(__g(61)?);
        } else {
            return Ok(__g(60)?);
        }
    }
    return Ok(__g(59)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_compare_total_272__v(a: &mut [Val]) -> R {
    Decimal_compare_total_272(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_compare_total_272__D: p::FnDef = p::FnDef {
    name: "compare_total",
    qualname: "Decimal.compare_total",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_compare_total_mag_273(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut s = Val::Unbound;
    let mut o = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    s = p::call_method(&self_, S::copy_abs, Args::default())?;
    o = p::call_method(&other, S::copy_abs, Args::default())?;
    return Ok(p::call_method(&s, S::compare_total, Args::from([o.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_compare_total_mag_273__v(a: &mut [Val]) -> R {
    Decimal_compare_total_mag_273(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_compare_total_mag_273__D: p::FnDef = p::FnDef {
    name: "compare_total_mag",
    qualname: "Decimal.compare_total_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_copy_abs_274(mut self_: Val) -> R {
    return Ok(_dec_from_triple(
        Val::Int(0i64),
        p::attr(&self_, S::_int)?,
        p::attr(&self_, S::_exp)?,
        p::attr(&self_, S::_is_special)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_copy_abs_274__v(a: &mut [Val]) -> R {
    Decimal_copy_abs_274(std::mem::take(&mut a[0]))
}
static Decimal_copy_abs_274__D: p::FnDef =
    p::FnDef { name: "copy_abs", qualname: "Decimal.copy_abs", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_copy_negate_275(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_sign)?)? {
        return Ok(_dec_from_triple(
            Val::Int(0i64),
            p::attr(&self_, S::_int)?,
            p::attr(&self_, S::_exp)?,
            p::attr(&self_, S::_is_special)?,
        )?);
    } else {
        return Ok(_dec_from_triple(
            Val::Int(1i64),
            p::attr(&self_, S::_int)?,
            p::attr(&self_, S::_exp)?,
            p::attr(&self_, S::_is_special)?,
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_copy_negate_275__v(a: &mut [Val]) -> R {
    Decimal_copy_negate_275(std::mem::take(&mut a[0]))
}
static Decimal_copy_negate_275__D: p::FnDef = p::FnDef {
    name: "copy_negate",
    qualname: "Decimal.copy_negate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_copy_sign_276(mut self_: Val, mut other: Val, mut context: Val) -> R {
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(_dec_from_triple(
        p::attr(&other, S::_sign)?,
        p::attr(&self_, S::_int)?,
        p::attr(&self_, S::_exp)?,
        p::attr(&self_, S::_is_special)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_copy_sign_276__v(a: &mut [Val]) -> R {
    Decimal_copy_sign_276(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_copy_sign_276__D: p::FnDef = p::FnDef {
    name: "copy_sign",
    qualname: "Decimal.copy_sign",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_exp_277(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut adj = Val::Unbound;
    let mut op = Val::Unbound;
    let mut c = Val::Unbound;
    let mut e = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut exp = Val::Unbound;
    let mut rounding = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, (-1i64))? {
        return Ok(__g(59)?);
    }
    if !p::truthy(&self_)? {
        return Ok(__g(60)?);
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, 1i64)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    p_ = p::attr(&context, S::prec)?;
    adj = p::call_method(&self_, S::adjusted, Args::default())?;
    if (p::eq(&p::attr(&self_, S::_sign)?, 0i64)?
        && p::gt(&adj, p::len(&Val::Str(p::str(&p::mul(&p::add(&p::attr(&context, S::Emax)?, 1i64)?, 3i64)?)?))?)?)
    {
        ans =
            _dec_from_triple(Val::Int(0i64), __k(125), p::add(&p::attr(&context, S::Emax)?, 1i64)?, Val::Bool(false))?;
    } else {
        if (p::eq(&p::attr(&self_, S::_sign)?, 1i64)?
            && p::gt(
                &adj,
                p::len(&Val::Str(p::str(&p::mul(
                    &p::add(&p::neg(&p::call_method(&context, S::Etiny, Args::default())?)?, 1i64)?,
                    3i64,
                )?)?))?,
            )?)
        {
            ans = _dec_from_triple(
                Val::Int(0i64),
                __k(125),
                p::sub(&p::call_method(&context, S::Etiny, Args::default())?, 1i64)?,
                Val::Bool(false),
            )?;
        } else {
            if (p::eq(&p::attr(&self_, S::_sign)?, 0i64)? && p::lt(&adj, &p::neg(&p_)?)?) {
                ans = _dec_from_triple(
                    Val::Int(0i64),
                    p::add(&p::add(&__k(125), &p::mul(&__k(65), &p::sub(&p_, 1i64)?)?)?, &__k(125))?,
                    p::neg(&p_)?,
                    Val::Bool(false),
                )?;
            } else {
                if (p::eq(&p::attr(&self_, S::_sign)?, 1i64)? && p::lt(&adj, &p::sub(&p::neg(&p_)?, 1i64)?)?) {
                    ans = _dec_from_triple(
                        Val::Int(0i64),
                        p::mul(&__k(44), &p::add(&p_, 1i64)?)?,
                        p::sub(&p::neg(&p_)?, 1i64)?,
                        Val::Bool(false),
                    )?;
                } else {
                    op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
                    let t278_ = p::attr(&op, S::int)?;
                    let t279_ = p::attr(&op, S::exp)?;
                    c = t278_;
                    e = t279_;
                    if p::eq(&p::attr(&op, S::sign)?, 1i64)? {
                        c = p::neg(&c)?;
                    }
                    extra = Val::Int(3i64);
                    'l280_: loop {
                        let t281_ = _dexp(c.clone(), e.clone(), p::add(&p_, &extra)?)?;
                        let [t282_, t283_] = p::unpack::<2>(&t281_)?;
                        coeff = t282_;
                        exp = t283_;
                        if p::truthy(&p::modulo(
                            &coeff,
                            &p::mul(
                                5i64,
                                &p::pow(10i64, &p::sub(&p::sub(p::len(&Val::Str(p::str(&coeff)?))?, &p_)?, 1i64)?)?,
                            )?,
                        )?)? {
                            break 'l280_;
                        }
                        p::augment(p::Op::Add, Val::Int(3i64), &mut extra)?;
                    }
                    ans = _dec_from_triple(
                        Val::Int(0i64),
                        Val::Str(p::str(&(*p::bound(&coeff, "coeff")?))?),
                        (*p::bound(&exp, "exp")?).clone(),
                        Val::Bool(false),
                    )?;
                }
            }
        }
    }
    context = p::call_method(&context, S::_shallow_copy, Args::default())?;
    rounding = p::call_method(&context, S::_set_rounding, Args::from([__g(9)?]))?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    let t284_ = rounding.clone();
    p::set_attr(&context, S::rounding, t284_)?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_exp_277__v(a: &mut [Val]) -> R {
    Decimal_exp_277(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_exp_277__D: p::FnDef = p::FnDef {
    name: "exp",
    qualname: "Decimal.exp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_is_canonical_285(mut self_: Val) -> R {
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_canonical_285__v(a: &mut [Val]) -> R {
    Decimal_is_canonical_285(std::mem::take(&mut a[0]))
}
static Decimal_is_canonical_285__D: p::FnDef = p::FnDef {
    name: "is_canonical",
    qualname: "Decimal.is_canonical",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_is_finite_286(mut self_: Val) -> R {
    return Ok(Val::Bool(!p::truthy(&p::attr(&self_, S::_is_special)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_finite_286__v(a: &mut [Val]) -> R {
    Decimal_is_finite_286(std::mem::take(&mut a[0]))
}
static Decimal_is_finite_286__D: p::FnDef = p::FnDef {
    name: "is_finite",
    qualname: "Decimal.is_finite",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_is_infinite_287(mut self_: Val) -> R {
    return Ok(p::eq_v(&p::attr(&self_, S::_exp)?, &__k(69))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_infinite_287__v(a: &mut [Val]) -> R {
    Decimal_is_infinite_287(std::mem::take(&mut a[0]))
}
static Decimal_is_infinite_287__D: p::FnDef = p::FnDef {
    name: "is_infinite",
    qualname: "Decimal.is_infinite",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_is_nan_288(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&__k(74), &p::attr(&self_, S::_exp)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_nan_288__v(a: &mut [Val]) -> R {
    Decimal_is_nan_288(std::mem::take(&mut a[0]))
}
static Decimal_is_nan_288__D: p::FnDef =
    p::FnDef { name: "is_nan", qualname: "Decimal.is_nan", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_is_normal_289(mut self_: Val, mut context: Val) -> R {
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || !p::truthy(&self_)?) {
        return Ok(Val::Bool(false));
    }
    if context.is_none() {
        context = getcontext()?;
    }
    return Ok(p::le_v(&p::attr(&context, S::Emin)?, &p::call_method(&self_, S::adjusted, Args::default())?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_normal_289__v(a: &mut [Val]) -> R {
    Decimal_is_normal_289(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_is_normal_289__D: p::FnDef = p::FnDef {
    name: "is_normal",
    qualname: "Decimal.is_normal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_is_qnan_290(mut self_: Val) -> R {
    return Ok(p::eq_v(&p::attr(&self_, S::_exp)?, &__k(42))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_qnan_290__v(a: &mut [Val]) -> R {
    Decimal_is_qnan_290(std::mem::take(&mut a[0]))
}
static Decimal_is_qnan_290__D: p::FnDef =
    p::FnDef { name: "is_qnan", qualname: "Decimal.is_qnan", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_is_signed_291(mut self_: Val) -> R {
    return Ok(p::eq_v(&p::attr(&self_, S::_sign)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_signed_291__v(a: &mut [Val]) -> R {
    Decimal_is_signed_291(std::mem::take(&mut a[0]))
}
static Decimal_is_signed_291__D: p::FnDef = p::FnDef {
    name: "is_signed",
    qualname: "Decimal.is_signed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_is_snan_292(mut self_: Val) -> R {
    return Ok(p::eq_v(&p::attr(&self_, S::_exp)?, &__k(68))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_snan_292__v(a: &mut [Val]) -> R {
    Decimal_is_snan_292(std::mem::take(&mut a[0]))
}
static Decimal_is_snan_292__D: p::FnDef =
    p::FnDef { name: "is_snan", qualname: "Decimal.is_snan", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_is_subnormal_293(mut self_: Val, mut context: Val) -> R {
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || !p::truthy(&self_)?) {
        return Ok(Val::Bool(false));
    }
    if context.is_none() {
        context = getcontext()?;
    }
    return Ok(p::lt_v(&p::call_method(&self_, S::adjusted, Args::default())?, &p::attr(&context, S::Emin)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_subnormal_293__v(a: &mut [Val]) -> R {
    Decimal_is_subnormal_293(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_is_subnormal_293__D: p::FnDef = p::FnDef {
    name: "is_subnormal",
    qualname: "Decimal.is_subnormal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_is_zero_294(mut self_: Val) -> R {
    return Ok((if !p::truthy(&p::attr(&self_, S::_is_special)?)? {
        p::eq_v(&p::attr(&self_, S::_int)?, &__k(65))?
    } else {
        Val::Bool(false)
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_is_zero_294__v(a: &mut [Val]) -> R {
    Decimal_is_zero_294(std::mem::take(&mut a[0]))
}
static Decimal_is_zero_294__D: p::FnDef =
    p::FnDef { name: "is_zero", qualname: "Decimal.is_zero", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal__ln_exp_bound_296(mut self_: Val) -> R {
    let mut adj = Val::Unbound;
    let mut op = Val::Unbound;
    let mut c = Val::Unbound;
    let mut e = Val::Unbound;
    let mut num = Val::Unbound;
    let mut den = Val::Unbound;
    adj = p::sub(&p::add(&p::attr(&self_, S::_exp)?, p::len(&p::attr(&self_, S::_int)?)?)?, 1i64)?;
    if p::ge(&adj, 1i64)? {
        return Ok(p::sub(p::len(&Val::Str(p::str(&p::floordiv(&p::mul(&adj, 23i64)?, 10i64)?)?))?, 1i64)?);
    }
    if p::le(&adj, (-2i64))? {
        return Ok(p::sub(
            p::len(&Val::Str(p::str(&p::floordiv(&p::mul(&p::sub((-1i64), &adj)?, 23i64)?, 10i64)?)?))?,
            1i64,
        )?);
    }
    op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    let t297_ = p::attr(&op, S::int)?;
    let t298_ = p::attr(&op, S::exp)?;
    c = t297_;
    e = t298_;
    if p::eq(&adj, 0i64)? {
        num = Val::Str(p::str(&p::sub(&c, &p::pow(10i64, &p::neg(&e)?)?)?)?);
        den = Val::Str(p::str(&c)?);
        return Ok(p::sub(&p::sub(p::len(&num)?, p::len(&den)?)?, &p::lt_v(&num, &den)?)?);
    }
    return Ok(p::sub(&p::add(&e, p::len(&Val::Str(p::str(&p::sub(&p::pow(10i64, &p::neg(&e)?)?, &c)?)?))?)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__ln_exp_bound_296__v(a: &mut [Val]) -> R {
    Decimal__ln_exp_bound_296(std::mem::take(&mut a[0]))
}
static Decimal__ln_exp_bound_296__D: p::FnDef = p::FnDef {
    name: "_ln_exp_bound",
    qualname: "Decimal._ln_exp_bound",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_ln_299(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut op = Val::Unbound;
    let mut c = Val::Unbound;
    let mut e = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut places = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut rounding = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if !p::truthy(&self_)? {
        return Ok(__g(57)?);
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, 1i64)? {
        return Ok(__g(56)?);
    }
    if p::eq(&self_, &__g(60)?)? {
        return Ok(__g(59)?);
    }
    if p::eq(&p::attr(&self_, S::_sign)?, 1i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(148)]))?);
    }
    op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    let t300_ = p::attr(&op, S::int)?;
    let t301_ = p::attr(&op, S::exp)?;
    c = t300_;
    e = t301_;
    p_ = p::attr(&context, S::prec)?;
    places = p::add(&p::sub(&p_, &p::call_method(&self_, S::_ln_exp_bound, Args::default())?)?, 2i64)?;
    'l302_: loop {
        coeff = _dlog(c.clone(), e.clone(), places.clone())?;
        if p::truthy(&p::modulo(
            &coeff,
            &p::mul(
                5i64,
                &p::pow(10i64, &p::sub(&p::sub(p::len(&Val::Str(p::str(&p::builtins::abs(&coeff)?)?))?, &p_)?, 1i64)?)?,
            )?,
        )?)? {
            break 'l302_;
        }
        p::augment(p::Op::Add, Val::Int(3i64), &mut places)?;
    }
    ans = _dec_from_triple(
        p::builtins::to_int(&p::lt_v(&(*p::bound(&coeff, "coeff")?), 0i64)?)?,
        Val::Str(p::str(&p::builtins::abs(&(*p::bound(&coeff, "coeff")?))?)?),
        p::neg(&places)?,
        Val::Bool(false),
    )?;
    context = p::call_method(&context, S::_shallow_copy, Args::default())?;
    rounding = p::call_method(&context, S::_set_rounding, Args::from([__g(9)?]))?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    let t303_ = rounding.clone();
    p::set_attr(&context, S::rounding, t303_)?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_ln_299__v(a: &mut [Val]) -> R {
    Decimal_ln_299(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_ln_299__D: p::FnDef = p::FnDef {
    name: "ln",
    qualname: "Decimal.ln",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__log10_exp_bound_304(mut self_: Val) -> R {
    let mut adj = Val::Unbound;
    let mut op = Val::Unbound;
    let mut c = Val::Unbound;
    let mut e = Val::Unbound;
    let mut num = Val::Unbound;
    let mut den = Val::Unbound;
    adj = p::sub(&p::add(&p::attr(&self_, S::_exp)?, p::len(&p::attr(&self_, S::_int)?)?)?, 1i64)?;
    if p::ge(&adj, 1i64)? {
        return Ok(p::sub(p::len(&Val::Str(p::str(&adj)?))?, 1i64)?);
    }
    if p::le(&adj, (-2i64))? {
        return Ok(p::sub(p::len(&Val::Str(p::str(&p::sub((-1i64), &adj)?)?))?, 1i64)?);
    }
    op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
    let t305_ = p::attr(&op, S::int)?;
    let t306_ = p::attr(&op, S::exp)?;
    c = t305_;
    e = t306_;
    if p::eq(&adj, 0i64)? {
        num = Val::Str(p::str(&p::sub(&c, &p::pow(10i64, &p::neg(&e)?)?)?)?);
        den = Val::Str(p::str(&p::mul(231i64, &c)?)?);
        return Ok(p::add(&p::sub(&p::sub(p::len(&num)?, p::len(&den)?)?, &p::lt_v(&num, &den)?)?, 2i64)?);
    }
    num = Val::Str(p::str(&p::sub(&p::pow(10i64, &p::neg(&e)?)?, &c)?)?);
    return Ok(p::sub(&p::sub(&p::add(p::len(&num)?, &e)?, &p::lt_v(&num, &__k(149))?)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__log10_exp_bound_304__v(a: &mut [Val]) -> R {
    Decimal__log10_exp_bound_304(std::mem::take(&mut a[0]))
}
static Decimal__log10_exp_bound_304__D: p::FnDef = p::FnDef {
    name: "_log10_exp_bound",
    qualname: "Decimal._log10_exp_bound",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal_log10_307(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut op = Val::Unbound;
    let mut c = Val::Unbound;
    let mut e = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut places = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut rounding = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if !p::truthy(&self_)? {
        return Ok(__g(57)?);
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, 1i64)? {
        return Ok(__g(56)?);
    }
    if p::eq(&p::attr(&self_, S::_sign)?, 1i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?, __k(150)]))?);
    }
    if (p::eq_str(&p::at(&p::attr(&self_, S::_int)?, 0i64)?, "1")?
        && p::eq(
            &p::slice(&p::attr(&self_, S::_int)?, &Val::Int(1i64), &Val::None, &Val::None)?,
            &p::mul(&__k(65), &p::sub(p::len(&p::attr(&self_, S::_int)?)?, 1i64)?)?,
        )?)
    {
        ans = p::call(
            &__g(41)?,
            Args::from([p::sub(&p::add(&p::attr(&self_, S::_exp)?, p::len(&p::attr(&self_, S::_int)?)?)?, 1i64)?]),
        )?;
    } else {
        op = p::call(&__g(44)?, Args::from([self_.clone()]))?;
        let t308_ = p::attr(&op, S::int)?;
        let t309_ = p::attr(&op, S::exp)?;
        c = t308_;
        e = t309_;
        p_ = p::attr(&context, S::prec)?;
        places = p::add(&p::sub(&p_, &p::call_method(&self_, S::_log10_exp_bound, Args::default())?)?, 2i64)?;
        'l310_: loop {
            coeff = _dlog10(c.clone(), e.clone(), places.clone())?;
            if p::truthy(&p::modulo(
                &coeff,
                &p::mul(
                    5i64,
                    &p::pow(
                        10i64,
                        &p::sub(&p::sub(p::len(&Val::Str(p::str(&p::builtins::abs(&coeff)?)?))?, &p_)?, 1i64)?,
                    )?,
                )?,
            )?)? {
                break 'l310_;
            }
            p::augment(p::Op::Add, Val::Int(3i64), &mut places)?;
        }
        ans = _dec_from_triple(
            p::builtins::to_int(&p::lt_v(&(*p::bound(&coeff, "coeff")?), 0i64)?)?,
            Val::Str(p::str(&p::builtins::abs(&(*p::bound(&coeff, "coeff")?))?)?),
            p::neg(&places)?,
            Val::Bool(false),
        )?;
    }
    context = p::call_method(&context, S::_shallow_copy, Args::default())?;
    rounding = p::call_method(&context, S::_set_rounding, Args::from([__g(9)?]))?;
    ans = p::call_method(&ans, S::_fix, Args::from([context.clone()]))?;
    let t311_ = rounding.clone();
    p::set_attr(&context, S::rounding, t311_)?;
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_log10_307__v(a: &mut [Val]) -> R {
    Decimal_log10_307(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_log10_307__D: p::FnDef = p::FnDef {
    name: "log10",
    qualname: "Decimal.log10",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_logb_312(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(__g(56)?);
    }
    if !p::truthy(&self_)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(25)?, __k(151), Val::Int(1i64)]))?);
    }
    ans = p::call(&__g(41)?, Args::from([p::call_method(&self_, S::adjusted, Args::default())?]))?;
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_logb_312__v(a: &mut [Val]) -> R {
    Decimal_logb_312(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_logb_312__D: p::FnDef = p::FnDef {
    name: "logb",
    qualname: "Decimal.logb",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal__islogical_313(mut self_: Val) -> R {
    let mut dig = Val::Unbound;
    if (p::ne(&p::attr(&self_, S::_sign)?, 0i64)? || p::ne(&p::attr(&self_, S::_exp)?, 0i64)?) {
        return Ok(Val::Bool(false));
    }
    let mut it314_ = p::iter(&p::attr(&self_, S::_int)?)?;
    'l316_: while let Some(t315_) = it314_.next()? {
        dig = t315_;
        if !p::contains(&__k(152), &dig)? {
            return Ok(Val::Bool(false));
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__islogical_313__v(a: &mut [Val]) -> R {
    Decimal__islogical_313(std::mem::take(&mut a[0]))
}
static Decimal__islogical_313__D: p::FnDef = p::FnDef {
    name: "_islogical",
    qualname: "Decimal._islogical",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal__fill_logical_317(mut self_: Val, mut context: Val, mut opa: Val, mut opb: Val) -> R {
    let mut dif = Val::Unbound;
    dif = p::sub(&p::attr(&context, S::prec)?, p::len(&opa)?)?;
    if p::gt(&dif, 0i64)? {
        opa = p::add(&p::mul(&__k(65), &dif)?, &opa)?;
    } else {
        if p::lt(&dif, 0i64)? {
            opa = p::slice(&opa, &p::neg(&p::attr(&context, S::prec)?)?, &Val::None, &Val::None)?;
        }
    }
    dif = p::sub(&p::attr(&context, S::prec)?, p::len(&opb)?)?;
    if p::gt(&dif, 0i64)? {
        opb = p::add(&p::mul(&__k(65), &dif)?, &opb)?;
    } else {
        if p::lt(&dif, 0i64)? {
            opb = p::slice(&opb, &p::neg(&p::attr(&context, S::prec)?)?, &Val::None, &Val::None)?;
        }
    }
    return Ok(Val::tuple([opa.clone(), opb.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal__fill_logical_317__v(a: &mut [Val]) -> R {
    Decimal__fill_logical_317(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal__fill_logical_317__D: p::FnDef = p::FnDef {
    name: "_fill_logical",
    qualname: "Decimal._fill_logical",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::opa, p::Kind::Normal),
        (S::opb, p::Kind::Normal),
    ],
};
pub fn Decimal_logical_and_318(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut opa = Val::Unbound;
    let mut opb = Val::Unbound;
    let mut result = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (!p::truthy(&p::call_method(&self_, S::_islogical, Args::default())?)?
        || !p::truthy(&p::call_method(&other, S::_islogical, Args::default())?)?)
    {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    let t319_ = p::call_method(
        &self_,
        S::_fill_logical,
        Args::from([context.clone(), p::attr(&self_, S::_int)?, p::attr(&other, S::_int)?]),
    )?;
    let [t320_, t321_] = p::unpack::<2>(&t319_)?;
    opa = t320_;
    opb = t321_;
    result = p::strs::join("", &{
        let mut v322_: Vec<Val> = vec![];
        let mut it323_ = p::builtins::zip(Args::from([opa.clone(), opb.clone()]))?;
        while let Some(t324_) = it323_.next()? {
            let mut a = Val::Unbound;
            let mut b = Val::Unbound;
            let [t325_, t326_] = p::unpack::<2>(&t324_)?;
            a = t325_;
            b = t326_;
            v322_.push(Val::Str(p::str(&p::bitand(&p::builtins::to_int(&a)?, &p::builtins::to_int(&b)?)?)?));
        }
        Val::list(v322_)
    })?;
    return Ok(_dec_from_triple(
        Val::Int(0i64),
        {
            let t327_ = p::call_method(&result, S::lstrip, Args::from([__k(65)]))?;
            if !p::truthy(&t327_)? { __k(65) } else { t327_ }
        },
        Val::Int(0i64),
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_logical_and_318__v(a: &mut [Val]) -> R {
    Decimal_logical_and_318(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_logical_and_318__D: p::FnDef = p::FnDef {
    name: "logical_and",
    qualname: "Decimal.logical_and",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_logical_invert_328(mut self_: Val, mut context: Val) -> R {
    if context.is_none() {
        context = getcontext()?;
    }
    return Ok(p::call_method(
        &self_,
        S::logical_xor,
        Args::from([
            _dec_from_triple(
                Val::Int(0i64),
                p::mul(&__k(125), &p::attr(&context, S::prec)?)?,
                Val::Int(0i64),
                Val::Bool(false),
            )?,
            context.clone(),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_logical_invert_328__v(a: &mut [Val]) -> R {
    Decimal_logical_invert_328(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_logical_invert_328__D: p::FnDef = p::FnDef {
    name: "logical_invert",
    qualname: "Decimal.logical_invert",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_logical_or_329(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut opa = Val::Unbound;
    let mut opb = Val::Unbound;
    let mut result = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (!p::truthy(&p::call_method(&self_, S::_islogical, Args::default())?)?
        || !p::truthy(&p::call_method(&other, S::_islogical, Args::default())?)?)
    {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    let t330_ = p::call_method(
        &self_,
        S::_fill_logical,
        Args::from([context.clone(), p::attr(&self_, S::_int)?, p::attr(&other, S::_int)?]),
    )?;
    let [t331_, t332_] = p::unpack::<2>(&t330_)?;
    opa = t331_;
    opb = t332_;
    result = p::strs::join("", &{
        let mut v333_: Vec<Val> = vec![];
        let mut it334_ = p::builtins::zip(Args::from([opa.clone(), opb.clone()]))?;
        while let Some(t335_) = it334_.next()? {
            let mut a = Val::Unbound;
            let mut b = Val::Unbound;
            let [t336_, t337_] = p::unpack::<2>(&t335_)?;
            a = t336_;
            b = t337_;
            v333_.push(Val::Str(p::str(&p::bitor(&p::builtins::to_int(&a)?, &p::builtins::to_int(&b)?)?)?));
        }
        Val::list(v333_)
    })?;
    return Ok(_dec_from_triple(
        Val::Int(0i64),
        {
            let t338_ = p::call_method(&result, S::lstrip, Args::from([__k(65)]))?;
            if !p::truthy(&t338_)? { __k(65) } else { t338_ }
        },
        Val::Int(0i64),
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_logical_or_329__v(a: &mut [Val]) -> R {
    Decimal_logical_or_329(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_logical_or_329__D: p::FnDef = p::FnDef {
    name: "logical_or",
    qualname: "Decimal.logical_or",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_logical_xor_339(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut opa = Val::Unbound;
    let mut opb = Val::Unbound;
    let mut result = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if (!p::truthy(&p::call_method(&self_, S::_islogical, Args::default())?)?
        || !p::truthy(&p::call_method(&other, S::_islogical, Args::default())?)?)
    {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    let t340_ = p::call_method(
        &self_,
        S::_fill_logical,
        Args::from([context.clone(), p::attr(&self_, S::_int)?, p::attr(&other, S::_int)?]),
    )?;
    let [t341_, t342_] = p::unpack::<2>(&t340_)?;
    opa = t341_;
    opb = t342_;
    result = p::strs::join("", &{
        let mut v343_: Vec<Val> = vec![];
        let mut it344_ = p::builtins::zip(Args::from([opa.clone(), opb.clone()]))?;
        while let Some(t345_) = it344_.next()? {
            let mut a = Val::Unbound;
            let mut b = Val::Unbound;
            let [t346_, t347_] = p::unpack::<2>(&t345_)?;
            a = t346_;
            b = t347_;
            v343_.push(Val::Str(p::str(&p::bitxor(&p::builtins::to_int(&a)?, &p::builtins::to_int(&b)?)?)?));
        }
        Val::list(v343_)
    })?;
    return Ok(_dec_from_triple(
        Val::Int(0i64),
        {
            let t348_ = p::call_method(&result, S::lstrip, Args::from([__k(65)]))?;
            if !p::truthy(&t348_)? { __k(65) } else { t348_ }
        },
        Val::Int(0i64),
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_logical_xor_339__v(a: &mut [Val]) -> R {
    Decimal_logical_xor_339(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_logical_xor_339__D: p::FnDef = p::FnDef {
    name: "logical_xor",
    qualname: "Decimal.logical_xor",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_max_mag_349(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sn = Val::Unbound;
    let mut on = Val::Unbound;
    let mut c = Val::Unbound;
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        sn = p::call_method(&self_, S::_isnan, Args::default())?;
        on = p::call_method(&other, S::_isnan, Args::default())?;
        if (p::truthy(&sn)? || p::truthy(&on)?) {
            if (p::eq(&on, 1i64)? && p::eq(&sn, 0i64)?) {
                return Ok(p::call_method(&self_, S::_fix, Args::from([context.clone()]))?);
            }
            if (p::eq(&sn, 1i64)? && p::eq(&on, 0i64)?) {
                return Ok(p::call_method(&other, S::_fix, Args::from([context.clone()]))?);
            }
            return Ok(p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?);
        }
    }
    c = p::call_method(
        &p::call_method(&self_, S::copy_abs, Args::default())?,
        S::_cmp,
        Args::from([p::call_method(&other, S::copy_abs, Args::default())?]),
    )?;
    if p::eq(&c, 0i64)? {
        c = p::call_method(&self_, S::compare_total, Args::from([other.clone()]))?;
    }
    if p::eq(&c, (-1i64))? {
        ans = other.clone();
    } else {
        ans = self_.clone();
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_max_mag_349__v(a: &mut [Val]) -> R {
    Decimal_max_mag_349(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_max_mag_349__D: p::FnDef = p::FnDef {
    name: "max_mag",
    qualname: "Decimal.max_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_min_mag_350(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut sn = Val::Unbound;
    let mut on = Val::Unbound;
    let mut c = Val::Unbound;
    let mut ans = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    if (p::truthy(&p::attr(&self_, S::_is_special)?)? || p::truthy(&p::attr(&other, S::_is_special)?)?) {
        sn = p::call_method(&self_, S::_isnan, Args::default())?;
        on = p::call_method(&other, S::_isnan, Args::default())?;
        if (p::truthy(&sn)? || p::truthy(&on)?) {
            if (p::eq(&on, 1i64)? && p::eq(&sn, 0i64)?) {
                return Ok(p::call_method(&self_, S::_fix, Args::from([context.clone()]))?);
            }
            if (p::eq(&sn, 1i64)? && p::eq(&on, 0i64)?) {
                return Ok(p::call_method(&other, S::_fix, Args::from([context.clone()]))?);
            }
            return Ok(p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?);
        }
    }
    c = p::call_method(
        &p::call_method(&self_, S::copy_abs, Args::default())?,
        S::_cmp,
        Args::from([p::call_method(&other, S::copy_abs, Args::default())?]),
    )?;
    if p::eq(&c, 0i64)? {
        c = p::call_method(&self_, S::compare_total, Args::from([other.clone()]))?;
    }
    if p::eq(&c, (-1i64))? {
        ans = self_.clone();
    } else {
        ans = other.clone();
    }
    return Ok(p::call_method(&ans, S::_fix, Args::from([context.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_min_mag_350__v(a: &mut [Val]) -> R {
    Decimal_min_mag_350(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_min_mag_350__D: p::FnDef = p::FnDef {
    name: "min_mag",
    qualname: "Decimal.min_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_next_minus_351(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut new_self = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, (-1i64))? {
        return Ok(__g(57)?);
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, 1i64)? {
        return Ok(_dec_from_triple(
            Val::Int(0i64),
            p::mul(&__k(44), &p::attr(&context, S::prec)?)?,
            p::call_method(&context, S::Etop, Args::default())?,
            Val::Bool(false),
        )?);
    }
    context = p::call_method(&context, S::copy, Args::default())?;
    p::call_method(&context, S::_set_rounding, Args::from([__g(11)?]))?;
    p::call_method(&context, S::_ignore_all_flags, Args::default())?;
    new_self = p::call_method(&self_, S::_fix, Args::from([context.clone()]))?;
    if p::ne(&new_self, &self_)? {
        return Ok(new_self.clone());
    }
    return Ok(p::call_method(
        &self_,
        S::__sub__,
        Args::from([
            _dec_from_triple(
                Val::Int(0i64),
                __k(125),
                p::sub(&p::call_method(&context, S::Etiny, Args::default())?, 1i64)?,
                Val::Bool(false),
            )?,
            context.clone(),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_next_minus_351__v(a: &mut [Val]) -> R {
    Decimal_next_minus_351(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_next_minus_351__D: p::FnDef = p::FnDef {
    name: "next_minus",
    qualname: "Decimal.next_minus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_next_plus_352(mut self_: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut new_self = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::default().with(S::context, context.clone()))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, 1i64)? {
        return Ok(__g(56)?);
    }
    if p::eq(&p::call_method(&self_, S::_isinfinity, Args::default())?, (-1i64))? {
        return Ok(_dec_from_triple(
            Val::Int(1i64),
            p::mul(&__k(44), &p::attr(&context, S::prec)?)?,
            p::call_method(&context, S::Etop, Args::default())?,
            Val::Bool(false),
        )?);
    }
    context = p::call_method(&context, S::copy, Args::default())?;
    p::call_method(&context, S::_set_rounding, Args::from([__g(10)?]))?;
    p::call_method(&context, S::_ignore_all_flags, Args::default())?;
    new_self = p::call_method(&self_, S::_fix, Args::from([context.clone()]))?;
    if p::ne(&new_self, &self_)? {
        return Ok(new_self.clone());
    }
    return Ok(p::call_method(
        &self_,
        S::__add__,
        Args::from([
            _dec_from_triple(
                Val::Int(0i64),
                __k(125),
                p::sub(&p::call_method(&context, S::Etiny, Args::default())?, 1i64)?,
                Val::Bool(false),
            )?,
            context.clone(),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_next_plus_352__v(a: &mut [Val]) -> R {
    Decimal_next_plus_352(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_next_plus_352__D: p::FnDef = p::FnDef {
    name: "next_plus",
    qualname: "Decimal.next_plus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_next_toward_353(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut comparison = Val::Unbound;
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    if context.is_none() {
        context = getcontext()?;
    }
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    comparison = p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?;
    if p::eq(&comparison, 0i64)? {
        return Ok(p::call_method(&self_, S::copy_sign, Args::from([other.clone()]))?);
    }
    if p::eq(&comparison, (-1i64))? {
        ans = p::call_method(&self_, S::next_plus, Args::from([context.clone()]))?;
    } else {
        ans = p::call_method(&self_, S::next_minus, Args::from([context.clone()]))?;
    }
    if p::truthy(&p::call_method(&ans, S::_isinfinity, Args::default())?)? {
        p::call_method(&context, S::_raise_error, Args::from([__g(32)?, __k(153), p::attr(&ans, S::_sign)?]))?;
        p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
        p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
    } else {
        if p::lt(&p::call_method(&ans, S::adjusted, Args::default())?, &p::attr(&context, S::Emin)?)? {
            p::call_method(&context, S::_raise_error, Args::from([__g(33)?]))?;
            p::call_method(&context, S::_raise_error, Args::from([__g(31)?]))?;
            p::call_method(&context, S::_raise_error, Args::from([__g(28)?]))?;
            p::call_method(&context, S::_raise_error, Args::from([__g(30)?]))?;
            if !p::truthy(&ans)? {
                p::call_method(&context, S::_raise_error, Args::from([__g(22)?]))?;
            }
        }
    }
    return Ok(ans.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_next_toward_353__v(a: &mut [Val]) -> R {
    Decimal_next_toward_353(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_next_toward_353__D: p::FnDef = p::FnDef {
    name: "next_toward",
    qualname: "Decimal.next_toward",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_number_class_354(mut self_: Val, mut context: Val) -> R {
    let mut inf = Val::Unbound;
    if p::truthy(&p::call_method(&self_, S::is_snan, Args::default())?)? {
        return Ok(__k(82));
    }
    if p::truthy(&p::call_method(&self_, S::is_qnan, Args::default())?)? {
        return Ok(__k(93));
    }
    inf = p::call_method(&self_, S::_isinfinity, Args::default())?;
    if p::eq(&inf, 1i64)? {
        return Ok(__k(154));
    }
    if p::eq(&inf, (-1i64))? {
        return Ok(__k(155));
    }
    if p::truthy(&p::call_method(&self_, S::is_zero, Args::default())?)? {
        if p::truthy(&p::attr(&self_, S::_sign)?)? {
            return Ok(__k(156));
        } else {
            return Ok(__k(157));
        }
    }
    if context.is_none() {
        context = getcontext()?;
    }
    if p::truthy(&p::call_method(&self_, S::is_subnormal, Args::default().with(S::context, context.clone()))?)? {
        if p::truthy(&p::attr(&self_, S::_sign)?)? {
            return Ok(__k(158));
        } else {
            return Ok(__k(159));
        }
    }
    if p::truthy(&p::attr(&self_, S::_sign)?)? {
        return Ok(__k(160));
    } else {
        return Ok(__k(161));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_number_class_354__v(a: &mut [Val]) -> R {
    Decimal_number_class_354(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal_number_class_354__D: p::FnDef = p::FnDef {
    name: "number_class",
    qualname: "Decimal.number_class",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_radix_355(mut self_: Val) -> R {
    return Ok(p::call(&__g(41)?, Args::from([Val::Int(10i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_radix_355__v(a: &mut [Val]) -> R {
    Decimal_radix_355(std::mem::take(&mut a[0]))
}
static Decimal_radix_355__D: p::FnDef =
    p::FnDef { name: "radix", qualname: "Decimal.radix", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal_rotate_356(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut torot = Val::Unbound;
    let mut rotdig = Val::Unbound;
    let mut topad = Val::Unbound;
    let mut rotated = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::ne(&p::attr(&other, S::_exp)?, 0i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    if !({
        let t357_ = p::neg(&p::attr(&context, S::prec)?)?;
        let t358_ = p::builtins::to_int(&other)?;
        if !p::le(&t357_, &t358_)? { false } else { p::le(&t358_, &p::attr(&context, S::prec)?)? }
    }) {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    torot = p::builtins::to_int(&other)?;
    rotdig = p::attr(&self_, S::_int)?;
    topad = p::sub(&p::attr(&context, S::prec)?, p::len(&rotdig)?)?;
    if p::gt(&topad, 0i64)? {
        rotdig = p::add(&p::mul(&__k(65), &topad)?, &rotdig)?;
    } else {
        if p::lt(&topad, 0i64)? {
            rotdig = p::slice(&rotdig, &p::neg(&topad)?, &Val::None, &Val::None)?;
        }
    }
    rotated = p::add(
        &p::slice(&rotdig, &torot, &Val::None, &Val::None)?,
        &p::slice(&rotdig, &Val::None, &torot, &Val::None)?,
    )?;
    return Ok(_dec_from_triple(
        p::attr(&self_, S::_sign)?,
        {
            let t359_ = p::call_method(&rotated, S::lstrip, Args::from([__k(65)]))?;
            if !p::truthy(&t359_)? { __k(65) } else { t359_ }
        },
        p::attr(&self_, S::_exp)?,
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_rotate_356__v(a: &mut [Val]) -> R {
    Decimal_rotate_356(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_rotate_356__D: p::FnDef = p::FnDef {
    name: "rotate",
    qualname: "Decimal.rotate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_scaleb_360(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut liminf = Val::Unbound;
    let mut limsup = Val::Unbound;
    let mut d = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::ne(&p::attr(&other, S::_exp)?, 0i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    liminf = p::mul((-2i64), &p::add(&p::attr(&context, S::Emax)?, &p::attr(&context, S::prec)?)?)?;
    limsup = p::mul(2i64, &p::add(&p::attr(&context, S::Emax)?, &p::attr(&context, S::prec)?)?)?;
    if !({
        let t361_ = liminf.clone();
        let t362_ = p::builtins::to_int(&other)?;
        if !p::le(&t361_, &t362_)? { false } else { p::le(&t362_, &limsup)? }
    }) {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    d = _dec_from_triple(
        p::attr(&self_, S::_sign)?,
        p::attr(&self_, S::_int)?,
        p::add(&p::attr(&self_, S::_exp)?, &p::builtins::to_int(&other)?)?,
        Val::Bool(false),
    )?;
    d = p::call_method(&d, S::_fix, Args::from([context.clone()]))?;
    return Ok(d.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_scaleb_360__v(a: &mut [Val]) -> R {
    Decimal_scaleb_360(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_scaleb_360__D: p::FnDef = p::FnDef {
    name: "scaleb",
    qualname: "Decimal.scaleb",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal_shift_363(mut self_: Val, mut other: Val, mut context: Val) -> R {
    let mut ans = Val::Unbound;
    let mut torot = Val::Unbound;
    let mut rotdig = Val::Unbound;
    let mut topad = Val::Unbound;
    let mut shifted = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    other = _convert_other(other.clone(), Val::Bool(true), Val::Bool(false))?;
    ans = p::call_method(&self_, S::_check_nans, Args::from([other.clone(), context.clone()]))?;
    if p::truthy(&ans)? {
        return Ok(ans.clone());
    }
    if p::ne(&p::attr(&other, S::_exp)?, 0i64)? {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    if !({
        let t364_ = p::neg(&p::attr(&context, S::prec)?)?;
        let t365_ = p::builtins::to_int(&other)?;
        if !p::le(&t364_, &t365_)? { false } else { p::le(&t365_, &p::attr(&context, S::prec)?)? }
    }) {
        return Ok(p::call_method(&context, S::_raise_error, Args::from([__g(23)?]))?);
    }
    if p::truthy(&p::call_method(&self_, S::_isinfinity, Args::default())?)? {
        return Ok(p::call(&__g(41)?, Args::from([self_.clone()]))?);
    }
    torot = p::builtins::to_int(&other)?;
    rotdig = p::attr(&self_, S::_int)?;
    topad = p::sub(&p::attr(&context, S::prec)?, p::len(&rotdig)?)?;
    if p::gt(&topad, 0i64)? {
        rotdig = p::add(&p::mul(&__k(65), &topad)?, &rotdig)?;
    } else {
        if p::lt(&topad, 0i64)? {
            rotdig = p::slice(&rotdig, &p::neg(&topad)?, &Val::None, &Val::None)?;
        }
    }
    if p::lt(&torot, 0i64)? {
        shifted = p::slice(&rotdig, &Val::None, &torot, &Val::None)?;
    } else {
        shifted = p::add(&rotdig, &p::mul(&__k(65), &torot)?)?;
        shifted = p::slice(&shifted, &p::neg(&p::attr(&context, S::prec)?)?, &Val::None, &Val::None)?;
    }
    return Ok(_dec_from_triple(
        p::attr(&self_, S::_sign)?,
        {
            let t366_ = p::call_method(&shifted, S::lstrip, Args::from([__k(65)]))?;
            if !p::truthy(&t366_)? { __k(65) } else { t366_ }
        },
        p::attr(&self_, S::_exp)?,
        Val::Bool(false),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal_shift_363__v(a: &mut [Val]) -> R {
    Decimal_shift_363(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Decimal_shift_363__D: p::FnDef = p::FnDef {
    name: "shift",
    qualname: "Decimal.shift",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::context, p::Kind::Normal)],
};
pub fn Decimal___reduce___367(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, Val::tuple([Val::Str(p::str(&self_)?)])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___reduce___367__v(a: &mut [Val]) -> R {
    Decimal___reduce___367(std::mem::take(&mut a[0]))
}
static Decimal___reduce___367__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "Decimal.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Decimal___copy___368(mut self_: Val) -> R {
    if p::same(&Val::Class(p::class_of(&self_)), &__g(41)?) {
        return Ok(self_.clone());
    }
    return Ok(p::call_method(&self_, S::__class__, Args::from([Val::Str(p::str(&self_)?)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___copy___368__v(a: &mut [Val]) -> R {
    Decimal___copy___368(std::mem::take(&mut a[0]))
}
static Decimal___copy___368__D: p::FnDef =
    p::FnDef { name: "__copy__", qualname: "Decimal.__copy__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Decimal___deepcopy___369(mut self_: Val, mut memo: Val) -> R {
    if p::same(&Val::Class(p::class_of(&self_)), &__g(41)?) {
        return Ok(self_.clone());
    }
    return Ok(p::call_method(&self_, S::__class__, Args::from([Val::Str(p::str(&self_)?)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___deepcopy___369__v(a: &mut [Val]) -> R {
    Decimal___deepcopy___369(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Decimal___deepcopy___369__D: p::FnDef = p::FnDef {
    name: "__deepcopy__",
    qualname: "Decimal.__deepcopy__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::memo, p::Kind::Normal)],
};
pub fn Decimal___format___370(mut self_: Val, mut specifier: Val, mut context: Val, mut _localeconv: Val) -> R {
    let mut spec = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut body = Val::Unbound;
    let mut rounding = Val::Unbound;
    let mut precision = Val::Unbound;
    let mut adjusted_sign = Val::Unbound;
    let mut leftdigits = Val::Unbound;
    let mut dotplace = Val::Unbound;
    let mut intpart = Val::Unbound;
    let mut fracpart = Val::Unbound;
    let mut exp = Val::Unbound;
    if context.is_none() {
        context = getcontext()?;
    }
    spec = _parse_format_specifier(specifier.clone(), _localeconv.clone())?;
    if p::truthy(&p::attr(&self_, S::_is_special)?)? {
        sign = _format_sign(p::attr(&self_, S::_sign)?, spec.clone())?;
        body = Val::Str(p::str(&p::call_method(&self_, S::copy_abs, Args::default())?)?);
        if p::eq_str(&p::getitem(&spec, &__k(162))?, "%")? {
            p::augment(p::Op::Add, __k(163), &mut body)?;
        }
        return Ok(_format_align(sign.clone(), body.clone(), spec.clone())?);
    }
    if p::getitem(&spec, &__k(162))?.is_none() {
        let t371_ = p::getitem(&Val::list(vec![__k(164), __k(165)]), &p::attr(&context, S::capitals)?)?;
        p::setitem(&spec, &__k(162), t371_)?;
    }
    if p::eq_str(&p::getitem(&spec, &__k(162))?, "%")? {
        self_ = _dec_from_triple(
            p::attr(&self_, S::_sign)?,
            p::attr(&self_, S::_int)?,
            p::add(&p::attr(&self_, S::_exp)?, 2i64)?,
            Val::Bool(false),
        )?;
    }
    rounding = p::attr(&context, S::rounding)?;
    precision = p::getitem(&spec, &__k(166))?;
    if !precision.is_none() {
        if p::contains(&__k(167), &p::getitem(&spec, &__k(162))?)? {
            self_ = p::call_method(&self_, S::_round, Args::from([p::add(&precision, 1i64)?, rounding.clone()]))?;
        } else {
            if p::contains(&__k(168), &p::getitem(&spec, &__k(162))?)? {
                self_ = p::call_method(&self_, S::_rescale, Args::from([p::neg(&precision)?, rounding.clone()]))?;
            } else {
                if (p::contains(&__k(169), &p::getitem(&spec, &__k(162))?)?
                    && p::gt(p::len(&p::attr(&self_, S::_int)?)?, &precision)?)
                {
                    self_ = p::call_method(&self_, S::_round, Args::from([precision.clone(), rounding.clone()]))?;
                }
            }
        }
    }
    if (!p::truthy(&self_)?
        && p::gt(&p::attr(&self_, S::_exp)?, 0i64)?
        && p::contains(&__k(168), &p::getitem(&spec, &__k(162))?)?)
    {
        self_ = p::call_method(&self_, S::_rescale, Args::from([Val::Int(0i64), rounding.clone()]))?;
    }
    if (!p::truthy(&self_)? && p::truthy(&p::getitem(&spec, &__k(170))?)? && p::truthy(&p::attr(&self_, S::_sign)?)?) {
        adjusted_sign = Val::Int(0i64);
    } else {
        adjusted_sign = p::attr(&self_, S::_sign)?;
    }
    leftdigits = p::add(&p::attr(&self_, S::_exp)?, p::len(&p::attr(&self_, S::_int)?)?)?;
    if p::contains(&__k(167), &p::getitem(&spec, &__k(162))?)? {
        if (!p::truthy(&self_)? && !precision.is_none()) {
            dotplace = p::sub(1i64, &precision)?;
        } else {
            dotplace = Val::Int(1i64);
        }
    } else {
        if p::contains(&__k(168), &p::getitem(&spec, &__k(162))?)? {
            dotplace = leftdigits.clone();
        } else {
            if p::contains(&__k(169), &p::getitem(&spec, &__k(162))?)? {
                if (p::le(&p::attr(&self_, S::_exp)?, 0i64)? && p::gt(&leftdigits, (-6i64))?) {
                    dotplace = leftdigits.clone();
                } else {
                    dotplace = Val::Int(1i64);
                }
            }
        }
    }
    if p::lt(&(*p::bound(&dotplace, "dotplace")?), 0i64)? {
        intpart = __k(65);
        fracpart =
            p::add(&p::mul(&__k(65), &p::neg(&(*p::bound(&dotplace, "dotplace")?))?)?, &p::attr(&self_, S::_int)?)?;
    } else {
        if p::gt(&(*p::bound(&dotplace, "dotplace")?), p::len(&p::attr(&self_, S::_int)?)?)? {
            intpart = p::add(
                &p::attr(&self_, S::_int)?,
                &p::mul(&__k(65), &p::sub(&(*p::bound(&dotplace, "dotplace")?), p::len(&p::attr(&self_, S::_int)?)?)?)?,
            )?;
            fracpart = __k(59);
        } else {
            intpart = {
                let t372_ =
                    p::slice(&p::attr(&self_, S::_int)?, &Val::None, &(*p::bound(&dotplace, "dotplace")?), &Val::None)?;
                if !p::truthy(&t372_)? { __k(65) } else { t372_ }
            };
            fracpart =
                p::slice(&p::attr(&self_, S::_int)?, &(*p::bound(&dotplace, "dotplace")?), &Val::None, &Val::None)?;
        }
    }
    exp = p::sub(&leftdigits, &(*p::bound(&dotplace, "dotplace")?))?;
    return Ok(_format_number(adjusted_sign.clone(), intpart.clone(), fracpart.clone(), exp.clone(), spec.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Decimal___format___370__v(a: &mut [Val]) -> R {
    Decimal___format___370(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Decimal___format___370__D: p::FnDef = p::FnDef {
    name: "__format__",
    qualname: "Decimal.__format__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::specifier, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::_localeconv, p::Kind::Normal),
    ],
};
pub fn _dec_from_triple(mut sign: Val, mut coefficient: Val, mut exponent: Val, mut special: Val) -> R {
    let mut self_ = Val::Unbound;
    self_ = p::call_method(&__k(56), S::__new__, Args::from([__g(41)?]))?;
    let t373_ = sign.clone();
    p::set_attr(&self_, S::_sign, t373_)?;
    let t374_ = coefficient.clone();
    p::set_attr(&self_, S::_int, t374_)?;
    let t375_ = exponent.clone();
    p::set_attr(&self_, S::_exp, t375_)?;
    let t376_ = special.clone();
    p::set_attr(&self_, S::_is_special, t376_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dec_from_triple__v(a: &mut [Val]) -> R {
    _dec_from_triple(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _dec_from_triple__D: p::FnDef = p::FnDef {
    name: "_dec_from_triple",
    qualname: "_dec_from_triple",
    module: __NAME,
    params: &[
        (S::sign, p::Kind::Normal),
        (S::coefficient, p::Kind::Normal),
        (S::exponent, p::Kind::Normal),
        (S::special, p::Kind::Normal),
    ],
};
pub fn _dec_from_triple__f() -> Val {
    p::cached(&__G, 71, || {
        p::Func::plain(
            &_dec_from_triple__D,
            _dec_from_triple__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn _ContextManager___init___377(mut self_: Val, mut new_context: Val) -> R {
    let t378_ = p::call_method(&new_context, S::copy, Args::default())?;
    p::set_attr(&self_, S::new_context, t378_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ContextManager___init___377__v(a: &mut [Val]) -> R {
    _ContextManager___init___377(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _ContextManager___init___377__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_ContextManager.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::new_context, p::Kind::Normal)],
};
pub fn _ContextManager___enter___379(mut self_: Val) -> R {
    let t380_ = getcontext()?;
    p::set_attr(&self_, S::saved_context, t380_)?;
    setcontext(p::attr(&self_, S::new_context)?)?;
    return Ok(p::attr(&self_, S::new_context)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ContextManager___enter___379__v(a: &mut [Val]) -> R {
    _ContextManager___enter___379(std::mem::take(&mut a[0]))
}
static _ContextManager___enter___379__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "_ContextManager.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ContextManager___exit___381(mut self_: Val, mut t: Val, mut v: Val, mut tb: Val) -> R {
    setcontext(p::attr(&self_, S::saved_context)?)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ContextManager___exit___381__v(a: &mut [Val]) -> R {
    _ContextManager___exit___381(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _ContextManager___exit___381__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "_ContextManager.__exit__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::t, p::Kind::Normal), (S::v, p::Kind::Normal), (S::tb, p::Kind::Normal)],
};
pub fn Context___init___382(
    mut self_: Val,
    mut prec: Val,
    mut rounding: Val,
    mut Emin: Val,
    mut Emax: Val,
    mut capitals: Val,
    mut clamp: Val,
    mut flags: Val,
    mut traps: Val,
    mut _ignored_flags: Val,
) -> R {
    let mut dc = Val::Unbound;
    let r384_: R<()> = 'try383_: {
        dc = p::t!('try383_, __g(48));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r384_ {
        Ok(()) => {}
        Err(e385_) => {
            if e385_.is(T::NameError) {
            } else {
                return Err(e385_);
            }
        }
    }
    let t386_ = (if !prec.is_none() { prec.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::prec)? });
    p::set_attr(&self_, S::prec, t386_)?;
    let t387_ = (if !rounding.is_none() { rounding.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::rounding)? });
    p::set_attr(&self_, S::rounding, t387_)?;
    let t388_ = (if !Emin.is_none() { Emin.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::Emin)? });
    p::set_attr(&self_, S::Emin, t388_)?;
    let t389_ = (if !Emax.is_none() { Emax.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::Emax)? });
    p::set_attr(&self_, S::Emax, t389_)?;
    let t390_ = (if !capitals.is_none() { capitals.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::capitals)? });
    p::set_attr(&self_, S::capitals, t390_)?;
    let t391_ = (if !clamp.is_none() { clamp.clone() } else { p::attr(&(*p::bound(&dc, "dc")?), S::clamp)? });
    p::set_attr(&self_, S::clamp, t391_)?;
    if _ignored_flags.is_none() {
        let t392_ = Val::list(vec![]);
        p::set_attr(&self_, S::_ignored_flags, t392_)?;
    } else {
        let t393_ = _ignored_flags.clone();
        p::set_attr(&self_, S::_ignored_flags, t393_)?;
    }
    if traps.is_none() {
        let t394_ = p::call_method(&p::attr(&(*p::bound(&dc, "dc")?), S::traps)?, S::copy, Args::default())?;
        p::set_attr(&self_, S::traps, t394_)?;
    } else {
        if !p::is_a(&traps, T::Dict) {
            let t395_ = p::construct(
                T::Dict,
                Args::from([Val::list({
                    let mut v396_: Vec<Val> = vec![];
                    let mut it397_ = p::iter(&p::add(&__g(35)?, &traps)?)?;
                    while let Some(t398_) = it397_.next()? {
                        let mut s = Val::Unbound;
                        s = t398_;
                        v396_.push(Val::tuple([s.clone(), p::builtins::to_int(&Val::Bool(p::contains(&traps, &s)?))?]));
                    }
                    v396_
                })]),
            )?;
            p::set_attr(&self_, S::traps, t395_)?;
        } else {
            let t399_ = traps.clone();
            p::set_attr(&self_, S::traps, t399_)?;
        }
    }
    if flags.is_none() {
        let t400_ = p::call_method(&__k(171), S::fromkeys, Args::from([__g(35)?, Val::Int(0i64)]))?;
        p::set_attr(&self_, S::flags, t400_)?;
    } else {
        if !p::is_a(&flags, T::Dict) {
            let t401_ = p::construct(
                T::Dict,
                Args::from([Val::list({
                    let mut v402_: Vec<Val> = vec![];
                    let mut it403_ = p::iter(&p::add(&__g(35)?, &flags)?)?;
                    while let Some(t404_) = it403_.next()? {
                        let mut s = Val::Unbound;
                        s = t404_;
                        v402_.push(Val::tuple([s.clone(), p::builtins::to_int(&Val::Bool(p::contains(&flags, &s)?))?]));
                    }
                    v402_
                })]),
            )?;
            p::set_attr(&self_, S::flags, t401_)?;
        } else {
            let t405_ = flags.clone();
            p::set_attr(&self_, S::flags, t405_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context___init___382__v(a: &mut [Val]) -> R {
    Context___init___382(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
        std::mem::take(&mut a[9]),
    )
}
static Context___init___382__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Context.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::prec, p::Kind::Normal),
        (S::rounding, p::Kind::Normal),
        (S::Emin, p::Kind::Normal),
        (S::Emax, p::Kind::Normal),
        (S::capitals, p::Kind::Normal),
        (S::clamp, p::Kind::Normal),
        (S::flags, p::Kind::Normal),
        (S::traps, p::Kind::Normal),
        (S::_ignored_flags, p::Kind::Normal),
    ],
};
pub fn Context__set_integer_check_406(
    mut self_: Val,
    mut name: Val,
    mut value: Val,
    mut vmin: Val,
    mut vmax: Val,
) -> R {
    if !p::is_a(&value, T::Int) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(172), &name)?]))?);
            return Err(e);
        }
    }
    if p::eq_str(&vmin, "-inf")? {
        if p::gt(&value, &vmax)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::modulo(
                        &__k(173),
                        &Val::tuple([name.clone(), vmin.clone(), vmax.clone(), value.clone()]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    } else {
        if p::eq_str(&vmax, "inf")? {
            if p::lt(&value, &vmin)? {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([p::modulo(
                            &__k(174),
                            &Val::tuple([name.clone(), vmin.clone(), vmax.clone(), value.clone()]),
                        )?]),
                    )?);
                    return Err(e);
                }
            }
        } else {
            if (p::lt(&value, &vmin)? || p::gt(&value, &vmax)?) {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([p::modulo(
                            &__k(175),
                            &Val::tuple([name.clone(), vmin.clone(), vmax.clone(), value.clone()]),
                        )?]),
                    )?);
                    return Err(e);
                }
            }
        }
    }
    return Ok(p::call_method(&__k(56), S::__setattr__, Args::from([self_.clone(), name.clone(), value.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__set_integer_check_406__v(a: &mut [Val]) -> R {
    Context__set_integer_check_406(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Context__set_integer_check_406__D: p::FnDef = p::FnDef {
    name: "_set_integer_check",
    qualname: "Context._set_integer_check",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::vmin, p::Kind::Normal),
        (S::vmax, p::Kind::Normal),
    ],
};
pub fn Context__set_signal_dict_407(mut self_: Val, mut name: Val, mut d: Val) -> R {
    let mut key = Val::Unbound;
    if !p::is_a(&d, T::Dict) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(176), &d)?]))?);
            return Err(e);
        }
    }
    let mut it408_ = p::iter(&d)?;
    'l410_: while let Some(t409_) = it408_.next()? {
        key = t409_;
        if !p::contains(&__g(35)?, &key)? {
            {
                let e = p::raised(p::construct(T::KeyError, Args::from([p::modulo(&__k(177), &d)?]))?);
                return Err(e);
            }
        }
    }
    let mut it411_ = p::iter(&__g(35)?)?;
    'l413_: while let Some(t412_) = it411_.next()? {
        key = t412_;
        if !p::contains(&d, &key)? {
            {
                let e = p::raised(p::construct(T::KeyError, Args::from([p::modulo(&__k(177), &d)?]))?);
                return Err(e);
            }
        }
    }
    return Ok(p::call_method(&__k(56), S::__setattr__, Args::from([self_.clone(), name.clone(), d.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__set_signal_dict_407__v(a: &mut [Val]) -> R {
    Context__set_signal_dict_407(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context__set_signal_dict_407__D: p::FnDef = p::FnDef {
    name: "_set_signal_dict",
    qualname: "Context._set_signal_dict",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::d, p::Kind::Normal)],
};
pub fn Context___setattr___414(mut self_: Val, mut name: Val, mut value: Val) -> R {
    if p::eq_str(&name, "prec")? {
        return Ok(p::call_method(
            &self_,
            S::_set_integer_check,
            Args::from([name.clone(), value.clone(), Val::Int(1i64), __k(178)]),
        )?);
    } else {
        if p::eq_str(&name, "Emin")? {
            return Ok(p::call_method(
                &self_,
                S::_set_integer_check,
                Args::from([name.clone(), value.clone(), __k(179), Val::Int(0i64)]),
            )?);
        } else {
            if p::eq_str(&name, "Emax")? {
                return Ok(p::call_method(
                    &self_,
                    S::_set_integer_check,
                    Args::from([name.clone(), value.clone(), Val::Int(0i64), __k(178)]),
                )?);
            } else {
                if p::eq_str(&name, "capitals")? {
                    return Ok(p::call_method(
                        &self_,
                        S::_set_integer_check,
                        Args::from([name.clone(), value.clone(), Val::Int(0i64), Val::Int(1i64)]),
                    )?);
                } else {
                    if p::eq_str(&name, "clamp")? {
                        return Ok(p::call_method(
                            &self_,
                            S::_set_integer_check,
                            Args::from([name.clone(), value.clone(), Val::Int(0i64), Val::Int(1i64)]),
                        )?);
                    } else {
                        if p::eq_str(&name, "rounding")? {
                            if !p::contains(&__g(37)?, &value)? {
                                {
                                    let e = p::raised(p::construct(
                                        T::TypeError,
                                        Args::from([p::modulo(&__k(180), &value)?]),
                                    )?);
                                    return Err(e);
                                }
                            }
                            return Ok(p::call_method(
                                &__k(56),
                                S::__setattr__,
                                Args::from([self_.clone(), name.clone(), value.clone()]),
                            )?);
                        } else {
                            if (p::eq_str(&name, "flags")? || p::eq_str(&name, "traps")?) {
                                return Ok(p::call_method(
                                    &self_,
                                    S::_set_signal_dict,
                                    Args::from([name.clone(), value.clone()]),
                                )?);
                            } else {
                                if p::eq_str(&name, "_ignored_flags")? {
                                    return Ok(p::call_method(
                                        &__k(56),
                                        S::__setattr__,
                                        Args::from([self_.clone(), name.clone(), value.clone()]),
                                    )?);
                                } else {
                                    {
                                        let e = p::raised(p::construct(
                                            T::AttributeError,
                                            Args::from([p::modulo(&__k(181), &name)?]),
                                        )?);
                                        return Err(e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context___setattr___414__v(a: &mut [Val]) -> R {
    Context___setattr___414(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context___setattr___414__D: p::FnDef = p::FnDef {
    name: "__setattr__",
    qualname: "Context.__setattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Context___delattr___415(mut self_: Val, mut name: Val) -> R {
    {
        let e = p::raised(p::construct(T::AttributeError, Args::from([p::modulo(&__k(182), &name)?]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context___delattr___415__v(a: &mut [Val]) -> R {
    Context___delattr___415(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context___delattr___415__D: p::FnDef = p::FnDef {
    name: "__delattr__",
    qualname: "Context.__delattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Context___reduce___416(mut self_: Val) -> R {
    let mut flags = Val::Unbound;
    let mut traps = Val::Unbound;
    flags = {
        let mut v417_: Vec<Val> = vec![];
        let mut it418_ = p::iter(&p::call_method(&p::attr(&self_, S::flags)?, S::items, Args::default())?)?;
        while let Some(t419_) = it418_.next()? {
            let mut sig = Val::Unbound;
            let mut v = Val::Unbound;
            let [t420_, t421_] = p::unpack::<2>(&t419_)?;
            sig = t420_;
            v = t421_;
            if !p::truthy(&v)? {
                continue;
            }
            v417_.push(sig.clone());
        }
        Val::list(v417_)
    };
    traps = {
        let mut v422_: Vec<Val> = vec![];
        let mut it423_ = p::iter(&p::call_method(&p::attr(&self_, S::traps)?, S::items, Args::default())?)?;
        while let Some(t424_) = it423_.next()? {
            let mut sig = Val::Unbound;
            let mut v = Val::Unbound;
            let [t425_, t426_] = p::unpack::<2>(&t424_)?;
            sig = t425_;
            v = t426_;
            if !p::truthy(&v)? {
                continue;
            }
            v422_.push(sig.clone());
        }
        Val::list(v422_)
    };
    return Ok(Val::tuple([
        p::attr(&self_, S::__class__)?,
        Val::tuple([
            p::attr(&self_, S::prec)?,
            p::attr(&self_, S::rounding)?,
            p::attr(&self_, S::Emin)?,
            p::attr(&self_, S::Emax)?,
            p::attr(&self_, S::capitals)?,
            p::attr(&self_, S::clamp)?,
            flags.clone(),
            traps.clone(),
        ]),
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context___reduce___416__v(a: &mut [Val]) -> R {
    Context___reduce___416(std::mem::take(&mut a[0]))
}
static Context___reduce___416__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "Context.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Context___repr___427(mut self_: Val) -> R {
    let mut s = Val::Unbound;
    let mut names = Val::Unbound;
    s = Val::list(vec![]);
    p::call_method(&s, S::append, Args::from([p::modulo(&__k(183), &p::builtins::vars(&self_)?)?]))?;
    names = {
        let mut v428_: Vec<Val> = vec![];
        let mut it429_ = p::iter(&p::call_method(&p::attr(&self_, S::flags)?, S::items, Args::default())?)?;
        while let Some(t430_) = it429_.next()? {
            let mut f = Val::Unbound;
            let mut v = Val::Unbound;
            let [t431_, t432_] = p::unpack::<2>(&t430_)?;
            f = t431_;
            v = t432_;
            if !p::truthy(&v)? {
                continue;
            }
            v428_.push(p::attr(&f, S::__name__)?);
        }
        Val::list(v428_)
    };
    p::call_method(
        &s,
        S::append,
        Args::from([p::add(&p::add(&__k(184), &p::strs::join(", ", &names)?)?, &__k(185))?]),
    )?;
    names = {
        let mut v433_: Vec<Val> = vec![];
        let mut it434_ = p::iter(&p::call_method(&p::attr(&self_, S::traps)?, S::items, Args::default())?)?;
        while let Some(t435_) = it434_.next()? {
            let mut t = Val::Unbound;
            let mut v = Val::Unbound;
            let [t436_, t437_] = p::unpack::<2>(&t435_)?;
            t = t436_;
            v = t437_;
            if !p::truthy(&v)? {
                continue;
            }
            v433_.push(p::attr(&t, S::__name__)?);
        }
        Val::list(v433_)
    };
    p::call_method(
        &s,
        S::append,
        Args::from([p::add(&p::add(&__k(186), &p::strs::join(", ", &names)?)?, &__k(185))?]),
    )?;
    return Ok(p::add(&p::strs::join(", ", &s)?, &__k(187))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context___repr___427__v(a: &mut [Val]) -> R {
    Context___repr___427(std::mem::take(&mut a[0]))
}
static Context___repr___427__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Context.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Context_clear_flags_438(mut self_: Val) -> R {
    let mut flag = Val::Unbound;
    let mut it439_ = p::iter(&p::attr(&self_, S::flags)?)?;
    'l441_: while let Some(t440_) = it439_.next()? {
        flag = t440_;
        let t442_ = Val::Int(0i64);
        p::setitem(&p::attr(&self_, S::flags)?, &flag, t442_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_clear_flags_438__v(a: &mut [Val]) -> R {
    Context_clear_flags_438(std::mem::take(&mut a[0]))
}
static Context_clear_flags_438__D: p::FnDef = p::FnDef {
    name: "clear_flags",
    qualname: "Context.clear_flags",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Context_clear_traps_443(mut self_: Val) -> R {
    let mut flag = Val::Unbound;
    let mut it444_ = p::iter(&p::attr(&self_, S::traps)?)?;
    'l446_: while let Some(t445_) = it444_.next()? {
        flag = t445_;
        let t447_ = Val::Int(0i64);
        p::setitem(&p::attr(&self_, S::traps)?, &flag, t447_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_clear_traps_443__v(a: &mut [Val]) -> R {
    Context_clear_traps_443(std::mem::take(&mut a[0]))
}
static Context_clear_traps_443__D: p::FnDef = p::FnDef {
    name: "clear_traps",
    qualname: "Context.clear_traps",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Context__shallow_copy_448(mut self_: Val) -> R {
    let mut nc = Val::Unbound;
    nc = p::call(
        &__g(43)?,
        Args::from([
            p::attr(&self_, S::prec)?,
            p::attr(&self_, S::rounding)?,
            p::attr(&self_, S::Emin)?,
            p::attr(&self_, S::Emax)?,
            p::attr(&self_, S::capitals)?,
            p::attr(&self_, S::clamp)?,
            p::attr(&self_, S::flags)?,
            p::attr(&self_, S::traps)?,
            p::attr(&self_, S::_ignored_flags)?,
        ]),
    )?;
    return Ok(nc.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__shallow_copy_448__v(a: &mut [Val]) -> R {
    Context__shallow_copy_448(std::mem::take(&mut a[0]))
}
static Context__shallow_copy_448__D: p::FnDef = p::FnDef {
    name: "_shallow_copy",
    qualname: "Context._shallow_copy",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Context_copy_449(mut self_: Val) -> R {
    let mut nc = Val::Unbound;
    nc = p::call(
        &__g(43)?,
        Args::from([
            p::attr(&self_, S::prec)?,
            p::attr(&self_, S::rounding)?,
            p::attr(&self_, S::Emin)?,
            p::attr(&self_, S::Emax)?,
            p::attr(&self_, S::capitals)?,
            p::attr(&self_, S::clamp)?,
            p::call_method(&p::attr(&self_, S::flags)?, S::copy, Args::default())?,
            p::call_method(&p::attr(&self_, S::traps)?, S::copy, Args::default())?,
            p::attr(&self_, S::_ignored_flags)?,
        ]),
    )?;
    return Ok(nc.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_copy_449__v(a: &mut [Val]) -> R {
    Context_copy_449(std::mem::take(&mut a[0]))
}
static Context_copy_449__D: p::FnDef =
    p::FnDef { name: "copy", qualname: "Context.copy", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Context__raise_error_450(mut self_: Val, mut condition: Val, mut explanation: Val, mut args: Val) -> R {
    let mut error = Val::Unbound;
    error = p::call_method(&__g(36)?, S::get, Args::from([condition.clone(), condition.clone()]))?;
    if p::contains(&p::attr(&self_, S::_ignored_flags)?, &error)? {
        return Ok(p::call_method(&p::call(&error, Args::default())?, S::handle, {
            let mut a451_ = Args::default();
            a451_.push(self_.clone());
            a451_.extend(&args)?;
            a451_
        })?);
    }
    let t452_ = Val::Int(1i64);
    p::setitem(&p::attr(&self_, S::flags)?, &error, t452_)?;
    if !p::truthy(&p::getitem(&p::attr(&self_, S::traps)?, &error)?)? {
        return Ok(p::call_method(&p::call(&condition, Args::default())?, S::handle, {
            let mut a453_ = Args::default();
            a453_.push(self_.clone());
            a453_.extend(&args)?;
            a453_
        })?);
    }
    {
        let e = p::raised(p::call(&error, Args::from([Val::list(vec![condition.clone()])]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__raise_error_450__v(a: &mut [Val]) -> R {
    Context__raise_error_450(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Context__raise_error_450__D: p::FnDef = p::FnDef {
    name: "_raise_error",
    qualname: "Context._raise_error",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::condition, p::Kind::Normal),
        (S::explanation, p::Kind::Normal),
        (S::args, p::Kind::Rest),
    ],
};
pub fn Context__ignore_all_flags_454(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::_ignore_flags, {
        let mut a455_ = Args::default();
        a455_.extend(&__g(35)?)?;
        a455_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__ignore_all_flags_454__v(a: &mut [Val]) -> R {
    Context__ignore_all_flags_454(std::mem::take(&mut a[0]))
}
static Context__ignore_all_flags_454__D: p::FnDef = p::FnDef {
    name: "_ignore_all_flags",
    qualname: "Context._ignore_all_flags",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Context__ignore_flags_456(mut self_: Val, mut flags: Val) -> R {
    let t457_ = p::add(&p::attr(&self_, S::_ignored_flags)?, &Val::list(p::to_vec(&flags)?))?;
    p::set_attr(&self_, S::_ignored_flags, t457_)?;
    return Ok(Val::list(p::to_vec(&flags)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__ignore_flags_456__v(a: &mut [Val]) -> R {
    Context__ignore_flags_456(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context__ignore_flags_456__D: p::FnDef = p::FnDef {
    name: "_ignore_flags",
    qualname: "Context._ignore_flags",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::flags, p::Kind::Rest)],
};
pub fn Context__regard_flags_458(mut self_: Val, mut flags: Val) -> R {
    let mut flag = Val::Unbound;
    if (p::truthy(&flags)? && p::isinstance(&p::at(&flags, 0i64)?, &Val::tuple([__k(188), __k(189)]))?) {
        flags = p::at(&flags, 0i64)?;
    }
    let mut it459_ = p::iter(&flags)?;
    'l461_: while let Some(t460_) = it459_.next()? {
        flag = t460_;
        p::call_method(&p::attr(&self_, S::_ignored_flags)?, S::remove, Args::from([flag.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__regard_flags_458__v(a: &mut [Val]) -> R {
    Context__regard_flags_458(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context__regard_flags_458__D: p::FnDef = p::FnDef {
    name: "_regard_flags",
    qualname: "Context._regard_flags",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::flags, p::Kind::Rest)],
};
pub fn Context_Etiny_462(mut self_: Val) -> R {
    return Ok(p::builtins::to_int(&p::add(&p::sub(&p::attr(&self_, S::Emin)?, &p::attr(&self_, S::prec)?)?, 1i64)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_Etiny_462__v(a: &mut [Val]) -> R {
    Context_Etiny_462(std::mem::take(&mut a[0]))
}
static Context_Etiny_462__D: p::FnDef =
    p::FnDef { name: "Etiny", qualname: "Context.Etiny", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Context_Etop_463(mut self_: Val) -> R {
    return Ok(p::builtins::to_int(&p::add(&p::sub(&p::attr(&self_, S::Emax)?, &p::attr(&self_, S::prec)?)?, 1i64)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_Etop_463__v(a: &mut [Val]) -> R {
    Context_Etop_463(std::mem::take(&mut a[0]))
}
static Context_Etop_463__D: p::FnDef =
    p::FnDef { name: "Etop", qualname: "Context.Etop", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Context__set_rounding_464(mut self_: Val, mut r#type: Val) -> R {
    let mut rounding = Val::Unbound;
    rounding = p::attr(&self_, S::rounding)?;
    let t465_ = r#type.clone();
    p::set_attr(&self_, S::rounding, t465_)?;
    return Ok(rounding.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__set_rounding_464__v(a: &mut [Val]) -> R {
    Context__set_rounding_464(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context__set_rounding_464__D: p::FnDef = p::FnDef {
    name: "_set_rounding",
    qualname: "Context._set_rounding",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::r#type, p::Kind::Normal)],
};
pub fn Context_create_decimal_466(mut self_: Val, mut num: Val) -> R {
    let mut d = Val::Unbound;
    if (p::is_a(&num, T::Str)
        && (p::ne(&num, &p::call_method(&num, S::strip, Args::default())?)? || p::contains(&num, &__k(58))?))
    {
        return Ok(p::call_method(&self_, S::_raise_error, Args::from([__g(24)?, __k(190)]))?);
    }
    d = p::call(&__g(41)?, Args::from([num.clone()]).with(S::context, self_.clone()))?;
    if (p::truthy(&p::call_method(&d, S::_isnan, Args::default())?)?
        && p::gt(p::len(&p::attr(&d, S::_int)?)?, &p::sub(&p::attr(&self_, S::prec)?, &p::attr(&self_, S::clamp)?)?)?)
    {
        return Ok(p::call_method(&self_, S::_raise_error, Args::from([__g(24)?, __k(191)]))?);
    }
    return Ok(p::call_method(&d, S::_fix, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_create_decimal_466__v(a: &mut [Val]) -> R {
    Context_create_decimal_466(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_create_decimal_466__D: p::FnDef = p::FnDef {
    name: "create_decimal",
    qualname: "Context.create_decimal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::num, p::Kind::Normal)],
};
pub fn Context_create_decimal_from_float_467(mut self_: Val, mut f: Val) -> R {
    let mut d = Val::Unbound;
    d = p::call_method(&__g(41)?, S::from_float, Args::from([f.clone()]))?;
    return Ok(p::call_method(&d, S::_fix, Args::from([self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_create_decimal_from_float_467__v(a: &mut [Val]) -> R {
    Context_create_decimal_from_float_467(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_create_decimal_from_float_467__D: p::FnDef = p::FnDef {
    name: "create_decimal_from_float",
    qualname: "Context.create_decimal_from_float",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn Context_abs_468(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::__abs__, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_abs_468__v(a: &mut [Val]) -> R {
    Context_abs_468(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_abs_468__D: p::FnDef = p::FnDef {
    name: "abs",
    qualname: "Context.abs",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_add_469(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__add__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_add_469__v(a: &mut [Val]) -> R {
    Context_add_469(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_add_469__D: p::FnDef = p::FnDef {
    name: "add",
    qualname: "Context.add",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context__apply_470(mut self_: Val, mut a: Val) -> R {
    return Ok(Val::Str(p::str(&p::call_method(&a, S::_fix, Args::from([self_.clone()]))?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context__apply_470__v(a: &mut [Val]) -> R {
    Context__apply_470(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context__apply_470__D: p::FnDef = p::FnDef {
    name: "_apply",
    qualname: "Context._apply",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_canonical_471(mut self_: Val, mut a: Val) -> R {
    if !p::isinstance(&a, &__g(41)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(193)]))?);
            return Err(e);
        }
    }
    return Ok(p::call_method(&a, S::canonical, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_canonical_471__v(a: &mut [Val]) -> R {
    Context_canonical_471(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_canonical_471__D: p::FnDef = p::FnDef {
    name: "canonical",
    qualname: "Context.canonical",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_compare_472(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::compare, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_compare_472__v(a: &mut [Val]) -> R {
    Context_compare_472(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_compare_472__D: p::FnDef = p::FnDef {
    name: "compare",
    qualname: "Context.compare",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_compare_signal_473(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::compare_signal, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_compare_signal_473__v(a: &mut [Val]) -> R {
    Context_compare_signal_473(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_compare_signal_473__D: p::FnDef = p::FnDef {
    name: "compare_signal",
    qualname: "Context.compare_signal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_compare_total_474(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::compare_total, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_compare_total_474__v(a: &mut [Val]) -> R {
    Context_compare_total_474(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_compare_total_474__D: p::FnDef = p::FnDef {
    name: "compare_total",
    qualname: "Context.compare_total",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_compare_total_mag_475(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::compare_total_mag, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_compare_total_mag_475__v(a: &mut [Val]) -> R {
    Context_compare_total_mag_475(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_compare_total_mag_475__D: p::FnDef = p::FnDef {
    name: "compare_total_mag",
    qualname: "Context.compare_total_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_copy_abs_476(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::copy_abs, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_copy_abs_476__v(a: &mut [Val]) -> R {
    Context_copy_abs_476(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_copy_abs_476__D: p::FnDef = p::FnDef {
    name: "copy_abs",
    qualname: "Context.copy_abs",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_copy_decimal_477(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call(&__g(41)?, Args::from([a.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_copy_decimal_477__v(a: &mut [Val]) -> R {
    Context_copy_decimal_477(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_copy_decimal_477__D: p::FnDef = p::FnDef {
    name: "copy_decimal",
    qualname: "Context.copy_decimal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_copy_negate_478(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::copy_negate, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_copy_negate_478__v(a: &mut [Val]) -> R {
    Context_copy_negate_478(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_copy_negate_478__D: p::FnDef = p::FnDef {
    name: "copy_negate",
    qualname: "Context.copy_negate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_copy_sign_479(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::copy_sign, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_copy_sign_479__v(a: &mut [Val]) -> R {
    Context_copy_sign_479(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_copy_sign_479__D: p::FnDef = p::FnDef {
    name: "copy_sign",
    qualname: "Context.copy_sign",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_divide_480(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__truediv__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_divide_480__v(a: &mut [Val]) -> R {
    Context_divide_480(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_divide_480__D: p::FnDef = p::FnDef {
    name: "divide",
    qualname: "Context.divide",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_divide_int_481(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__floordiv__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_divide_int_481__v(a: &mut [Val]) -> R {
    Context_divide_int_481(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_divide_int_481__D: p::FnDef = p::FnDef {
    name: "divide_int",
    qualname: "Context.divide_int",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_divmod_482(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__divmod__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_divmod_482__v(a: &mut [Val]) -> R {
    Context_divmod_482(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_divmod_482__D: p::FnDef = p::FnDef {
    name: "divmod",
    qualname: "Context.divmod",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_exp_483(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::exp, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_exp_483__v(a: &mut [Val]) -> R {
    Context_exp_483(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_exp_483__D: p::FnDef = p::FnDef {
    name: "exp",
    qualname: "Context.exp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_fma_484(mut self_: Val, mut a: Val, mut b: Val, mut c: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::fma, Args::from([b.clone(), c.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_fma_484__v(a: &mut [Val]) -> R {
    Context_fma_484(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Context_fma_484__D: p::FnDef = p::FnDef {
    name: "fma",
    qualname: "Context.fma",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal), (S::c, p::Kind::Normal)],
};
pub fn Context_is_canonical_485(mut self_: Val, mut a: Val) -> R {
    if !p::isinstance(&a, &__g(41)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(194)]))?);
            return Err(e);
        }
    }
    return Ok(p::call_method(&a, S::is_canonical, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_canonical_485__v(a: &mut [Val]) -> R {
    Context_is_canonical_485(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_canonical_485__D: p::FnDef = p::FnDef {
    name: "is_canonical",
    qualname: "Context.is_canonical",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_finite_486(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_finite, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_finite_486__v(a: &mut [Val]) -> R {
    Context_is_finite_486(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_finite_486__D: p::FnDef = p::FnDef {
    name: "is_finite",
    qualname: "Context.is_finite",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_infinite_487(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_infinite, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_infinite_487__v(a: &mut [Val]) -> R {
    Context_is_infinite_487(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_infinite_487__D: p::FnDef = p::FnDef {
    name: "is_infinite",
    qualname: "Context.is_infinite",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_nan_488(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_nan, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_nan_488__v(a: &mut [Val]) -> R {
    Context_is_nan_488(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_nan_488__D: p::FnDef = p::FnDef {
    name: "is_nan",
    qualname: "Context.is_nan",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_normal_489(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_normal, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_normal_489__v(a: &mut [Val]) -> R {
    Context_is_normal_489(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_normal_489__D: p::FnDef = p::FnDef {
    name: "is_normal",
    qualname: "Context.is_normal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_qnan_490(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_qnan, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_qnan_490__v(a: &mut [Val]) -> R {
    Context_is_qnan_490(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_qnan_490__D: p::FnDef = p::FnDef {
    name: "is_qnan",
    qualname: "Context.is_qnan",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_signed_491(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_signed, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_signed_491__v(a: &mut [Val]) -> R {
    Context_is_signed_491(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_signed_491__D: p::FnDef = p::FnDef {
    name: "is_signed",
    qualname: "Context.is_signed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_snan_492(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_snan, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_snan_492__v(a: &mut [Val]) -> R {
    Context_is_snan_492(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_snan_492__D: p::FnDef = p::FnDef {
    name: "is_snan",
    qualname: "Context.is_snan",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_subnormal_493(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_subnormal, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_subnormal_493__v(a: &mut [Val]) -> R {
    Context_is_subnormal_493(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_subnormal_493__D: p::FnDef = p::FnDef {
    name: "is_subnormal",
    qualname: "Context.is_subnormal",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_is_zero_494(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::is_zero, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_is_zero_494__v(a: &mut [Val]) -> R {
    Context_is_zero_494(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_is_zero_494__D: p::FnDef = p::FnDef {
    name: "is_zero",
    qualname: "Context.is_zero",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_ln_495(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::ln, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_ln_495__v(a: &mut [Val]) -> R {
    Context_ln_495(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_ln_495__D: p::FnDef = p::FnDef {
    name: "ln",
    qualname: "Context.ln",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_log10_496(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::log10, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_log10_496__v(a: &mut [Val]) -> R {
    Context_log10_496(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_log10_496__D: p::FnDef = p::FnDef {
    name: "log10",
    qualname: "Context.log10",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_logb_497(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::logb, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_logb_497__v(a: &mut [Val]) -> R {
    Context_logb_497(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_logb_497__D: p::FnDef = p::FnDef {
    name: "logb",
    qualname: "Context.logb",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_logical_and_498(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::logical_and, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_logical_and_498__v(a: &mut [Val]) -> R {
    Context_logical_and_498(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_logical_and_498__D: p::FnDef = p::FnDef {
    name: "logical_and",
    qualname: "Context.logical_and",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_logical_invert_499(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::logical_invert, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_logical_invert_499__v(a: &mut [Val]) -> R {
    Context_logical_invert_499(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_logical_invert_499__D: p::FnDef = p::FnDef {
    name: "logical_invert",
    qualname: "Context.logical_invert",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_logical_or_500(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::logical_or, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_logical_or_500__v(a: &mut [Val]) -> R {
    Context_logical_or_500(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_logical_or_500__D: p::FnDef = p::FnDef {
    name: "logical_or",
    qualname: "Context.logical_or",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_logical_xor_501(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::logical_xor, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_logical_xor_501__v(a: &mut [Val]) -> R {
    Context_logical_xor_501(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_logical_xor_501__D: p::FnDef = p::FnDef {
    name: "logical_xor",
    qualname: "Context.logical_xor",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_max_502(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::max, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_max_502__v(a: &mut [Val]) -> R {
    Context_max_502(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_max_502__D: p::FnDef = p::FnDef {
    name: "max",
    qualname: "Context.max",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_max_mag_503(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::max_mag, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_max_mag_503__v(a: &mut [Val]) -> R {
    Context_max_mag_503(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_max_mag_503__D: p::FnDef = p::FnDef {
    name: "max_mag",
    qualname: "Context.max_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_min_504(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::min, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_min_504__v(a: &mut [Val]) -> R {
    Context_min_504(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_min_504__D: p::FnDef = p::FnDef {
    name: "min",
    qualname: "Context.min",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_min_mag_505(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::min_mag, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_min_mag_505__v(a: &mut [Val]) -> R {
    Context_min_mag_505(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_min_mag_505__D: p::FnDef = p::FnDef {
    name: "min_mag",
    qualname: "Context.min_mag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_minus_506(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::__neg__, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_minus_506__v(a: &mut [Val]) -> R {
    Context_minus_506(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_minus_506__D: p::FnDef = p::FnDef {
    name: "minus",
    qualname: "Context.minus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_multiply_507(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__mul__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_multiply_507__v(a: &mut [Val]) -> R {
    Context_multiply_507(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_multiply_507__D: p::FnDef = p::FnDef {
    name: "multiply",
    qualname: "Context.multiply",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_next_minus_508(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::next_minus, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_next_minus_508__v(a: &mut [Val]) -> R {
    Context_next_minus_508(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_next_minus_508__D: p::FnDef = p::FnDef {
    name: "next_minus",
    qualname: "Context.next_minus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_next_plus_509(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::next_plus, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_next_plus_509__v(a: &mut [Val]) -> R {
    Context_next_plus_509(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_next_plus_509__D: p::FnDef = p::FnDef {
    name: "next_plus",
    qualname: "Context.next_plus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_next_toward_510(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::next_toward, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_next_toward_510__v(a: &mut [Val]) -> R {
    Context_next_toward_510(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_next_toward_510__D: p::FnDef = p::FnDef {
    name: "next_toward",
    qualname: "Context.next_toward",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_normalize_511(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::normalize, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_normalize_511__v(a: &mut [Val]) -> R {
    Context_normalize_511(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_normalize_511__D: p::FnDef = p::FnDef {
    name: "normalize",
    qualname: "Context.normalize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_number_class_512(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::number_class, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_number_class_512__v(a: &mut [Val]) -> R {
    Context_number_class_512(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_number_class_512__D: p::FnDef = p::FnDef {
    name: "number_class",
    qualname: "Context.number_class",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_plus_513(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::__pos__, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_plus_513__v(a: &mut [Val]) -> R {
    Context_plus_513(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_plus_513__D: p::FnDef = p::FnDef {
    name: "plus",
    qualname: "Context.plus",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_power_514(mut self_: Val, mut a: Val, mut b: Val, mut modulo: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__pow__, Args::from([b.clone(), modulo.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_power_514__v(a: &mut [Val]) -> R {
    Context_power_514(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Context_power_514__D: p::FnDef = p::FnDef {
    name: "power",
    qualname: "Context.power",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::modulo, p::Kind::Normal),
    ],
};
pub fn Context_quantize_515(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::quantize, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_quantize_515__v(a: &mut [Val]) -> R {
    Context_quantize_515(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_quantize_515__D: p::FnDef = p::FnDef {
    name: "quantize",
    qualname: "Context.quantize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_radix_516(mut self_: Val) -> R {
    return Ok(p::call(&__g(41)?, Args::from([Val::Int(10i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_radix_516__v(a: &mut [Val]) -> R {
    Context_radix_516(std::mem::take(&mut a[0]))
}
static Context_radix_516__D: p::FnDef =
    p::FnDef { name: "radix", qualname: "Context.radix", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Context_remainder_517(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__mod__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_remainder_517__v(a: &mut [Val]) -> R {
    Context_remainder_517(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_remainder_517__D: p::FnDef = p::FnDef {
    name: "remainder",
    qualname: "Context.remainder",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_remainder_near_518(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::remainder_near, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_remainder_near_518__v(a: &mut [Val]) -> R {
    Context_remainder_near_518(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_remainder_near_518__D: p::FnDef = p::FnDef {
    name: "remainder_near",
    qualname: "Context.remainder_near",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_rotate_519(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::rotate, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_rotate_519__v(a: &mut [Val]) -> R {
    Context_rotate_519(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_rotate_519__D: p::FnDef = p::FnDef {
    name: "rotate",
    qualname: "Context.rotate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_same_quantum_520(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::same_quantum, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_same_quantum_520__v(a: &mut [Val]) -> R {
    Context_same_quantum_520(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_same_quantum_520__D: p::FnDef = p::FnDef {
    name: "same_quantum",
    qualname: "Context.same_quantum",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_scaleb_521(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::scaleb, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_scaleb_521__v(a: &mut [Val]) -> R {
    Context_scaleb_521(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_scaleb_521__D: p::FnDef = p::FnDef {
    name: "scaleb",
    qualname: "Context.scaleb",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_shift_522(mut self_: Val, mut a: Val, mut b: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::shift, Args::from([b.clone()]).with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_shift_522__v(a: &mut [Val]) -> R {
    Context_shift_522(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_shift_522__D: p::FnDef = p::FnDef {
    name: "shift",
    qualname: "Context.shift",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_sqrt_523(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::sqrt, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_sqrt_523__v(a: &mut [Val]) -> R {
    Context_sqrt_523(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_sqrt_523__D: p::FnDef = p::FnDef {
    name: "sqrt",
    qualname: "Context.sqrt",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_subtract_524(mut self_: Val, mut a: Val, mut b: Val) -> R {
    let mut r = Val::Unbound;
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    r = p::call_method(&a, S::__sub__, Args::from([b.clone()]).with(S::context, self_.clone()))?;
    if p::same(&r, &Val::NotImplemented) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &b)?]))?);
            return Err(e);
        }
    } else {
        return Ok(r.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_subtract_524__v(a: &mut [Val]) -> R {
    Context_subtract_524(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Context_subtract_524__D: p::FnDef = p::FnDef {
    name: "subtract",
    qualname: "Context.subtract",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Context_to_eng_string_525(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::to_eng_string, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_to_eng_string_525__v(a: &mut [Val]) -> R {
    Context_to_eng_string_525(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_to_eng_string_525__D: p::FnDef = p::FnDef {
    name: "to_eng_string",
    qualname: "Context.to_eng_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_to_sci_string_526(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::__str__, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_to_sci_string_526__v(a: &mut [Val]) -> R {
    Context_to_sci_string_526(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_to_sci_string_526__D: p::FnDef = p::FnDef {
    name: "to_sci_string",
    qualname: "Context.to_sci_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_to_integral_exact_527(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::to_integral_exact, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_to_integral_exact_527__v(a: &mut [Val]) -> R {
    Context_to_integral_exact_527(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_to_integral_exact_527__D: p::FnDef = p::FnDef {
    name: "to_integral_exact",
    qualname: "Context.to_integral_exact",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn Context_to_integral_value_528(mut self_: Val, mut a: Val) -> R {
    a = _convert_other(a.clone(), Val::Bool(true), Val::Bool(false))?;
    return Ok(p::call_method(&a, S::to_integral_value, Args::default().with(S::context, self_.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Context_to_integral_value_528__v(a: &mut [Val]) -> R {
    Context_to_integral_value_528(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Context_to_integral_value_528__D: p::FnDef = p::FnDef {
    name: "to_integral_value",
    qualname: "Context.to_integral_value",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn _WorkRep___init___529(mut self_: Val, mut value: Val) -> R {
    if value.is_none() {
        let t530_ = Val::None;
        p::set_attr(&self_, S::sign, t530_)?;
        let t531_ = Val::Int(0i64);
        p::set_attr(&self_, S::int, t531_)?;
        let t532_ = Val::None;
        p::set_attr(&self_, S::exp, t532_)?;
    } else {
        if p::isinstance(&value, &__g(41)?)? {
            let t533_ = p::attr(&value, S::_sign)?;
            p::set_attr(&self_, S::sign, t533_)?;
            let t534_ = p::builtins::to_int(&p::attr(&value, S::_int)?)?;
            p::set_attr(&self_, S::int, t534_)?;
            let t535_ = p::attr(&value, S::_exp)?;
            p::set_attr(&self_, S::exp, t535_)?;
        } else {
            let t536_ = p::at(&value, 0i64)?;
            p::set_attr(&self_, S::sign, t536_)?;
            let t537_ = p::at(&value, 1i64)?;
            p::set_attr(&self_, S::int, t537_)?;
            let t538_ = p::at(&value, 2i64)?;
            p::set_attr(&self_, S::exp, t538_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _WorkRep___init___529__v(a: &mut [Val]) -> R {
    _WorkRep___init___529(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _WorkRep___init___529__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_WorkRep.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn _WorkRep___repr___539(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(196),
        &Val::tuple([p::attr(&self_, S::sign)?, p::attr(&self_, S::int)?, p::attr(&self_, S::exp)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _WorkRep___repr___539__v(a: &mut [Val]) -> R {
    _WorkRep___repr___539(std::mem::take(&mut a[0]))
}
static _WorkRep___repr___539__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "_WorkRep.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _normalize(mut op1: Val, mut op2: Val, mut prec: Val) -> R {
    let mut tmp = Val::Unbound;
    let mut other = Val::Unbound;
    let mut tmp_len = Val::Unbound;
    let mut other_len = Val::Unbound;
    let mut exp = Val::Unbound;
    if p::lt(&p::attr(&op1, S::exp)?, &p::attr(&op2, S::exp)?)? {
        tmp = op2.clone();
        other = op1.clone();
    } else {
        tmp = op1.clone();
        other = op2.clone();
    }
    tmp_len = Val::Int(p::len(&Val::Str(p::str(&p::attr(&tmp, S::int)?)?))?);
    other_len = Val::Int(p::len(&Val::Str(p::str(&p::attr(&other, S::int)?)?))?);
    exp = p::add(
        &p::attr(&tmp, S::exp)?,
        &p::builtins::min2(Val::Int((-1i64)), p::sub(&p::sub(&tmp_len, &prec)?, 2i64)?)?,
    )?;
    if p::lt(&p::sub(&p::add(&other_len, &p::attr(&other, S::exp)?)?, 1i64)?, &exp)? {
        let t540_ = Val::Int(1i64);
        p::set_attr(&other, S::int, t540_)?;
        let t541_ = exp.clone();
        p::set_attr(&other, S::exp, t541_)?;
    }
    let t542_ = tmp.clone();
    let t543_ = p::attr(&t542_, S::int)?;
    let t543_ =
        p::inplace(p::Op::Mul, &t543_, &p::pow(10i64, &p::sub(&p::attr(&tmp, S::exp)?, &p::attr(&other, S::exp)?)?)?)?;
    p::set_attr(&t542_, S::int, t543_)?;
    let t544_ = p::attr(&other, S::exp)?;
    p::set_attr(&tmp, S::exp, t544_)?;
    return Ok(Val::tuple([op1.clone(), op2.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _normalize__v(a: &mut [Val]) -> R {
    _normalize(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _normalize__D: p::FnDef = p::FnDef {
    name: "_normalize",
    qualname: "_normalize",
    module: __NAME,
    params: &[(S::op1, p::Kind::Normal), (S::op2, p::Kind::Normal), (S::prec, p::Kind::Normal)],
};
pub fn _normalize__f() -> Val {
    p::cached(&__G, 72, || {
        p::Func::plain(&_normalize__D, _normalize__v, vec![Val::Unbound, Val::Unbound, Val::Int(0i64)])
    })
}
pub fn _decimal_lshift_exact(mut n: Val, mut e: Val) -> R {
    let mut str_n = Val::Unbound;
    let mut val_n = Val::Unbound;
    if p::eq(&n, 0i64)? {
        return Ok(Val::Int(0i64));
    } else {
        if p::ge(&e, 0i64)? {
            return Ok(p::mul(&n, &p::pow(10i64, &e)?)?);
        } else {
            str_n = Val::Str(p::str(&p::builtins::abs(&n)?)?);
            val_n = p::sub(p::len(&str_n)?, p::len(&p::call_method(&str_n, S::rstrip, Args::from([__k(65)]))?)?)?;
            return Ok((if p::lt(&val_n, &p::neg(&e)?)? {
                Val::None
            } else {
                p::floordiv(&n, &p::pow(10i64, &p::neg(&e)?)?)?
            }));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _decimal_lshift_exact__v(a: &mut [Val]) -> R {
    _decimal_lshift_exact(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _decimal_lshift_exact__D: p::FnDef = p::FnDef {
    name: "_decimal_lshift_exact",
    qualname: "_decimal_lshift_exact",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal), (S::e, p::Kind::Normal)],
};
pub fn _decimal_lshift_exact__f() -> Val {
    p::cached(&__G, 73, || p::Func::plain(&_decimal_lshift_exact__D, _decimal_lshift_exact__v, vec![]))
}
pub fn _sqrt_nearest(mut n: Val, mut a: Val) -> R {
    let mut b = Val::Unbound;
    if (p::le(&n, 0i64)? || p::le(&a, 0i64)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(197)]))?);
            return Err(e);
        }
    }
    b = Val::Int(0i64);
    'l545_: while p::ne(&a, &b)? {
        let t546_ = a.clone();
        let t547_ = p::shr(&p::sub(&a, &p::floordiv(&p::neg(&n)?, &a)?)?, 1i64)?;
        b = t546_;
        a = t547_;
    }
    return Ok(a.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _sqrt_nearest__v(a: &mut [Val]) -> R {
    _sqrt_nearest(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _sqrt_nearest__D: p::FnDef = p::FnDef {
    name: "_sqrt_nearest",
    qualname: "_sqrt_nearest",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn _sqrt_nearest__f() -> Val {
    p::cached(&__G, 74, || p::Func::plain(&_sqrt_nearest__D, _sqrt_nearest__v, vec![]))
}
pub fn _rshift_nearest(mut x: Val, mut shift: Val) -> R {
    let mut b = Val::Unbound;
    let mut q = Val::Unbound;
    let t548_ = p::shl(1i64, &shift)?;
    let t549_ = p::shr(&x, &shift)?;
    b = t548_;
    q = t549_;
    return Ok(p::add(
        &q,
        &p::gt_v(&p::add(&p::mul(2i64, &p::bitand(&x, &p::sub(&b, 1i64)?)?)?, &p::bitand(&q, 1i64)?)?, &b)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rshift_nearest__v(a: &mut [Val]) -> R {
    _rshift_nearest(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _rshift_nearest__D: p::FnDef = p::FnDef {
    name: "_rshift_nearest",
    qualname: "_rshift_nearest",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::shift, p::Kind::Normal)],
};
pub fn _rshift_nearest__f() -> Val {
    p::cached(&__G, 75, || p::Func::plain(&_rshift_nearest__D, _rshift_nearest__v, vec![]))
}
pub fn _div_nearest(mut a: Val, mut b: Val) -> R {
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let t550_ = p::call(&__k(105), Args::from([a.clone(), b.clone()]))?;
    let [t551_, t552_] = p::unpack::<2>(&t550_)?;
    q = t551_;
    r = t552_;
    return Ok(p::add(&q, &p::gt_v(&p::add(&p::mul(2i64, &r)?, &p::bitand(&q, 1i64)?)?, &b)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _div_nearest__v(a: &mut [Val]) -> R {
    _div_nearest(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _div_nearest__D: p::FnDef = p::FnDef {
    name: "_div_nearest",
    qualname: "_div_nearest",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn _div_nearest__f() -> Val {
    p::cached(&__G, 76, || p::Func::plain(&_div_nearest__D, _div_nearest__v, vec![]))
}
pub fn _ilog(mut x: Val, mut M: Val, mut L: Val) -> R {
    let mut y = Val::Unbound;
    let mut R_ = Val::Unbound;
    let mut T_ = Val::Unbound;
    let mut yshift = Val::Unbound;
    let mut w = Val::Unbound;
    let mut k = Val::Unbound;
    y = p::sub(&x, &M)?;
    R_ = Val::Int(0i64);
    'l553_: while ((p::le(&R_, &L)? && p::ge(&p::shl(&p::builtins::abs(&y)?, &p::sub(&L, &R_)?)?, &M)?)
        || (p::gt(&R_, &L)? && p::ge(&p::shr(&p::builtins::abs(&y)?, &p::sub(&R_, &L)?)?, &M)?))
    {
        y = _div_nearest(
            p::shl(&p::mul(&M, &y)?, 1i64)?,
            p::add(
                &M,
                &_sqrt_nearest(p::mul(&M, &p::add(&M, &_rshift_nearest(y.clone(), R_.clone())?)?)?, M.clone())?,
            )?,
        )?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut R_)?;
    }
    T_ = p::neg(&p::builtins::to_int(&p::floordiv(
        &p::mul((-10i64), p::len(&Val::Str(p::str(&M)?))?)?,
        &p::mul(3i64, &L)?,
    )?)?)?;
    yshift = _rshift_nearest(y.clone(), R_.clone())?;
    w = _div_nearest(M.clone(), T_.clone())?;
    let mut it554_ = p::range_iter(&[p::sub(&T_, 1i64)?, Val::Int(0i64), Val::Int((-1i64))])?;
    'l556_: while let Some(t555_) = it554_.next()? {
        k = t555_;
        w = p::sub(&_div_nearest(M.clone(), k.clone())?, &_div_nearest(p::mul(&yshift, &w)?, M.clone())?)?;
    }
    return Ok(_div_nearest(p::mul(&w, &y)?, M.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ilog__v(a: &mut [Val]) -> R {
    _ilog(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ilog__D: p::FnDef = p::FnDef {
    name: "_ilog",
    qualname: "_ilog",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::M, p::Kind::Normal), (S::L, p::Kind::Normal)],
};
pub fn _ilog__f() -> Val {
    p::cached(&__G, 77, || p::Func::plain(&_ilog__D, _ilog__v, vec![Val::Unbound, Val::Unbound, Val::Int(8i64)]))
}
pub fn _dlog10(mut c: Val, mut e: Val, mut p_: Val) -> R {
    let mut l = Val::Unbound;
    let mut f = Val::Unbound;
    let mut M = Val::Unbound;
    let mut k = Val::Unbound;
    let mut log_d = Val::Unbound;
    let mut log_10 = Val::Unbound;
    let mut log_tenpower = Val::Unbound;
    p::augment(p::Op::Add, Val::Int(2i64), &mut p_)?;
    l = Val::Int(p::len(&Val::Str(p::str(&c)?))?);
    f = p::sub(&p::add(&e, &l)?, &p::ge_v(&p::add(&e, &l)?, 1i64)?)?;
    if p::gt(&p_, 0i64)? {
        M = p::pow(10i64, &p_)?;
        k = p::sub(&p::add(&e, &p_)?, &f)?;
        if p::ge(&k, 0i64)? {
            p::augment(p::Op::Mul, p::pow(10i64, &k)?, &mut c)?;
        } else {
            c = _div_nearest(c.clone(), p::pow(10i64, &p::neg(&k)?)?)?;
        }
        log_d = _ilog(c.clone(), M.clone(), Val::Int(8i64))?;
        log_10 = p::call(&__g(47)?, Args::from([p_.clone()]))?;
        log_d = _div_nearest(p::mul(&log_d, &M)?, log_10.clone())?;
        log_tenpower = p::mul(&f, &M)?;
    } else {
        log_d = Val::Int(0i64);
        log_tenpower = _div_nearest(f.clone(), p::pow(10i64, &p::neg(&p_)?)?)?;
    }
    return Ok(_div_nearest(p::add(&log_tenpower, &log_d)?, Val::Int(100i64))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dlog10__v(a: &mut [Val]) -> R {
    _dlog10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _dlog10__D: p::FnDef = p::FnDef {
    name: "_dlog10",
    qualname: "_dlog10",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal), (S::e, p::Kind::Normal), (S::p, p::Kind::Normal)],
};
pub fn _dlog10__f() -> Val {
    p::cached(&__G, 78, || p::Func::plain(&_dlog10__D, _dlog10__v, vec![]))
}
pub fn _dlog(mut c: Val, mut e: Val, mut p_: Val) -> R {
    let mut l = Val::Unbound;
    let mut f = Val::Unbound;
    let mut k = Val::Unbound;
    let mut log_d = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut f_log_ten = Val::Unbound;
    p::augment(p::Op::Add, Val::Int(2i64), &mut p_)?;
    l = Val::Int(p::len(&Val::Str(p::str(&c)?))?);
    f = p::sub(&p::add(&e, &l)?, &p::ge_v(&p::add(&e, &l)?, 1i64)?)?;
    if p::gt(&p_, 0i64)? {
        k = p::sub(&p::add(&e, &p_)?, &f)?;
        if p::ge(&k, 0i64)? {
            p::augment(p::Op::Mul, p::pow(10i64, &k)?, &mut c)?;
        } else {
            c = _div_nearest(c.clone(), p::pow(10i64, &p::neg(&k)?)?)?;
        }
        log_d = _ilog(c.clone(), p::pow(10i64, &p_)?, Val::Int(8i64))?;
    } else {
        log_d = Val::Int(0i64);
    }
    if p::truthy(&f)? {
        extra = p::sub(p::len(&Val::Str(p::str(&p::builtins::abs(&f)?)?))?, 1i64)?;
        if p::ge(&p::add(&p_, &extra)?, 0i64)? {
            f_log_ten = _div_nearest(
                p::mul(&f, &p::call(&__g(47)?, Args::from([p::add(&p_, &extra)?]))?)?,
                p::pow(10i64, &extra)?,
            )?;
        } else {
            f_log_ten = Val::Int(0i64);
        }
    } else {
        f_log_ten = Val::Int(0i64);
    }
    return Ok(_div_nearest(p::add(&f_log_ten, &log_d)?, Val::Int(100i64))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dlog__v(a: &mut [Val]) -> R {
    _dlog(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _dlog__D: p::FnDef = p::FnDef {
    name: "_dlog",
    qualname: "_dlog",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal), (S::e, p::Kind::Normal), (S::p, p::Kind::Normal)],
};
pub fn _dlog__f() -> Val {
    p::cached(&__G, 79, || p::Func::plain(&_dlog__D, _dlog__v, vec![]))
}
pub fn _Log10Memoize___init___557(mut self_: Val) -> R {
    let t558_ = __k(198);
    p::set_attr(&self_, S::digits, t558_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Log10Memoize___init___557__v(a: &mut [Val]) -> R {
    _Log10Memoize___init___557(std::mem::take(&mut a[0]))
}
static _Log10Memoize___init___557__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_Log10Memoize.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _Log10Memoize_getdigits_559(mut self_: Val, mut p_: Val) -> R {
    let mut extra = Val::Unbound;
    let mut M = Val::Unbound;
    let mut digits = Val::Unbound;
    if p::lt(&p_, 0i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(199)]))?);
            return Err(e);
        }
    }
    if p::ge(&p_, p::len(&p::attr(&self_, S::digits)?)?)? {
        extra = Val::Int(3i64);
        'l560_: loop {
            M = p::pow(10i64, &p::add(&p::add(&p_, &extra)?, 2i64)?)?;
            digits = Val::Str(p::str(&_div_nearest(
                _ilog(p::mul(10i64, &M)?, M.clone(), Val::Int(8i64))?,
                Val::Int(100i64),
            )?)?);
            if p::ne(&p::slice(&digits, &p::neg(&extra)?, &Val::None, &Val::None)?, &p::mul(&__k(65), &extra)?)? {
                break 'l560_;
            }
            p::augment(p::Op::Add, Val::Int(3i64), &mut extra)?;
        }
        let t561_ = p::slice(
            &p::call_method(&(*p::bound(&digits, "digits")?), S::rstrip, Args::from([__k(65)]))?,
            &Val::None,
            &Val::Int((-1i64)),
            &Val::None,
        )?;
        p::set_attr(&self_, S::digits, t561_)?;
    }
    return Ok(p::builtins::to_int(&p::slice(
        &p::attr(&self_, S::digits)?,
        &Val::None,
        &p::add(&p_, 1i64)?,
        &Val::None,
    )?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Log10Memoize_getdigits_559__v(a: &mut [Val]) -> R {
    _Log10Memoize_getdigits_559(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Log10Memoize_getdigits_559__D: p::FnDef = p::FnDef {
    name: "getdigits",
    qualname: "_Log10Memoize.getdigits",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::p, p::Kind::Normal)],
};
pub fn _iexp(mut x: Val, mut M: Val, mut L: Val) -> R {
    let mut R_ = Val::Unbound;
    let mut T_ = Val::Unbound;
    let mut y = Val::Unbound;
    let mut Mshift = Val::Unbound;
    let mut i = Val::Unbound;
    let mut k = Val::Unbound;
    R_ = p::call(&__g(45)?, Args::from([p::floordiv(&p::shl(&x, &L)?, &M)?]))?;
    T_ = p::neg(&p::builtins::to_int(&p::floordiv(
        &p::mul((-10i64), p::len(&Val::Str(p::str(&M)?))?)?,
        &p::mul(3i64, &L)?,
    )?)?)?;
    y = _div_nearest(x.clone(), T_.clone())?;
    Mshift = p::shl(&M, &R_)?;
    let mut it562_ = p::range_iter(&[p::sub(&T_, 1i64)?, Val::Int(0i64), Val::Int((-1i64))])?;
    'l564_: while let Some(t563_) = it562_.next()? {
        i = t563_;
        y = _div_nearest(p::mul(&x, &p::add(&Mshift, &y)?)?, p::mul(&Mshift, &i)?)?;
    }
    let mut it565_ = p::range_iter(&[p::sub(&R_, 1i64)?, Val::Int((-1i64)), Val::Int((-1i64))])?;
    'l567_: while let Some(t566_) = it565_.next()? {
        k = t566_;
        Mshift = p::shl(&M, &p::add(&k, 2i64)?)?;
        y = _div_nearest(p::mul(&y, &p::add(&y, &Mshift)?)?, Mshift.clone())?;
    }
    return Ok(p::add(&M, &y)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _iexp__v(a: &mut [Val]) -> R {
    _iexp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _iexp__D: p::FnDef = p::FnDef {
    name: "_iexp",
    qualname: "_iexp",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::M, p::Kind::Normal), (S::L, p::Kind::Normal)],
};
pub fn _iexp__f() -> Val {
    p::cached(&__G, 80, || p::Func::plain(&_iexp__D, _iexp__v, vec![Val::Unbound, Val::Unbound, Val::Int(8i64)]))
}
pub fn _dexp(mut c: Val, mut e: Val, mut p_: Val) -> R {
    let mut extra = Val::Unbound;
    let mut q = Val::Unbound;
    let mut shift = Val::Unbound;
    let mut cshift = Val::Unbound;
    let mut quot = Val::Unbound;
    let mut rem = Val::Unbound;
    p::augment(p::Op::Add, Val::Int(2i64), &mut p_)?;
    extra = p::builtins::max2(Val::Int(0i64), p::sub(&p::add(&e, p::len(&Val::Str(p::str(&c)?))?)?, 1i64)?)?;
    q = p::add(&p_, &extra)?;
    shift = p::add(&e, &q)?;
    if p::ge(&shift, 0i64)? {
        cshift = p::mul(&c, &p::pow(10i64, &shift)?)?;
    } else {
        cshift = p::floordiv(&c, &p::pow(10i64, &p::neg(&shift)?)?)?;
    }
    let t568_ = p::call(&__k(105), Args::from([cshift.clone(), p::call(&__g(47)?, Args::from([q.clone()]))?]))?;
    let [t569_, t570_] = p::unpack::<2>(&t568_)?;
    quot = t569_;
    rem = t570_;
    rem = _div_nearest(rem.clone(), p::pow(10i64, &extra)?)?;
    return Ok(Val::tuple([
        _div_nearest(_iexp(rem.clone(), p::pow(10i64, &p_)?, Val::Int(8i64))?, Val::Int(1000i64))?,
        p::add(&p::sub(&quot, &p_)?, 3i64)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dexp__v(a: &mut [Val]) -> R {
    _dexp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _dexp__D: p::FnDef = p::FnDef {
    name: "_dexp",
    qualname: "_dexp",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal), (S::e, p::Kind::Normal), (S::p, p::Kind::Normal)],
};
pub fn _dexp__f() -> Val {
    p::cached(&__G, 81, || p::Func::plain(&_dexp__D, _dexp__v, vec![]))
}
pub fn _dpower(mut xc: Val, mut xe: Val, mut yc: Val, mut ye: Val, mut p_: Val) -> R {
    let mut b = Val::Unbound;
    let mut lxc = Val::Unbound;
    let mut shift = Val::Unbound;
    let mut pc = Val::Unbound;
    let mut coeff = Val::Unbound;
    let mut exp = Val::Unbound;
    b = p::add(p::len(&Val::Str(p::str(&p::builtins::abs(&yc)?)?))?, &ye)?;
    lxc = _dlog(xc.clone(), xe.clone(), p::add(&p::add(&p_, &b)?, 1i64)?)?;
    shift = p::sub(&ye, &b)?;
    if p::ge(&shift, 0i64)? {
        pc = p::mul(&p::mul(&lxc, &yc)?, &p::pow(10i64, &shift)?)?;
    } else {
        pc = _div_nearest(p::mul(&lxc, &yc)?, p::pow(10i64, &p::neg(&shift)?)?)?;
    }
    if p::eq(&pc, 0i64)? {
        if p::eq(&p::ge_v(&p::add(p::len(&Val::Str(p::str(&xc)?))?, &xe)?, 1i64)?, &p::gt_v(&yc, 0i64)?)? {
            let t571_ = p::add(&p::pow(10i64, &p::sub(&p_, 1i64)?)?, 1i64)?;
            let t572_ = p::sub(1i64, &p_)?;
            coeff = t571_;
            exp = t572_;
        } else {
            let t573_ = p::sub(&p::pow(10i64, &p_)?, 1i64)?;
            let t574_ = p::neg(&p_)?;
            coeff = t573_;
            exp = t574_;
        }
    } else {
        let t575_ = _dexp(pc.clone(), p::neg(&p::add(&p_, 1i64)?)?, p::add(&p_, 1i64)?)?;
        let [t576_, t577_] = p::unpack::<2>(&t575_)?;
        coeff = t576_;
        exp = t577_;
        coeff = _div_nearest(coeff.clone(), Val::Int(10i64))?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut exp)?;
    }
    return Ok(Val::tuple([coeff.clone(), exp.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dpower__v(a: &mut [Val]) -> R {
    _dpower(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _dpower__D: p::FnDef = p::FnDef {
    name: "_dpower",
    qualname: "_dpower",
    module: __NAME,
    params: &[
        (S::xc, p::Kind::Normal),
        (S::xe, p::Kind::Normal),
        (S::yc, p::Kind::Normal),
        (S::ye, p::Kind::Normal),
        (S::p, p::Kind::Normal),
    ],
};
pub fn _dpower__f() -> Val {
    p::cached(&__G, 82, || p::Func::plain(&_dpower__D, _dpower__v, vec![]))
}
pub fn _log10_lb(mut c: Val, mut correction: Val) -> R {
    let mut str_c = Val::Unbound;
    if p::le(&c, 0i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(207)]))?);
            return Err(e);
        }
    }
    str_c = Val::Str(p::str(&c)?);
    return Ok(p::sub(&p::mul(100i64, p::len(&str_c)?)?, &p::getitem(&correction, &p::at(&str_c, 0i64)?)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _log10_lb__v(a: &mut [Val]) -> R {
    _log10_lb(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _log10_lb__D: p::FnDef = p::FnDef {
    name: "_log10_lb",
    qualname: "_log10_lb",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal), (S::correction, p::Kind::Normal)],
};
pub fn _log10_lb__f() -> Val {
    p::cached(&__G, 83, || p::Func::plain(&_log10_lb__D, _log10_lb__v, vec![Val::Unbound, __g(70).unwrap_or_default()]))
}
pub fn _convert_other(mut other: Val, mut raiseit: Val, mut allow_float: Val) -> R {
    if p::isinstance(&other, &__g(41)?)? {
        return Ok(other.clone());
    }
    if p::is_a(&other, T::Int) {
        return Ok(p::call(&__g(41)?, Args::from([other.clone()]))?);
    }
    if (p::truthy(&allow_float)? && p::is_a(&other, T::Float)) {
        return Ok(p::call_method(&__g(41)?, S::from_float, Args::from([other.clone()]))?);
    }
    if p::truthy(&raiseit)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(192), &other)?]))?);
            return Err(e);
        }
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _convert_other__v(a: &mut [Val]) -> R {
    _convert_other(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _convert_other__D: p::FnDef = p::FnDef {
    name: "_convert_other",
    qualname: "_convert_other",
    module: __NAME,
    params: &[(S::other, p::Kind::Normal), (S::raiseit, p::Kind::Normal), (S::allow_float, p::Kind::Normal)],
};
pub fn _convert_other__f() -> Val {
    p::cached(&__G, 84, || {
        p::Func::plain(&_convert_other__D, _convert_other__v, vec![Val::Unbound, Val::Bool(false), Val::Bool(false)])
    })
}
pub fn _convert_for_comparison(mut self_: Val, mut other: Val, mut equality_op: Val) -> R {
    let mut context = Val::Unbound;
    if p::isinstance(&other, &__g(41)?)? {
        return Ok(Val::tuple([self_.clone(), other.clone()]));
    }
    if p::isinstance(&other, &crate::numbers::g__Rational()?)? {
        if !p::truthy(&p::attr(&self_, S::_is_special)?)? {
            self_ = _dec_from_triple(
                p::attr(&self_, S::_sign)?,
                Val::Str(p::str(&p::mul(
                    &p::builtins::to_int(&p::attr(&self_, S::_int)?)?,
                    &p::attr(&other, S::denominator)?,
                )?)?),
                p::attr(&self_, S::_exp)?,
                Val::Bool(false),
            )?;
        }
        return Ok(Val::tuple([self_.clone(), p::call(&__g(41)?, Args::from([p::attr(&other, S::numerator)?]))?]));
    }
    if (p::truthy(&equality_op)?
        && p::isinstance(&other, &crate::numbers::g__Complex()?)?
        && p::eq(&p::attr(&other, S::imag)?, 0i64)?)
    {
        other = p::attr(&other, S::real)?;
    }
    if p::is_a(&other, T::Float) {
        context = getcontext()?;
        if p::truthy(&equality_op)? {
            let t579_ = Val::Int(1i64);
            p::setitem(&p::attr(&context, S::flags)?, &__g(34)?, t579_)?;
        } else {
            p::call_method(&context, S::_raise_error, Args::from([__g(34)?, __k(78)]))?;
        }
        return Ok(Val::tuple([self_.clone(), p::call_method(&__g(41)?, S::from_float, Args::from([other.clone()]))?]));
    }
    return Ok(Val::tuple([Val::NotImplemented, Val::NotImplemented]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _convert_for_comparison__v(a: &mut [Val]) -> R {
    _convert_for_comparison(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _convert_for_comparison__D: p::FnDef = p::FnDef {
    name: "_convert_for_comparison",
    qualname: "_convert_for_comparison",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::equality_op, p::Kind::Normal)],
};
pub fn _convert_for_comparison__f() -> Val {
    p::cached(&__G, 85, || {
        p::Func::plain(
            &_convert_for_comparison__D,
            _convert_for_comparison__v,
            vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn _parse_format_specifier(mut format_spec: Val, mut _localeconv: Val) -> R {
    let mut m = Val::Unbound;
    let mut format_dict = Val::Unbound;
    let mut fill = Val::Unbound;
    let mut align = Val::Unbound;
    m = p::call_method(&__g(55)?, S::r#match, Args::from([format_spec.clone()]))?;
    if m.is_none() {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::add(&__k(212), &format_spec)?]))?);
            return Err(e);
        }
    }
    format_dict = p::call_method(&m, S::groupdict, Args::default())?;
    fill = p::getitem(&format_dict, &__k(213))?;
    align = p::getitem(&format_dict, &__k(214))?;
    let t583_ = Val::Bool(!p::getitem(&format_dict, &__k(215))?.is_none());
    p::setitem(&format_dict, &__k(215), t583_)?;
    if p::truthy(&p::getitem(&format_dict, &__k(215))?)? {
        if !fill.is_none() {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::add(&__k(216), &format_spec)?]))?);
                return Err(e);
            }
        }
        if !align.is_none() {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::add(&__k(217), &format_spec)?]))?);
                return Err(e);
            }
        }
    }
    let t584_ = {
        let t585_ = fill.clone();
        if !p::truthy(&t585_)? { __k(218) } else { t585_ }
    };
    p::setitem(&format_dict, &__k(213), t584_)?;
    let t586_ = {
        let t587_ = align.clone();
        if !p::truthy(&t587_)? { __k(219) } else { t587_ }
    };
    p::setitem(&format_dict, &__k(214), t586_)?;
    if p::getitem(&format_dict, &__k(61))?.is_none() {
        let t588_ = __k(91);
        p::setitem(&format_dict, &__k(61), t588_)?;
    }
    let t589_ = p::builtins::to_int(&{
        let t590_ = p::getitem(&format_dict, &__k(220))?;
        if !p::truthy(&t590_)? { __k(65) } else { t590_ }
    })?;
    p::setitem(&format_dict, &__k(220), t589_)?;
    if !p::getitem(&format_dict, &__k(166))?.is_none() {
        let t591_ = p::builtins::to_int(&p::getitem(&format_dict, &__k(166))?)?;
        p::setitem(&format_dict, &__k(166), t591_)?;
    }
    if p::eq(&p::getitem(&format_dict, &__k(166))?, 0i64)? {
        if (p::getitem(&format_dict, &__k(162))?.is_none()
            || p::contains(&__k(221), &p::getitem(&format_dict, &__k(162))?)?)
        {
            let t592_ = Val::Int(1i64);
            p::setitem(&format_dict, &__k(166), t592_)?;
        }
    }
    if p::eq_str(&p::getitem(&format_dict, &__k(162))?, "n")? {
        let t593_ = __k(164);
        p::setitem(&format_dict, &__k(162), t593_)?;
        if _localeconv.is_none() {
            _localeconv = p::call(&__k(222), Args::default())?;
        }
        if !p::getitem(&format_dict, &__k(223))?.is_none() {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::add(&__k(224), &format_spec)?]))?);
                return Err(e);
            }
        }
        let t594_ = p::getitem(&_localeconv, &__k(223))?;
        p::setitem(&format_dict, &__k(223), t594_)?;
        let t595_ = p::getitem(&_localeconv, &__k(225))?;
        p::setitem(&format_dict, &__k(225), t595_)?;
        let t596_ = p::getitem(&_localeconv, &__k(226))?;
        p::setitem(&format_dict, &__k(226), t596_)?;
    } else {
        if p::getitem(&format_dict, &__k(223))?.is_none() {
            let t597_ = __k(59);
            p::setitem(&format_dict, &__k(223), t597_)?;
        }
        let t598_ = Val::list(vec![Val::Int(3i64), Val::Int(0i64)]);
        p::setitem(&format_dict, &__k(225), t598_)?;
        let t599_ = __k(94);
        p::setitem(&format_dict, &__k(226), t599_)?;
    }
    return Ok(format_dict.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parse_format_specifier__v(a: &mut [Val]) -> R {
    _parse_format_specifier(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _parse_format_specifier__D: p::FnDef = p::FnDef {
    name: "_parse_format_specifier",
    qualname: "_parse_format_specifier",
    module: __NAME,
    params: &[(S::format_spec, p::Kind::Normal), (S::_localeconv, p::Kind::Normal)],
};
pub fn _parse_format_specifier__f() -> Val {
    p::cached(&__G, 86, || {
        p::Func::plain(&_parse_format_specifier__D, _parse_format_specifier__v, vec![Val::Unbound, Val::None])
    })
}
pub fn _format_align(mut sign: Val, mut body: Val, mut spec: Val) -> R {
    let mut minimumwidth = Val::Unbound;
    let mut fill = Val::Unbound;
    let mut padding = Val::Unbound;
    let mut align = Val::Unbound;
    let mut result = Val::Unbound;
    let mut half = Val::Unbound;
    minimumwidth = p::getitem(&spec, &__k(220))?;
    fill = p::getitem(&spec, &__k(213))?;
    padding = p::mul(&fill, &p::sub(&p::sub(&minimumwidth, p::len(&sign)?)?, p::len(&body)?)?)?;
    align = p::getitem(&spec, &__k(214))?;
    if p::eq_str(&align, "<")? {
        result = p::add(&p::add(&sign, &body)?, &padding)?;
    } else {
        if p::eq_str(&align, ">")? {
            result = p::add(&p::add(&padding, &sign)?, &body)?;
        } else {
            if p::eq_str(&align, "=")? {
                result = p::add(&p::add(&sign, &padding)?, &body)?;
            } else {
                if p::eq_str(&align, "^")? {
                    half = p::floordiv(p::len(&padding)?, 2i64)?;
                    result = p::add(
                        &p::add(&p::add(&p::slice(&padding, &Val::None, &half, &Val::None)?, &sign)?, &body)?,
                        &p::slice(&padding, &half, &Val::None, &Val::None)?,
                    )?;
                } else {
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([__k(227)]))?);
                        return Err(e);
                    }
                }
            }
        }
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_align__v(a: &mut [Val]) -> R {
    _format_align(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _format_align__D: p::FnDef = p::FnDef {
    name: "_format_align",
    qualname: "_format_align",
    module: __NAME,
    params: &[(S::sign, p::Kind::Normal), (S::body, p::Kind::Normal), (S::spec, p::Kind::Normal)],
};
pub fn _format_align__f() -> Val {
    p::cached(&__G, 87, || p::Func::plain(&_format_align__D, _format_align__v, vec![]))
}
pub fn _group_lengths(mut grouping: Val) -> R {
    if !p::truthy(&grouping)? {
        return Ok(Val::list(vec![]));
    } else {
        if (p::eq(&p::at(&grouping, (-1i64))?, 0i64)? && p::ge(p::len(&grouping)?, 2i64)?) {
            return Ok(p::call(
                &__k(228),
                Args::from([
                    p::slice(&grouping, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                    p::itertools::repeat(Args::from([p::at(&grouping, (-2i64))?]))?,
                ]),
            )?);
        } else {
            if p::eq(&p::at(&grouping, (-1i64))?, &__k(229))? {
                return Ok(p::slice(&grouping, &Val::None, &Val::Int((-1i64)), &Val::None)?);
            } else {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(230)]))?);
                    return Err(e);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _group_lengths__v(a: &mut [Val]) -> R {
    _group_lengths(std::mem::take(&mut a[0]))
}
static _group_lengths__D: p::FnDef = p::FnDef {
    name: "_group_lengths",
    qualname: "_group_lengths",
    module: __NAME,
    params: &[(S::grouping, p::Kind::Normal)],
};
pub fn _group_lengths__f() -> Val {
    p::cached(&__G, 88, || p::Func::plain(&_group_lengths__D, _group_lengths__v, vec![]))
}
pub fn _insert_thousands_sep(mut digits: Val, mut spec: Val, mut min_width: Val) -> R {
    let mut sep = Val::Unbound;
    let mut grouping = Val::Unbound;
    let mut groups = Val::Unbound;
    let mut l = Val::Unbound;
    sep = p::getitem(&spec, &__k(223))?;
    grouping = p::getitem(&spec, &__k(225))?;
    groups = Val::list(vec![]);
    let mut it600_ = p::iter(&_group_lengths(grouping.clone())?)?;
    'e603_: {
        'l602_: while let Some(t601_) = it600_.next()? {
            l = t601_;
            if p::le(&l, 0i64)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(231)]))?);
                    return Err(e);
                }
            }
            l = p::builtins::min2(
                p::builtins::max(Args::from([Val::Int(p::len(&digits)?), min_width.clone(), Val::Int(1i64)]))?,
                l.clone(),
            )?;
            p::call_method(
                &groups,
                S::append,
                Args::from([p::add(
                    &p::mul(&__k(65), &p::sub(&l, p::len(&digits)?)?)?,
                    &p::slice(&digits, &p::neg(&l)?, &Val::None, &Val::None)?,
                )?]),
            )?;
            digits = p::slice(&digits, &Val::None, &p::neg(&l)?, &Val::None)?;
            p::augment(p::Op::Sub, l.clone(), &mut min_width)?;
            if (!p::truthy(&digits)? && p::le(&min_width, 0i64)?) {
                break 'e603_;
            }
            p::augment(p::Op::Sub, Val::Int(p::len(&sep)?), &mut min_width)?;
        }
        l = p::builtins::max(Args::from([Val::Int(p::len(&digits)?), min_width.clone(), Val::Int(1i64)]))?;
        p::call_method(
            &groups,
            S::append,
            Args::from([p::add(
                &p::mul(&__k(65), &p::sub(&l, p::len(&digits)?)?)?,
                &p::slice(&digits, &p::neg(&l)?, &Val::None, &Val::None)?,
            )?]),
        )?;
    }
    return Ok(p::call_method(&sep, S::join, Args::from([p::call(&__k(232), Args::from([groups.clone()]))?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _insert_thousands_sep__v(a: &mut [Val]) -> R {
    _insert_thousands_sep(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _insert_thousands_sep__D: p::FnDef = p::FnDef {
    name: "_insert_thousands_sep",
    qualname: "_insert_thousands_sep",
    module: __NAME,
    params: &[(S::digits, p::Kind::Normal), (S::spec, p::Kind::Normal), (S::min_width, p::Kind::Normal)],
};
pub fn _insert_thousands_sep__f() -> Val {
    p::cached(&__G, 89, || {
        p::Func::plain(
            &_insert_thousands_sep__D,
            _insert_thousands_sep__v,
            vec![Val::Unbound, Val::Unbound, Val::Int(1i64)],
        )
    })
}
pub fn _format_sign(mut is_negative: Val, mut spec: Val) -> R {
    if p::truthy(&is_negative)? {
        return Ok(__k(91));
    } else {
        if p::contains(&__k(233), &p::getitem(&spec, &__k(61))?)? {
            return Ok(p::getitem(&spec, &__k(61))?);
        } else {
            return Ok(__k(59));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_sign__v(a: &mut [Val]) -> R {
    _format_sign(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _format_sign__D: p::FnDef = p::FnDef {
    name: "_format_sign",
    qualname: "_format_sign",
    module: __NAME,
    params: &[(S::is_negative, p::Kind::Normal), (S::spec, p::Kind::Normal)],
};
pub fn _format_sign__f() -> Val {
    p::cached(&__G, 90, || p::Func::plain(&_format_sign__D, _format_sign__v, vec![]))
}
pub fn _format_number(mut is_negative: Val, mut intpart: Val, mut fracpart: Val, mut exp: Val, mut spec: Val) -> R {
    let mut sign = Val::Unbound;
    let mut echar = Val::Unbound;
    let mut min_width = Val::Unbound;
    sign = _format_sign(is_negative.clone(), spec.clone())?;
    if (p::truthy(&fracpart)? || p::truthy(&p::getitem(&spec, &__k(234))?)?) {
        fracpart = p::add(&p::getitem(&spec, &__k(226))?, &fracpart)?;
    }
    if (p::ne(&exp, 0i64)? || p::contains(&__k(167), &p::getitem(&spec, &__k(162))?)?) {
        echar = p::getitem(
            &{
                let mut d604_ = p::Dict::with_capacity(4);
                d604_.insert(__k(96), __k(96))?;
                d604_.insert(__k(95), __k(95))?;
                d604_.insert(__k(165), __k(96))?;
                d604_.insert(__k(164), __k(95))?;
                Val::dict(d604_)
            },
            &p::getitem(&spec, &__k(162))?,
        )?;
        p::augment(
            p::Op::Add,
            p::call_method(&__k(235), S::format, Args::from([echar.clone(), exp.clone()]))?,
            &mut fracpart,
        )?;
    }
    if p::eq_str(&p::getitem(&spec, &__k(162))?, "%")? {
        p::augment(p::Op::Add, __k(163), &mut fracpart)?;
    }
    if p::truthy(&p::getitem(&spec, &__k(215))?)? {
        min_width = p::sub(&p::sub(&p::getitem(&spec, &__k(220))?, p::len(&fracpart)?)?, p::len(&sign)?)?;
    } else {
        min_width = Val::Int(0i64);
    }
    intpart = _insert_thousands_sep(intpart.clone(), spec.clone(), min_width.clone())?;
    return Ok(_format_align(sign.clone(), p::add(&intpart, &fracpart)?, spec.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_number__v(a: &mut [Val]) -> R {
    _format_number(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _format_number__D: p::FnDef = p::FnDef {
    name: "_format_number",
    qualname: "_format_number",
    module: __NAME,
    params: &[
        (S::is_negative, p::Kind::Normal),
        (S::intpart, p::Kind::Normal),
        (S::fracpart, p::Kind::Normal),
        (S::exp, p::Kind::Normal),
        (S::spec, p::Kind::Normal),
    ],
};
pub fn _format_number__f() -> Val {
    p::cached(&__G, 91, || p::Func::plain(&_format_number__D, _format_number__v, vec![]))
}
