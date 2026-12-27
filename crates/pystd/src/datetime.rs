//! `datetime`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "datetime";
fn __part0() -> R<()> {
    __set(0, __k(0));
    __set(1, Val::Int(1i64));
    __set(2, Val::Int(9999i64));
    __set(3, Val::Int(3652059i64));
    __set(
        4,
        Val::list(vec![
            Val::Int((-1i64)),
            Val::Int(31i64),
            Val::Int(28i64),
            Val::Int(31i64),
            Val::Int(30i64),
            Val::Int(31i64),
            Val::Int(30i64),
            Val::Int(31i64),
            Val::Int(31i64),
            Val::Int(30i64),
            Val::Int(31i64),
            Val::Int(30i64),
            Val::Int(31i64),
        ]),
    );
    __set(5, Val::list(vec![Val::Int((-1i64))]));
    __set(6, Val::Int(0i64));
    let mut it1_ = p::iter(&p::slice(&__g(4)?, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    'l3_: while let Some(t2_) = it1_.next()? {
        __set(7, t2_);
        p::call_method(&__g(5)?, S::append, Args::from([__g(6)?]))?;
        __set(6, p::inplace(p::Op::Add, &__g(6)?, &__g(7)?)?);
    }
    __set(6, Val::Unbound);
    __set(7, Val::Unbound);
    __set(8, _days_before_year(Val::Int(401i64))?);
    __set(9, _days_before_year(Val::Int(101i64))?);
    __set(10, _days_before_year(Val::Int(5i64))?);
    if !p::eq(&__g(10)?, 1461i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::eq(&__g(8)?, &p::add(&p::mul(4i64, &__g(9)?)?, 1i64)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::eq(&__g(9)?, &p::sub(&p::mul(25i64, &__g(10)?)?, 1i64)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    __set(
        11,
        Val::list(vec![
            Val::None,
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
        ]),
    );
    __set(12, Val::list(vec![Val::None, __k(17), __k(18), __k(19), __k(20), __k(21), __k(22), __k(23)]));
    __set(
        13,
        Val::list(vec![Val::Int(100000i64), Val::Int(10000i64), Val::Int(1000i64), Val::Int(100i64), Val::Int(10i64)]),
    );
    __set(14, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(75));
        ns.set(
            S::__new__,
            p::Func::plain(
                &timedelta___new___89__D,
                timedelta___new___89__v,
                vec![
                    Val::Unbound,
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                ],
            ),
        );
        ns.set(S::__repr__, p::Func::plain(&timedelta___repr___129__D, timedelta___repr___129__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&timedelta___str___130__D, timedelta___str___130__v, vec![]));
        ns.set(
            S::total_seconds,
            p::Func::plain(&timedelta_total_seconds_140__D, timedelta_total_seconds_140__v, vec![]),
        );
        ns.set(
            S::days,
            p::functools::property(Args::from([p::Func::plain(
                &timedelta_days_141__D,
                timedelta_days_141__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::seconds,
            p::functools::property(Args::from([p::Func::plain(
                &timedelta_seconds_142__D,
                timedelta_seconds_142__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::microseconds,
            p::functools::property(Args::from([p::Func::plain(
                &timedelta_microseconds_143__D,
                timedelta_microseconds_143__v,
                vec![],
            )]))?,
        );
        ns.set(S::__add__, p::Func::plain(&timedelta___add___144__D, timedelta___add___144__v, vec![]));
        ns.set(S::__radd__, p::bound_in(&ns, S::__add__)?);
        ns.set(S::__sub__, p::Func::plain(&timedelta___sub___145__D, timedelta___sub___145__v, vec![]));
        ns.set(S::__rsub__, p::Func::plain(&timedelta___rsub___146__D, timedelta___rsub___146__v, vec![]));
        ns.set(S::__neg__, p::Func::plain(&timedelta___neg___147__D, timedelta___neg___147__v, vec![]));
        ns.set(S::__pos__, p::Func::plain(&timedelta___pos___148__D, timedelta___pos___148__v, vec![]));
        ns.set(S::__abs__, p::Func::plain(&timedelta___abs___149__D, timedelta___abs___149__v, vec![]));
        ns.set(S::__mul__, p::Func::plain(&timedelta___mul___150__D, timedelta___mul___150__v, vec![]));
        ns.set(S::__rmul__, p::bound_in(&ns, S::__mul__)?);
        ns.set(
            S::_to_microseconds,
            p::Func::plain(&timedelta__to_microseconds_154__D, timedelta__to_microseconds_154__v, vec![]),
        );
        ns.set(S::__floordiv__, p::Func::plain(&timedelta___floordiv___155__D, timedelta___floordiv___155__v, vec![]));
        ns.set(S::__truediv__, p::Func::plain(&timedelta___truediv___156__D, timedelta___truediv___156__v, vec![]));
        ns.set(S::__mod__, p::Func::plain(&timedelta___mod___160__D, timedelta___mod___160__v, vec![]));
        ns.set(S::__divmod__, p::Func::plain(&timedelta___divmod___161__D, timedelta___divmod___161__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&timedelta___eq___165__D, timedelta___eq___165__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&timedelta___le___166__D, timedelta___le___166__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&timedelta___lt___167__D, timedelta___lt___167__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&timedelta___ge___168__D, timedelta___ge___168__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&timedelta___gt___169__D, timedelta___gt___169__v, vec![]));
        ns.set(S::_cmp, p::Func::plain(&timedelta__cmp_170__D, timedelta__cmp_170__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&timedelta___hash___171__D, timedelta___hash___171__v, vec![]));
        ns.set(S::__bool__, p::Func::plain(&timedelta___bool___173__D, timedelta___bool___173__v, vec![]));
        ns.set(S::_getstate, p::Func::plain(&timedelta__getstate_176__D, timedelta__getstate_176__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&timedelta___reduce___177__D, timedelta___reduce___177__v, vec![]));
        let made = p::build_class("timedelta", "timedelta", __NAME, vec![], ns)?;
        made
    });
    let t178_ = p::call(&__g(14)?, Args::from([Val::Int((-999999999i64))]))?;
    p::set_attr(&__g(14)?, S::min, t178_)?;
    let t179_ = p::call(
        &__g(14)?,
        Args::default()
            .with(S::days, Val::Int(999999999i64))
            .with(S::hours, Val::Int(23i64))
            .with(S::minutes, Val::Int(59i64))
            .with(S::seconds, Val::Int(59i64))
            .with(S::microseconds, Val::Int(999999i64)),
    )?;
    p::set_attr(&__g(14)?, S::max, t179_)?;
    let t180_ = p::call(&__g(14)?, Args::default().with(S::microseconds, Val::Int(1i64)))?;
    p::set_attr(&__g(14)?, S::resolution, t180_)?;
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(89));
        ns.set(
            S::__new__,
            p::Func::plain(
                &date___new___181__D,
                date___new___181__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None],
            ),
        );
        ns.set(
            S::fromtimestamp,
            p::functools::classmethod(Args::from([p::Func::plain(
                &date_fromtimestamp_196__D,
                date_fromtimestamp_196__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::today,
            p::functools::classmethod(Args::from([p::Func::plain(&date_today_207__D, date_today_207__v, vec![])]))?,
        );
        ns.set(
            S::fromordinal,
            p::functools::classmethod(Args::from([p::Func::plain(
                &date_fromordinal_208__D,
                date_fromordinal_208__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fromisoformat,
            p::functools::classmethod(Args::from([p::Func::plain(
                &date_fromisoformat_213__D,
                date_fromisoformat_213__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fromisocalendar,
            p::functools::classmethod(Args::from([p::Func::plain(
                &date_fromisocalendar_220__D,
                date_fromisocalendar_220__v,
                vec![],
            )]))?,
        );
        ns.set(S::__repr__, p::Func::plain(&date___repr___222__D, date___repr___222__v, vec![]));
        ns.set(S::ctime, p::Func::plain(&date_ctime_223__D, date_ctime_223__v, vec![]));
        ns.set(S::strftime, p::Func::plain(&date_strftime_225__D, date_strftime_225__v, vec![]));
        ns.set(S::__format__, p::Func::plain(&date___format___226__D, date___format___226__v, vec![]));
        ns.set(S::isoformat, p::Func::plain(&date_isoformat_227__D, date_isoformat_227__v, vec![]));
        ns.set(S::__str__, p::bound_in(&ns, S::isoformat)?);
        ns.set(
            S::year,
            p::functools::property(Args::from([p::Func::plain(&date_year_228__D, date_year_228__v, vec![])]))?,
        );
        ns.set(
            S::month,
            p::functools::property(Args::from([p::Func::plain(&date_month_229__D, date_month_229__v, vec![])]))?,
        );
        ns.set(
            S::day,
            p::functools::property(Args::from([p::Func::plain(&date_day_230__D, date_day_230__v, vec![])]))?,
        );
        ns.set(S::timetuple, p::Func::plain(&date_timetuple_231__D, date_timetuple_231__v, vec![]));
        ns.set(S::toordinal, p::Func::plain(&date_toordinal_232__D, date_toordinal_232__v, vec![]));
        ns.set(
            S::replace,
            p::Func::plain(
                &date_replace_233__D,
                date_replace_233__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(S::__eq__, p::Func::plain(&date___eq___234__D, date___eq___234__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&date___le___235__D, date___le___235__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&date___lt___236__D, date___lt___236__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&date___ge___237__D, date___ge___237__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&date___gt___238__D, date___gt___238__v, vec![]));
        ns.set(S::_cmp, p::Func::plain(&date__cmp_239__D, date__cmp_239__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&date___hash___246__D, date___hash___246__v, vec![]));
        ns.set(S::__add__, p::Func::plain(&date___add___248__D, date___add___248__v, vec![]));
        ns.set(S::__radd__, p::bound_in(&ns, S::__add__)?);
        ns.set(S::__sub__, p::Func::plain(&date___sub___251__D, date___sub___251__v, vec![]));
        ns.set(S::weekday, p::Func::plain(&date_weekday_252__D, date_weekday_252__v, vec![]));
        ns.set(S::isoweekday, p::Func::plain(&date_isoweekday_253__D, date_isoweekday_253__v, vec![]));
        ns.set(S::isocalendar, p::Func::plain(&date_isocalendar_255__D, date_isocalendar_255__v, vec![]));
        ns.set(S::_getstate, p::Func::plain(&date__getstate_262__D, date__getstate_262__v, vec![]));
        ns.set(S::_date__setstate, p::Func::plain(&date___setstate_266__D, date___setstate_266__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&date___reduce___273__D, date___reduce___273__v, vec![]));
        let made = p::build_class("date", "date", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(16, __g(15)?);
    let t274_ = p::call(&__g(15)?, Args::from([Val::Int(1i64), Val::Int(1i64), Val::Int(1i64)]))?;
    p::set_attr(&__g(15)?, S::min, t274_)?;
    let t275_ = p::call(&__g(15)?, Args::from([Val::Int(9999i64), Val::Int(12i64), Val::Int(31i64)]))?;
    p::set_attr(&__g(15)?, S::max, t275_)?;
    let t276_ = p::call(&__g(14)?, Args::default().with(S::days, Val::Int(1i64)))?;
    p::set_attr(&__g(15)?, S::resolution, t276_)?;
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(100));
        ns.set(S::tzname, p::Func::plain(&tzinfo_tzname_277__D, tzinfo_tzname_277__v, vec![]));
        ns.set(S::utcoffset, p::Func::plain(&tzinfo_utcoffset_278__D, tzinfo_utcoffset_278__v, vec![]));
        ns.set(S::dst, p::Func::plain(&tzinfo_dst_279__D, tzinfo_dst_279__v, vec![]));
        ns.set(S::fromutc, p::Func::plain(&tzinfo_fromutc_280__D, tzinfo_fromutc_280__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&tzinfo___reduce___281__D, tzinfo___reduce___281__v, vec![]));
        let made = p::build_class("tzinfo", "tzinfo", __NAME, vec![], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(S::__new__, p::Func::plain(&IsoCalendarDate___new___282__D, IsoCalendarDate___new___282__v, vec![]));
        ns.set(
            S::year,
            p::functools::property(Args::from([p::Func::plain(
                &IsoCalendarDate_year_283__D,
                IsoCalendarDate_year_283__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::week,
            p::functools::property(Args::from([p::Func::plain(
                &IsoCalendarDate_week_284__D,
                IsoCalendarDate_week_284__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::weekday,
            p::functools::property(Args::from([p::Func::plain(
                &IsoCalendarDate_weekday_285__D,
                IsoCalendarDate_weekday_285__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__reduce__,
            p::Func::plain(&IsoCalendarDate___reduce___286__D, IsoCalendarDate___reduce___286__v, vec![]),
        );
        ns.set(S::__repr__, p::Func::plain(&IsoCalendarDate___repr___287__D, IsoCalendarDate___repr___287__v, vec![]));
        let made = p::build_class("IsoCalendarDate", "IsoCalendarDate", __NAME, vec![__k(109)], ns)?;
        __set(52, made.clone());
        made
    });
    __set(19, __g(18)?);
    __set(18, Val::Unbound);
    __set(20, __g(17)?);
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(110));
        ns.set(
            S::__new__,
            p::Func::plain(
                &time___new___289__D,
                time___new___289__v,
                vec![
                    Val::Unbound,
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::None,
                    Val::Int(0i64),
                ],
            ),
        );
        ns.set(
            S::hour,
            p::functools::property(Args::from([p::Func::plain(&time_hour_308__D, time_hour_308__v, vec![])]))?,
        );
        ns.set(
            S::minute,
            p::functools::property(Args::from([p::Func::plain(&time_minute_309__D, time_minute_309__v, vec![])]))?,
        );
        ns.set(
            S::second,
            p::functools::property(Args::from([p::Func::plain(&time_second_310__D, time_second_310__v, vec![])]))?,
        );
        ns.set(
            S::microsecond,
            p::functools::property(Args::from([p::Func::plain(
                &time_microsecond_311__D,
                time_microsecond_311__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::tzinfo,
            p::functools::property(Args::from([p::Func::plain(&time_tzinfo_312__D, time_tzinfo_312__v, vec![])]))?,
        );
        ns.set(
            S::fold,
            p::functools::property(Args::from([p::Func::plain(&time_fold_313__D, time_fold_313__v, vec![])]))?,
        );
        ns.set(S::__eq__, p::Func::plain(&time___eq___314__D, time___eq___314__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&time___le___315__D, time___le___315__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&time___lt___316__D, time___lt___316__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&time___ge___317__D, time___ge___317__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&time___gt___318__D, time___gt___318__v, vec![]));
        ns.set(
            S::_cmp,
            p::Func::plain(&time__cmp_319__D, time__cmp_319__v, vec![Val::Unbound, Val::Unbound, Val::Bool(false)]),
        );
        ns.set(S::__hash__, p::Func::plain(&time___hash___321__D, time___hash___321__v, vec![]));
        ns.set(S::_tzstr, p::Func::plain(&time__tzstr_330__D, time__tzstr_330__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&time___repr___331__D, time___repr___331__v, vec![]));
        ns.set(
            S::isoformat,
            p::Func::plain(&time_isoformat_332__D, time_isoformat_332__v, vec![Val::Unbound, __k(120)]),
        );
        ns.set(S::__str__, p::bound_in(&ns, S::isoformat)?);
        ns.set(
            S::fromisoformat,
            p::functools::classmethod(Args::from([p::Func::plain(
                &time_fromisoformat_333__D,
                time_fromisoformat_333__v,
                vec![],
            )]))?,
        );
        ns.set(S::strftime, p::Func::plain(&time_strftime_339__D, time_strftime_339__v, vec![]));
        ns.set(S::__format__, p::Func::plain(&time___format___340__D, time___format___340__v, vec![]));
        ns.set(S::utcoffset, p::Func::plain(&time_utcoffset_341__D, time_utcoffset_341__v, vec![]));
        ns.set(S::tzname, p::Func::plain(&time_tzname_342__D, time_tzname_342__v, vec![]));
        ns.set(S::dst, p::Func::plain(&time_dst_343__D, time_dst_343__v, vec![]));
        ns.set(
            S::replace,
            p::Func::plain(
                &time_replace_344__D,
                time_replace_344__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None, Val::None, Val::Bool(true), Val::None],
            ),
        );
        ns.set(
            S::_getstate,
            p::Func::plain(&time__getstate_345__D, time__getstate_345__v, vec![Val::Unbound, Val::Int(3i64)]),
        );
        ns.set(S::_time__setstate, p::Func::plain(&time___setstate_352__D, time___setstate_352__v, vec![]));
        ns.set(S::__reduce_ex__, p::Func::plain(&time___reduce_ex___366__D, time___reduce_ex___366__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&time___reduce___367__D, time___reduce___367__v, vec![]));
        let made = p::build_class("time", "time", __NAME, vec![], ns)?;
        made
    });
    __set(22, __g(21)?);
    let t368_ = p::call(&__g(21)?, Args::from([Val::Int(0i64), Val::Int(0i64), Val::Int(0i64)]))?;
    p::set_attr(&__g(21)?, S::min, t368_)?;
    let t369_ =
        p::call(&__g(21)?, Args::from([Val::Int(23i64), Val::Int(59i64), Val::Int(59i64), Val::Int(999999i64)]))?;
    p::set_attr(&__g(21)?, S::max, t369_)?;
    let t370_ = p::call(&__g(14)?, Args::default().with(S::microseconds, Val::Int(1i64)))?;
    p::set_attr(&__g(21)?, S::resolution, t370_)?;
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__slots__,
            p::add(
                &p::attr(
                    &(match ns.get(S::date) {
                        Some(v) => v,
                        None => __g(15)?,
                    }),
                    S::__slots__,
                )?,
                &p::attr(
                    &(match ns.get(S::time) {
                        Some(v) => v,
                        None => __g(21)?,
                    }),
                    S::__slots__,
                )?,
            )?,
        );
        ns.set(
            S::__new__,
            p::Func::plain(
                &datetime___new___371__D,
                datetime___new___371__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::None,
                    Val::None,
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::Int(0i64),
                    Val::None,
                    Val::Int(0i64),
                ],
            ),
        );
        ns.set(
            S::hour,
            p::functools::property(Args::from([p::Func::plain(&datetime_hour_398__D, datetime_hour_398__v, vec![])]))?,
        );
        ns.set(
            S::minute,
            p::functools::property(Args::from([p::Func::plain(
                &datetime_minute_399__D,
                datetime_minute_399__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::second,
            p::functools::property(Args::from([p::Func::plain(
                &datetime_second_400__D,
                datetime_second_400__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::microsecond,
            p::functools::property(Args::from([p::Func::plain(
                &datetime_microsecond_401__D,
                datetime_microsecond_401__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::tzinfo,
            p::functools::property(Args::from([p::Func::plain(
                &datetime_tzinfo_402__D,
                datetime_tzinfo_402__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fold,
            p::functools::property(Args::from([p::Func::plain(&datetime_fold_403__D, datetime_fold_403__v, vec![])]))?,
        );
        ns.set(
            S::_fromtimestamp,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime__fromtimestamp_404__D,
                datetime__fromtimestamp_404__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fromtimestamp,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_fromtimestamp_433__D,
                datetime_fromtimestamp_433__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::utcfromtimestamp,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_utcfromtimestamp_434__D,
                datetime_utcfromtimestamp_434__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::now,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_now_435__D,
                datetime_now_435__v,
                vec![Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::utcnow,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_utcnow_436__D,
                datetime_utcnow_436__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::combine,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_combine_437__D,
                datetime_combine_437__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(true)],
            )]))?,
        );
        ns.set(
            S::fromisoformat,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_fromisoformat_438__D,
                datetime_fromisoformat_438__v,
                vec![],
            )]))?,
        );
        ns.set(S::timetuple, p::Func::plain(&datetime_timetuple_449__D, datetime_timetuple_449__v, vec![]));
        ns.set(S::_mktime, p::Func::plain(&datetime__mktime_450__D, datetime__mktime_450__v, vec![]));
        ns.set(S::timestamp, p::Func::plain(&datetime_timestamp_459__D, datetime_timestamp_459__v, vec![]));
        ns.set(S::utctimetuple, p::Func::plain(&datetime_utctimetuple_460__D, datetime_utctimetuple_460__v, vec![]));
        ns.set(S::date, p::Func::plain(&datetime_date_467__D, datetime_date_467__v, vec![]));
        ns.set(S::time, p::Func::plain(&datetime_time_468__D, datetime_time_468__v, vec![]));
        ns.set(S::timetz, p::Func::plain(&datetime_timetz_469__D, datetime_timetz_469__v, vec![]));
        ns.set(
            S::replace,
            p::Func::plain(
                &datetime_replace_470__D,
                datetime_replace_470__v,
                vec![
                    Val::Unbound,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::Bool(true),
                    Val::None,
                ],
            ),
        );
        ns.set(
            S::_local_timezone,
            p::Func::plain(&datetime__local_timezone_471__D, datetime__local_timezone_471__v, vec![]),
        );
        ns.set(
            S::astimezone,
            p::Func::plain(&datetime_astimezone_473__D, datetime_astimezone_473__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::ctime, p::Func::plain(&datetime_ctime_474__D, datetime_ctime_474__v, vec![]));
        ns.set(
            S::isoformat,
            p::Func::plain(
                &datetime_isoformat_476__D,
                datetime_isoformat_476__v,
                vec![Val::Unbound, __k(121), __k(120)],
            ),
        );
        ns.set(S::__repr__, p::Func::plain(&datetime___repr___477__D, datetime___repr___477__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&datetime___str___478__D, datetime___str___478__v, vec![]));
        ns.set(
            S::strptime,
            p::functools::classmethod(Args::from([p::Func::plain(
                &datetime_strptime_479__D,
                datetime_strptime_479__v,
                vec![],
            )]))?,
        );
        ns.set(S::utcoffset, p::Func::plain(&datetime_utcoffset_480__D, datetime_utcoffset_480__v, vec![]));
        ns.set(S::tzname, p::Func::plain(&datetime_tzname_481__D, datetime_tzname_481__v, vec![]));
        ns.set(S::dst, p::Func::plain(&datetime_dst_482__D, datetime_dst_482__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&datetime___eq___483__D, datetime___eq___483__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&datetime___le___484__D, datetime___le___484__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&datetime___lt___485__D, datetime___lt___485__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&datetime___ge___486__D, datetime___ge___486__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&datetime___gt___487__D, datetime___gt___487__v, vec![]));
        ns.set(
            S::_cmp,
            p::Func::plain(
                &datetime__cmp_488__D,
                datetime__cmp_488__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(S::__add__, p::Func::plain(&datetime___add___492__D, datetime___add___492__v, vec![]));
        ns.set(S::__radd__, p::bound_in(&ns, S::__add__)?);
        ns.set(S::__sub__, p::Func::plain(&datetime___sub___501__D, datetime___sub___501__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&datetime___hash___502__D, datetime___hash___502__v, vec![]));
        ns.set(
            S::_getstate,
            p::Func::plain(&datetime__getstate_505__D, datetime__getstate_505__v, vec![Val::Unbound, Val::Int(3i64)]),
        );
        ns.set(S::_datetime__setstate, p::Func::plain(&datetime___setstate_515__D, datetime___setstate_515__v, vec![]));
        ns.set(S::__reduce_ex__, p::Func::plain(&datetime___reduce_ex___534__D, datetime___reduce_ex___534__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&datetime___reduce___535__D, datetime___reduce___535__v, vec![]));
        let made = p::build_class("datetime", "datetime", __NAME, vec![__g(15)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    let t536_ = p::call(&__g(23)?, Args::from([Val::Int(1i64), Val::Int(1i64), Val::Int(1i64)]))?;
    p::set_attr(&__g(23)?, S::min, t536_)?;
    let t537_ = p::call(
        &__g(23)?,
        Args::from([
            Val::Int(9999i64),
            Val::Int(12i64),
            Val::Int(31i64),
            Val::Int(23i64),
            Val::Int(59i64),
            Val::Int(59i64),
            Val::Int(999999i64),
        ]),
    )?;
    p::set_attr(&__g(23)?, S::max, t537_)?;
    let t538_ = p::call(&__g(14)?, Args::default().with(S::microseconds, Val::Int(1i64)))?;
    p::set_attr(&__g(23)?, S::resolution, t538_)?;
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(145));
        ns.set(S::_Omitted, p::construct(T::Object, Args::default())?);
        ns.set(
            S::__new__,
            p::Func::plain(
                &timezone___new___539__D,
                timezone___new___539__v,
                vec![Val::Unbound, Val::Unbound, p::bound_in(&ns, S::_Omitted)?],
            ),
        );
        ns.set(
            S::_create,
            p::functools::classmethod(Args::from([p::Func::plain(
                &timezone__create_542__D,
                timezone__create_542__v,
                vec![Val::Unbound, Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::__getinitargs__,
            p::Func::plain(&timezone___getinitargs___545__D, timezone___getinitargs___545__v, vec![]),
        );
        ns.set(S::__eq__, p::Func::plain(&timezone___eq___546__D, timezone___eq___546__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&timezone___hash___547__D, timezone___hash___547__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&timezone___repr___548__D, timezone___repr___548__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&timezone___str___549__D, timezone___str___549__v, vec![]));
        ns.set(S::utcoffset, p::Func::plain(&timezone_utcoffset_550__D, timezone_utcoffset_550__v, vec![]));
        ns.set(S::tzname, p::Func::plain(&timezone_tzname_551__D, timezone_tzname_551__v, vec![]));
        ns.set(S::dst, p::Func::plain(&timezone_dst_552__D, timezone_dst_552__v, vec![]));
        ns.set(S::fromutc, p::Func::plain(&timezone_fromutc_553__D, timezone_fromutc_553__v, vec![]));
        ns.set(
            S::_maxoffset,
            p::call(
                &__g(14)?,
                Args::default().with(S::hours, Val::Int(24i64)).with(S::microseconds, Val::Int((-1i64))),
            )?,
        );
        ns.set(S::_minoffset, p::neg(&p::bound_in(&ns, S::_maxoffset)?)?);
        ns.set(
            S::_name_from_offset,
            p::functools::staticmethod(Args::from([p::Func::plain(
                &timezone__name_from_offset_554__D,
                timezone__name_from_offset_554__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("timezone", "timezone", __NAME, vec![__g(17)?], ns)?;
        made
    });
    let t564_ = p::call_method(&__g(24)?, S::_create, Args::from([p::call(&__g(14)?, Args::from([Val::Int(0i64)]))?]))?;
    __set(25, t564_.clone());
    p::set_attr(&__g(24)?, S::utc, t564_)?;
    let t565_ = p::call_method(
        &__g(24)?,
        S::_create,
        Args::from([p::neg(&p::call(
            &__g(14)?,
            Args::default().with(S::hours, Val::Int(23i64)).with(S::minutes, Val::Int(59i64)),
        )?)?]),
    )?;
    p::set_attr(&__g(24)?, S::min, t565_)?;
    let t566_ = p::call_method(
        &__g(24)?,
        S::_create,
        Args::from([p::call(
            &__g(14)?,
            Args::default().with(S::hours, Val::Int(23i64)).with(S::minutes, Val::Int(59i64)),
        )?]),
    )?;
    p::set_attr(&__g(24)?, S::max, t566_)?;
    __set(
        26,
        p::call(
            &__g(23)?,
            Args::from([Val::Int(1970i64), Val::Int(1i64), Val::Int(1i64)])
                .with(S::tzinfo, p::attr(&__g(24)?, S::utc)?),
        )?,
    );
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
pub fn g__MINYEAR() -> R {
    __g(1)
}
pub fn g__MAXYEAR() -> R {
    __g(2)
}
pub fn g___MAXORDINAL() -> R {
    __g(3)
}
pub fn g___DAYS_IN_MONTH() -> R {
    __g(4)
}
pub fn g___DAYS_BEFORE_MONTH() -> R {
    __g(5)
}
pub fn g__dbm() -> R {
    __g(6)
}
pub fn g__dim() -> R {
    __g(7)
}
pub fn g___DI400Y() -> R {
    __g(8)
}
pub fn g___DI100Y() -> R {
    __g(9)
}
pub fn g___DI4Y() -> R {
    __g(10)
}
pub fn g___MONTHNAMES() -> R {
    __g(11)
}
pub fn g___DAYNAMES() -> R {
    __g(12)
}
pub fn g___FRACTION_CORRECTION() -> R {
    __g(13)
}
pub fn g__timedelta() -> R {
    __g(14)
}
pub fn g__date() -> R {
    __g(15)
}
pub fn g___date_class() -> R {
    __g(16)
}
pub fn g__tzinfo() -> R {
    __g(17)
}
pub fn g__IsoCalendarDate() -> R {
    __g(18)
}
pub fn g___IsoCalendarDate() -> R {
    __g(19)
}
pub fn g___tzinfo_class() -> R {
    __g(20)
}
pub fn g__time() -> R {
    __g(21)
}
pub fn g___time_class() -> R {
    __g(22)
}
pub fn g__datetime() -> R {
    __g(23)
}
pub fn g__timezone() -> R {
    __g(24)
}
pub fn g__UTC() -> R {
    __g(25)
}
pub fn g___EPOCH() -> R {
    __g(26)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_time" => p::time::module(),
        "_math" => p::math::module(),
        "sys" => p::os::sys::module(),
        "_index" => __k(159),
        "_cmp" => _cmp__f(),
        "_get_class_module" => _get_class_module__f(),
        "_is_leap" => _is_leap__f(),
        "_days_before_year" => _days_before_year__f(),
        "_days_in_month" => _days_in_month__f(),
        "_days_before_month" => _days_before_month__f(),
        "_ymd2ord" => _ymd2ord__f(),
        "_ord2ymd" => _ord2ymd__f(),
        "_build_struct_time" => _build_struct_time__f(),
        "_format_time" => _format_time__f(),
        "_format_offset" => _format_offset__f(),
        "_wrap_strftime" => _wrap_strftime__f(),
        "_is_ascii_digit" => _is_ascii_digit__f(),
        "_find_isoformat_datetime_separator" => _find_isoformat_datetime_separator__f(),
        "_parse_isoformat_date" => _parse_isoformat_date__f(),
        "_parse_hh_mm_ss_ff" => _parse_hh_mm_ss_ff__f(),
        "_parse_isoformat_time" => _parse_isoformat_time__f(),
        "_isoweek_to_gregorian" => _isoweek_to_gregorian__f(),
        "_check_tzname" => _check_tzname__f(),
        "_check_utc_offset" => _check_utc_offset__f(),
        "_check_date_fields" => _check_date_fields__f(),
        "_check_time_fields" => _check_time_fields__f(),
        "_check_tzinfo_arg" => _check_tzinfo_arg__f(),
        "_cmperror" => _cmperror__f(),
        "_divide_and_round" => _divide_and_round__f(),
        "_isoweek1monday" => _isoweek1monday__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(54); static __K: p::Globals = p::Globals::new(160); }
static __CONSTS: &[fn() -> Val] = &[
    || {
        Val::tuple([
            Val::str("date"),
            Val::str("datetime"),
            Val::str("time"),
            Val::str("timedelta"),
            Val::str("timezone"),
            Val::str("tzinfo"),
            Val::str("MINYEAR"),
            Val::str("MAXYEAR"),
            Val::str("UTC"),
        ])
    },
    || Val::str("datetime"),
    || Val::str("month must be in 1..12"),
    || Val::str("day must be in 1..%d"),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || Val::str("Jan"),
    || Val::str("Feb"),
    || Val::str("Mar"),
    || Val::str("Apr"),
    || Val::str("May"),
    || Val::str("Jun"),
    || Val::str("Jul"),
    || Val::str("Aug"),
    || Val::str("Sep"),
    || Val::str("Oct"),
    || Val::str("Nov"),
    || Val::str("Dec"),
    || Val::str("Mon"),
    || Val::str("Tue"),
    || Val::str("Wed"),
    || Val::str("Thu"),
    || Val::str("Fri"),
    || Val::str("Sat"),
    || Val::str("Sun"),
    || p::native_attr(&p::time::module(), S::struct_time),
    || Val::str("hours"),
    || Val::str("{:02d}"),
    || Val::str("minutes"),
    || Val::str("{:02d}:{:02d}"),
    || Val::str("seconds"),
    || Val::str("{:02d}:{:02d}:{:02d}"),
    || Val::str("milliseconds"),
    || Val::str("{:02d}:{:02d}:{:02d}.{:03d}"),
    || Val::str("microseconds"),
    || Val::str("{:02d}:{:02d}:{:02d}.{:06d}"),
    || Val::str("Unknown timespec value"),
    || Val::str(""),
    || Val::str("-"),
    || Val::str("+"),
    || Val::str("%s%02d%s%02d"),
    || Val::str("%s%02d"),
    || Val::str(".%06d"),
    || Val::str("%06d"),
    || Val::str("%"),
    || Val::str(":"),
    || Val::str("%%"),
    || Val::str("0123456789"),
    || Val::str("W"),
    || Val::str("Invalid ISO string"),
    || Val::tuple([Val::Int(7i64), Val::Int(8i64), Val::Int(10i64)]),
    || Val::str("Inconsistent use of dash separator"),
    || Val::str("Incomplete time component"),
    || Val::str("Invalid time separator: %c"),
    || Val::str(".,"),
    || Val::str("Invalid microsecond component"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || Val::str("Non-digit values in fraction"),
    || Val::str("Isoformat time too short"),
    || Val::str("Z"),
    || Val::tuple([Val::Int(0i64), Val::Int(1i64), Val::Int(3i64)]),
    || Val::str("Malformed time zone string"),
    || Val::str("tzinfo.tzname() must return None or string, not '%s'"),
    || Val::tuple([Val::str("utcoffset"), Val::str("dst")]),
    || Val::str("tzinfo.%s() must return None or timedelta, not '%s'"),
    || Val::str("%s()=%s, must be strictly between -timedelta(hours=24) and timedelta(hours=24)"),
    || Val::str("year %i is out of range"),
    || Val::str("day is out of range for month"),
    || Val::str("hour must be in 0..23"),
    || Val::str("minute must be in 0..59"),
    || Val::str("second must be in 0..59"),
    || Val::str("microsecond must be in 0..999999"),
    || Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
    || Val::str("fold must be either 0 or 1"),
    || Val::str("tzinfo argument must be None or of a tzinfo subclass"),
    || Val::str("can't compare '%s' to '%s'"),
    || Val::tuple([Val::str("_days"), Val::str("_seconds"), Val::str("_microseconds"), Val::str("_hashcode")]),
    || Val::str("timedelta # of days is too large: %d"),
    || p::tval(T::Object),
    || Val::str("days=%d"),
    || Val::str("seconds=%d"),
    || Val::str("microseconds=%d"),
    || Val::str("0"),
    || Val::str("%s.%s(%s)"),
    || Val::str("%d:%02d:%02d"),
    || Val::str("s"),
    || Val::str("%d day%s, "),
    || p::tval(T::Property),
    || p::tval(T::Int),
    || p::tval(T::Float),
    || Val::tuple([Val::str("_year"), Val::str("_month"), Val::str("_day"), Val::str("_hashcode")]),
    || Val::str("latin1"),
    || {
        Val::str(
            "Failed to encode latin1 string when unpickling a date object. pickle.load(data, encoding='latin1') is assumed.",
        )
    },
    || Val::str("'NoneType' object cannot be interpreted as an integer"),
    || p::tval(T::ClassMethod),
    || Val::str("fromisoformat: argument must be str"),
    || Val::str("%s.%s(%d, %d, %d)"),
    || Val::str("%s %s %2d 00:00:00 %04d"),
    || Val::str("must be str, not %s"),
    || Val::str("%04d-%02d-%02d"),
    || Val::str("result out of range"),
    || Val::tuple([]),
    || Val::str("tzinfo subclass must override tzname()"),
    || Val::str("tzinfo subclass must override utcoffset()"),
    || Val::str("tzinfo subclass must override dst()"),
    || Val::str("fromutc() requires a datetime argument"),
    || Val::str("dt.tzinfo is not self"),
    || Val::str("fromutc() requires a non-None utcoffset() result"),
    || Val::str("fromutc() requires a non-None dst() result"),
    || Val::str("fromutc(): dt.dst gave inconsistent results; cannot convert"),
    || p::tval(T::Tuple),
    || {
        Val::tuple([
            Val::str("_hour"),
            Val::str("_minute"),
            Val::str("_second"),
            Val::str("_microsecond"),
            Val::str("_tzinfo"),
            Val::str("_hashcode"),
            Val::str("_fold"),
        ])
    },
    || {
        Val::str(
            "Failed to encode latin1 string when unpickling a time object. pickle.load(data, encoding='latin1') is assumed.",
        )
    },
    || Val::str("cannot compare naive and aware times"),
    || Val::str("whole minute"),
    || Val::str(", %d, %d"),
    || Val::str(", %d"),
    || Val::str("%s.%s(%d, %d%s)"),
    || Val::str(", tzinfo=%r"),
    || Val::str(")"),
    || Val::str(", fold=1)"),
    || Val::str("auto"),
    || Val::str("T"),
    || Val::str("utcoffset"),
    || Val::str("dst"),
    || Val::str("bad tzinfo state arg"),
    || {
        Val::str(
            "Failed to encode latin1 string when unpickling a datetime object. pickle.load(data, encoding='latin1') is assumed.",
        )
    },
    || p::native_attr(&p::time::module(), S::gmtime),
    || p::native_attr(&p::time::module(), S::localtime),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::str("win"),
    || {
        Val::str(
            "datetime.datetime.utcfromtimestamp() is deprecated and scheduled for removal in a future version. Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.fromtimestamp(t, datetime.UTC).",
        )
    },
    || p::tval(T::DeprecationWarning),
    || {
        Val::str(
            "datetime.datetime.utcnow() is deprecated and scheduled for removal in a future version. Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.now(datetime.UTC).",
        )
    },
    || Val::str("date argument must be a date instance"),
    || Val::str("time argument must be a time instance"),
    || p::builtins::function(S::max).unwrap_or_default(),
    || p::builtins::function(S::min).unwrap_or_default(),
    || Val::str("tz argument must be an instance of tzinfo"),
    || Val::str("%s %s %2d %02d:%02d:%02d %04d"),
    || Val::str("%04d-%02d-%02d%c"),
    || p::tval(T::Str),
    || Val::str(" "),
    || p::stub("_strptime._strptime_datetime"),
    || Val::str("cannot compare naive and aware datetimes"),
    || Val::str("cannot mix naive and timezone-aware time"),
    || Val::tuple([Val::str("_offset"), Val::str("_name")]),
    || Val::str("offset must be a timedelta"),
    || Val::str("name must be a string"),
    || Val::str("offset must be a timedelta strictly between -timedelta(hours=24) and timedelta(hours=24)."),
    || Val::str("datetime.timezone.utc"),
    || Val::str("%s.%s(%r)"),
    || Val::str("%s.%s(%r, %r)"),
    || Val::str("utcoffset() argument must be a datetime instance or None"),
    || Val::str("tzname() argument must be a datetime instance or None"),
    || Val::str("dst() argument must be a datetime instance or None"),
    || Val::str("fromutc: dt.tzinfo is not self"),
    || Val::str("fromutc() argument must be a datetime instance or None"),
    || Val::str("UTC"),
    || p::tval(T::StaticMethod),
    || p::native_attr(&p::functools::operator::module(), S::index),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "MINYEAR",
    "MAXYEAR",
    "_MAXORDINAL",
    "_DAYS_IN_MONTH",
    "_DAYS_BEFORE_MONTH",
    "dbm",
    "dim",
    "_DI400Y",
    "_DI100Y",
    "_DI4Y",
    "_MONTHNAMES",
    "_DAYNAMES",
    "_FRACTION_CORRECTION",
    "timedelta",
    "date",
    "_date_class",
    "tzinfo",
    "IsoCalendarDate",
    "_IsoCalendarDate",
    "_tzinfo_class",
    "time",
    "_time_class",
    "datetime",
    "timezone",
    "UTC",
    "_EPOCH",
    "_cmp",
    "_get_class_module",
    "_is_leap",
    "_days_before_year",
    "_days_in_month",
    "_days_before_month",
    "_ymd2ord",
    "_ord2ymd",
    "_build_struct_time",
    "_format_time",
    "_format_offset",
    "_wrap_strftime",
    "_is_ascii_digit",
    "_find_isoformat_datetime_separator",
    "_parse_isoformat_date",
    "_parse_hh_mm_ss_ff",
    "_parse_isoformat_time",
    "_isoweek_to_gregorian",
    "_check_tzname",
    "_check_utc_offset",
    "_check_date_fields",
    "_check_time_fields",
    "_check_tzinfo_arg",
    "_cmperror",
    "_divide_and_round",
    "__class__.IsoCalendarDate",
    "_isoweek1monday",
];
pub fn _cmp(mut x: Val, mut y: Val) -> R {
    return Ok(Val::Int((if p::eq(&x, &y)? { 0i64 } else { (if p::gt(&x, &y)? { 1i64 } else { (-1i64) }) })));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _cmp__v(a: &mut [Val]) -> R {
    _cmp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _cmp__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "_cmp",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::y, p::Kind::Normal)],
};
pub fn _cmp__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&_cmp__D, _cmp__v, vec![]))
}
pub fn _get_class_module(mut self_: Val) -> R {
    let mut module_name = Val::Unbound;
    module_name = p::attr(&p::attr(&self_, S::__class__)?, S::__module__)?;
    if p::eq_str(&module_name, "_pydatetime")? {
        return Ok(__k(1));
    } else {
        return Ok(module_name.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_class_module__v(a: &mut [Val]) -> R {
    _get_class_module(std::mem::take(&mut a[0]))
}
static _get_class_module__D: p::FnDef = p::FnDef {
    name: "_get_class_module",
    qualname: "_get_class_module",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _get_class_module__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&_get_class_module__D, _get_class_module__v, vec![]))
}
pub fn _is_leap(mut year: Val) -> R {
    return Ok({
        let t5_ = p::eq_v(&p::modulo(&year, 4i64)?, 0i64)?;
        if p::truthy(&t5_)? {
            {
                let t4_ = p::ne_v(&p::modulo(&year, 100i64)?, 0i64)?;
                if !p::truthy(&t4_)? { p::eq_v(&p::modulo(&year, 400i64)?, 0i64)? } else { t4_ }
            }
        } else {
            t5_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_leap__v(a: &mut [Val]) -> R {
    _is_leap(std::mem::take(&mut a[0]))
}
static _is_leap__D: p::FnDef =
    p::FnDef { name: "_is_leap", qualname: "_is_leap", module: __NAME, params: &[(S::year, p::Kind::Normal)] };
pub fn _is_leap__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_is_leap__D, _is_leap__v, vec![]))
}
pub fn _days_before_year(mut year: Val) -> R {
    let mut y = Val::Unbound;
    y = p::sub(&year, 1i64)?;
    return Ok(p::add(
        &p::sub(&p::add(&p::mul(&y, 365i64)?, &p::floordiv(&y, 4i64)?)?, &p::floordiv(&y, 100i64)?)?,
        &p::floordiv(&y, 400i64)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _days_before_year__v(a: &mut [Val]) -> R {
    _days_before_year(std::mem::take(&mut a[0]))
}
static _days_before_year__D: p::FnDef = p::FnDef {
    name: "_days_before_year",
    qualname: "_days_before_year",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal)],
};
pub fn _days_before_year__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&_days_before_year__D, _days_before_year__v, vec![]))
}
pub fn _days_in_month(mut year: Val, mut month: Val) -> R {
    if !({
        let t6_ = 1i64;
        let t7_ = month.clone();
        if !p::le(t6_, &t7_)? { false } else { p::le(&t7_, 12i64)? }
    }) {
        return Err(p::raised(
            p::construct(T::AssertionError, Args::from([month.clone()])).unwrap_or_else(|e| e.val()),
        ));
    }
    if (p::eq(&month, 2i64)? && p::truthy(&_is_leap(year.clone())?)?) {
        return Ok(Val::Int(29i64));
    }
    return Ok(p::getitem(&__g(4)?, &month)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _days_in_month__v(a: &mut [Val]) -> R {
    _days_in_month(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _days_in_month__D: p::FnDef = p::FnDef {
    name: "_days_in_month",
    qualname: "_days_in_month",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal), (S::month, p::Kind::Normal)],
};
pub fn _days_in_month__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&_days_in_month__D, _days_in_month__v, vec![]))
}
pub fn _days_before_month(mut year: Val, mut month: Val) -> R {
    if !({
        let t8_ = 1i64;
        let t9_ = month.clone();
        if !p::le(t8_, &t9_)? { false } else { p::le(&t9_, 12i64)? }
    }) {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(2)])).unwrap_or_else(|e| e.val())));
    }
    return Ok(p::add(&p::getitem(&__g(5)?, &month)?, &{
        let t10_ = p::gt_v(&month, 2i64)?;
        if p::truthy(&t10_)? { _is_leap(year.clone())? } else { t10_ }
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _days_before_month__v(a: &mut [Val]) -> R {
    _days_before_month(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _days_before_month__D: p::FnDef = p::FnDef {
    name: "_days_before_month",
    qualname: "_days_before_month",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal), (S::month, p::Kind::Normal)],
};
pub fn _days_before_month__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_days_before_month__D, _days_before_month__v, vec![]))
}
pub fn _ymd2ord(mut year: Val, mut month: Val, mut day: Val) -> R {
    let mut dim = Val::Unbound;
    if !({
        let t11_ = 1i64;
        let t12_ = month.clone();
        if !p::le(t11_, &t12_)? { false } else { p::le(&t12_, 12i64)? }
    }) {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(2)])).unwrap_or_else(|e| e.val())));
    }
    dim = _days_in_month(year.clone(), month.clone())?;
    if !({
        let t13_ = 1i64;
        let t14_ = day.clone();
        if !p::le(t13_, &t14_)? { false } else { p::le(&t14_, &dim)? }
    }) {
        return Err(p::raised(
            p::construct(T::AssertionError, Args::from([p::modulo(&__k(3), &dim)?])).unwrap_or_else(|e| e.val()),
        ));
    }
    return Ok(p::add(
        &p::add(&_days_before_year(year.clone())?, &_days_before_month(year.clone(), month.clone())?)?,
        &day,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ymd2ord__v(a: &mut [Val]) -> R {
    _ymd2ord(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ymd2ord__D: p::FnDef = p::FnDef {
    name: "_ymd2ord",
    qualname: "_ymd2ord",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal), (S::month, p::Kind::Normal), (S::day, p::Kind::Normal)],
};
pub fn _ymd2ord__f() -> Val {
    p::cached(&__G, 33, || p::Func::plain(&_ymd2ord__D, _ymd2ord__v, vec![]))
}
pub fn _ord2ymd(mut n: Val) -> R {
    let mut n400 = Val::Unbound;
    let mut year = Val::Unbound;
    let mut n100 = Val::Unbound;
    let mut n4 = Val::Unbound;
    let mut n1 = Val::Unbound;
    let mut leapyear = Val::Unbound;
    let mut month = Val::Unbound;
    let mut preceding = Val::Unbound;
    p::augment(p::Op::Sub, Val::Int(1i64), &mut n)?;
    let t15_ = p::call(&__k(4), Args::from([n.clone(), __g(8)?]))?;
    let [t16_, t17_] = p::unpack::<2>(&t15_)?;
    n400 = t16_;
    n = t17_;
    year = p::add(&p::mul(&n400, 400i64)?, 1i64)?;
    let t18_ = p::call(&__k(4), Args::from([n.clone(), __g(9)?]))?;
    let [t19_, t20_] = p::unpack::<2>(&t18_)?;
    n100 = t19_;
    n = t20_;
    let t21_ = p::call(&__k(4), Args::from([n.clone(), __g(10)?]))?;
    let [t22_, t23_] = p::unpack::<2>(&t21_)?;
    n4 = t22_;
    n = t23_;
    let t24_ = p::call(&__k(4), Args::from([n.clone(), Val::Int(365i64)]))?;
    let [t25_, t26_] = p::unpack::<2>(&t24_)?;
    n1 = t25_;
    n = t26_;
    p::augment(p::Op::Add, p::add(&p::add(&p::mul(&n100, 100i64)?, &p::mul(&n4, 4i64)?)?, &n1)?, &mut year)?;
    if (p::eq(&n1, 4i64)? || p::eq(&n100, 4i64)?) {
        if !p::eq(&n, 0i64)? {
            return Err(p::exc(T::AssertionError, ""));
        }
        return Ok(Val::tuple([p::sub(&year, 1i64)?, Val::Int(12i64), Val::Int(31i64)]));
    }
    leapyear = {
        let t28_ = p::eq_v(&n1, 3i64)?;
        if p::truthy(&t28_)? {
            {
                let t27_ = p::ne_v(&n4, 24i64)?;
                if !p::truthy(&t27_)? { p::eq_v(&n100, 3i64)? } else { t27_ }
            }
        } else {
            t28_
        }
    };
    if !p::eq(&leapyear, &_is_leap(year.clone())?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    month = p::shr(&p::add(&n, 50i64)?, 5i64)?;
    preceding = p::add(&p::getitem(&__g(5)?, &month)?, &{
        let t29_ = p::gt_v(&month, 2i64)?;
        if p::truthy(&t29_)? { leapyear.clone() } else { t29_ }
    })?;
    if p::gt(&preceding, &n)? {
        p::augment(p::Op::Sub, Val::Int(1i64), &mut month)?;
        p::augment(
            p::Op::Sub,
            p::add(&p::getitem(&__g(4)?, &month)?, &{
                let t30_ = p::eq_v(&month, 2i64)?;
                if p::truthy(&t30_)? { leapyear.clone() } else { t30_ }
            })?,
            &mut preceding,
        )?;
    }
    p::augment(p::Op::Sub, preceding.clone(), &mut n)?;
    if !({
        let t31_ = 0i64;
        let t32_ = n.clone();
        if !p::le(t31_, &t32_)? { false } else { p::lt(&t32_, &_days_in_month(year.clone(), month.clone())?)? }
    }) {
        return Err(p::exc(T::AssertionError, ""));
    }
    return Ok(Val::tuple([year.clone(), month.clone(), p::add(&n, 1i64)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ord2ymd__v(a: &mut [Val]) -> R {
    _ord2ymd(std::mem::take(&mut a[0]))
}
static _ord2ymd__D: p::FnDef =
    p::FnDef { name: "_ord2ymd", qualname: "_ord2ymd", module: __NAME, params: &[(S::n, p::Kind::Normal)] };
pub fn _ord2ymd__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&_ord2ymd__D, _ord2ymd__v, vec![]))
}
pub fn _build_struct_time(
    mut y: Val,
    mut m: Val,
    mut d: Val,
    mut hh: Val,
    mut mm: Val,
    mut ss: Val,
    mut dstflag: Val,
) -> R {
    let mut wday = Val::Unbound;
    let mut dnum = Val::Unbound;
    wday = p::modulo(&p::add(&_ymd2ord(y.clone(), m.clone(), d.clone())?, 6i64)?, 7i64)?;
    dnum = p::add(&_days_before_month(y.clone(), m.clone())?, &d)?;
    return Ok(p::call(
        &__k(24),
        Args::from([Val::tuple([
            y.clone(),
            m.clone(),
            d.clone(),
            hh.clone(),
            mm.clone(),
            ss.clone(),
            wday.clone(),
            dnum.clone(),
            dstflag.clone(),
        ])]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _build_struct_time__v(a: &mut [Val]) -> R {
    _build_struct_time(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static _build_struct_time__D: p::FnDef = p::FnDef {
    name: "_build_struct_time",
    qualname: "_build_struct_time",
    module: __NAME,
    params: &[
        (S::y, p::Kind::Normal),
        (S::m, p::Kind::Normal),
        (S::d, p::Kind::Normal),
        (S::hh, p::Kind::Normal),
        (S::mm, p::Kind::Normal),
        (S::ss, p::Kind::Normal),
        (S::dstflag, p::Kind::Normal),
    ],
};
pub fn _build_struct_time__f() -> Val {
    p::cached(&__G, 35, || p::Func::plain(&_build_struct_time__D, _build_struct_time__v, vec![]))
}
pub fn _format_time(mut hh: Val, mut mm: Val, mut ss: Val, mut us: Val, mut timespec: Val) -> R {
    let mut specs = Val::Unbound;
    let mut fmt = Val::Unbound;
    specs = {
        let mut d33_ = p::Dict::with_capacity(5);
        d33_.insert(__k(25), __k(26))?;
        d33_.insert(__k(27), __k(28))?;
        d33_.insert(__k(29), __k(30))?;
        d33_.insert(__k(31), __k(32))?;
        d33_.insert(__k(33), __k(34))?;
        Val::dict(d33_)
    };
    if p::eq_str(&timespec, "auto")? {
        timespec = (if p::truthy(&us)? { __k(33) } else { __k(29) });
    } else {
        if p::eq_str(&timespec, "milliseconds")? {
            p::augment(p::Op::FloorDiv, Val::Int(1000i64), &mut us)?;
        }
    }
    let r35_: R<()> = 'try34_: {
        fmt = p::t!('try34_, p::getitem(&specs, &timespec));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r35_ {
        Ok(()) => {
            return Ok(p::call_method(&fmt, S::format, Args::from([hh.clone(), mm.clone(), ss.clone(), us.clone()]))?);
        }
        Err(e36_) => {
            if e36_.is(T::KeyError) {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(35)]))?).during(&e36_);
                    return Err(e);
                }
            } else {
                return Err(e36_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_time__v(a: &mut [Val]) -> R {
    _format_time(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _format_time__D: p::FnDef = p::FnDef {
    name: "_format_time",
    qualname: "_format_time",
    module: __NAME,
    params: &[
        (S::hh, p::Kind::Normal),
        (S::mm, p::Kind::Normal),
        (S::ss, p::Kind::Normal),
        (S::us, p::Kind::Normal),
        (S::timespec, p::Kind::Normal),
    ],
};
pub fn _format_time__f() -> Val {
    p::cached(&__G, 36, || {
        p::Func::plain(
            &_format_time__D,
            _format_time__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::str("auto")],
        )
    })
}
pub fn _format_offset(mut off: Val, mut sep: Val) -> R {
    let mut s = Val::Unbound;
    let mut sign = Val::Unbound;
    let mut hh = Val::Unbound;
    let mut mm = Val::Unbound;
    let mut ss = Val::Unbound;
    s = __k(36);
    if !off.is_none() {
        if p::lt(&p::attr(&off, S::days)?, 0i64)? {
            sign = __k(37);
            off = p::neg(&off)?;
        } else {
            sign = __k(38);
        }
        let t37_ = p::call(
            &__k(4),
            Args::from([off.clone(), p::call(&__g(14)?, Args::default().with(S::hours, Val::Int(1i64)))?]),
        )?;
        let [t38_, t39_] = p::unpack::<2>(&t37_)?;
        hh = t38_;
        mm = t39_;
        let t40_ = p::call(
            &__k(4),
            Args::from([mm.clone(), p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?]),
        )?;
        let [t41_, t42_] = p::unpack::<2>(&t40_)?;
        mm = t41_;
        ss = t42_;
        p::augment(
            p::Op::Add,
            p::modulo(&__k(39), &Val::tuple([sign.clone(), hh.clone(), sep.clone(), mm.clone()]))?,
            &mut s,
        )?;
        if (p::truthy(&ss)? || p::truthy(&p::attr(&ss, S::microseconds)?)?) {
            p::augment(
                p::Op::Add,
                p::modulo(&__k(40), &Val::tuple([sep.clone(), p::attr(&ss, S::seconds)?]))?,
                &mut s,
            )?;
            if p::truthy(&p::attr(&ss, S::microseconds)?)? {
                p::augment(p::Op::Add, p::modulo(&__k(41), &p::attr(&ss, S::microseconds)?)?, &mut s)?;
            }
        }
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_offset__v(a: &mut [Val]) -> R {
    _format_offset(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _format_offset__D: p::FnDef = p::FnDef {
    name: "_format_offset",
    qualname: "_format_offset",
    module: __NAME,
    params: &[(S::off, p::Kind::Normal), (S::sep, p::Kind::Normal)],
};
pub fn _format_offset__f() -> Val {
    p::cached(&__G, 37, || p::Func::plain(&_format_offset__D, _format_offset__v, vec![Val::Unbound, Val::str(":")]))
}
pub fn _wrap_strftime(mut object: Val, mut format: Val, mut timetuple: Val) -> R {
    let mut freplace = Val::Unbound;
    let mut zreplace = Val::Unbound;
    let mut colonzreplace = Val::Unbound;
    let mut Zreplace = Val::Unbound;
    let mut newformat = Val::Unbound;
    let mut push = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut ch = Val::Unbound;
    let mut ch2 = Val::Unbound;
    let mut s = Val::Unbound;
    freplace = Val::None;
    zreplace = Val::None;
    colonzreplace = Val::None;
    Zreplace = Val::None;
    newformat = Val::list(vec![]);
    push = p::attr(&newformat, S::append)?;
    let t43_ = Val::Int(0i64);
    let t44_ = Val::Int(p::len(&format)?);
    i = t43_;
    n = t44_;
    'l45_: while p::lt(&i, &n)? {
        ch = p::getitem(&format, &i)?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        if p::eq_str(&ch, "%")? {
            if p::lt(&i, &n)? {
                ch = p::getitem(&format, &i)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                if p::eq_str(&ch, "f")? {
                    if freplace.is_none() {
                        freplace = p::modulo(&__k(42), &p::attr_or(&object, S::microsecond, Val::Int(0i64))?)?;
                    }
                    p::call_method(&newformat, S::append, Args::from([freplace.clone()]))?;
                } else {
                    if p::eq_str(&ch, "z")? {
                        if zreplace.is_none() {
                            if p::has_attr(&object, S::utcoffset)? {
                                zreplace =
                                    _format_offset(p::call_method(&object, S::utcoffset, Args::default())?, __k(36))?;
                            } else {
                                zreplace = __k(36);
                            }
                        }
                        if !!p::contains(&zreplace, &__k(43))? {
                            return Err(p::exc(T::AssertionError, ""));
                        }
                        p::call_method(&newformat, S::append, Args::from([zreplace.clone()]))?;
                    } else {
                        if p::eq_str(&ch, ":")? {
                            if p::lt(&i, &n)? {
                                ch2 = p::getitem(&format, &i)?;
                                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                                if p::eq_str(&ch2, "z")? {
                                    if colonzreplace.is_none() {
                                        if p::has_attr(&object, S::utcoffset)? {
                                            colonzreplace = _format_offset(
                                                p::call_method(&object, S::utcoffset, Args::default())?,
                                                __k(44),
                                            )?;
                                        } else {
                                            colonzreplace = __k(36);
                                        }
                                    }
                                    if !!p::contains(&colonzreplace, &__k(43))? {
                                        return Err(p::exc(T::AssertionError, ""));
                                    }
                                    p::call_method(&newformat, S::append, Args::from([colonzreplace.clone()]))?;
                                } else {
                                    p::call(&push, Args::from([__k(43)]))?;
                                    p::call(&push, Args::from([ch.clone()]))?;
                                    p::call(&push, Args::from([ch2.clone()]))?;
                                }
                            }
                        } else {
                            if p::eq_str(&ch, "Z")? {
                                if Zreplace.is_none() {
                                    Zreplace = __k(36);
                                    if p::has_attr(&object, S::tzname)? {
                                        s = p::call_method(&object, S::tzname, Args::default())?;
                                        if !s.is_none() {
                                            Zreplace = p::call_method(&s, S::replace, Args::from([__k(43), __k(45)]))?;
                                        }
                                    }
                                }
                                p::call_method(&newformat, S::append, Args::from([Zreplace.clone()]))?;
                            } else {
                                p::call(&push, Args::from([__k(43)]))?;
                                p::call(&push, Args::from([ch.clone()]))?;
                            }
                        }
                    }
                }
            } else {
                p::call(&push, Args::from([__k(43)]))?;
            }
        } else {
            p::call(&push, Args::from([ch.clone()]))?;
        }
    }
    newformat = p::strs::join("", &newformat)?;
    return Ok(p::time::strftime(Args::from([newformat.clone(), timetuple.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _wrap_strftime__v(a: &mut [Val]) -> R {
    _wrap_strftime(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _wrap_strftime__D: p::FnDef = p::FnDef {
    name: "_wrap_strftime",
    qualname: "_wrap_strftime",
    module: __NAME,
    params: &[(S::object, p::Kind::Normal), (S::format, p::Kind::Normal), (S::timetuple, p::Kind::Normal)],
};
pub fn _wrap_strftime__f() -> Val {
    p::cached(&__G, 38, || p::Func::plain(&_wrap_strftime__D, _wrap_strftime__v, vec![]))
}
pub fn _is_ascii_digit(mut c: Val) -> R {
    return Ok(Val::Bool(p::contains(&__k(46), &c)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_ascii_digit__v(a: &mut [Val]) -> R {
    _is_ascii_digit(std::mem::take(&mut a[0]))
}
static _is_ascii_digit__D: p::FnDef = p::FnDef {
    name: "_is_ascii_digit",
    qualname: "_is_ascii_digit",
    module: __NAME,
    params: &[(S::c, p::Kind::Normal)],
};
pub fn _is_ascii_digit__f() -> Val {
    p::cached(&__G, 39, || p::Func::plain(&_is_ascii_digit__D, _is_ascii_digit__v, vec![]))
}
pub fn _find_isoformat_datetime_separator(mut dtstr: Val) -> R {
    let mut len_dtstr = Val::Unbound;
    let mut date_separator = Val::Unbound;
    let mut week_indicator = Val::Unbound;
    let mut idx = Val::Unbound;
    len_dtstr = Val::Int(p::len(&dtstr)?);
    if p::eq(&len_dtstr, 7i64)? {
        return Ok(Val::Int(7i64));
    }
    if !p::gt(&len_dtstr, 7i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    date_separator = __k(37);
    week_indicator = __k(47);
    if p::eq(&p::at(&dtstr, 4i64)?, &date_separator)? {
        if p::eq(&p::at(&dtstr, 5i64)?, &week_indicator)? {
            if p::lt(&len_dtstr, 8i64)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(48)]))?);
                    return Err(e);
                }
            }
            if (p::gt(&len_dtstr, 8i64)? && p::eq(&p::at(&dtstr, 8i64)?, &date_separator)?) {
                if p::eq(&len_dtstr, 9i64)? {
                    {
                        let e = p::raised(p::construct(T::ValueError, Args::from([__k(48)]))?);
                        return Err(e);
                    }
                }
                if (p::gt(&len_dtstr, 10i64)? && p::truthy(&_is_ascii_digit(p::at(&dtstr, 10i64)?)?)?) {
                    return Ok(Val::Int(8i64));
                }
                return Ok(Val::Int(10i64));
            } else {
                return Ok(Val::Int(8i64));
            }
        } else {
            return Ok(Val::Int(10i64));
        }
    } else {
        if p::eq(&p::at(&dtstr, 4i64)?, &week_indicator)? {
            idx = Val::Int(7i64);
            'l46_: while p::lt(&idx, &len_dtstr)? {
                if !p::truthy(&_is_ascii_digit(p::getitem(&dtstr, &idx)?)?)? {
                    break 'l46_;
                }
                p::augment(p::Op::Add, Val::Int(1i64), &mut idx)?;
            }
            if p::lt(&idx, 9i64)? {
                return Ok(idx.clone());
            }
            if p::eq(&p::modulo(&idx, 2i64)?, 0i64)? {
                return Ok(Val::Int(7i64));
            } else {
                return Ok(Val::Int(8i64));
            }
        } else {
            return Ok(Val::Int(8i64));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _find_isoformat_datetime_separator__v(a: &mut [Val]) -> R {
    _find_isoformat_datetime_separator(std::mem::take(&mut a[0]))
}
static _find_isoformat_datetime_separator__D: p::FnDef = p::FnDef {
    name: "_find_isoformat_datetime_separator",
    qualname: "_find_isoformat_datetime_separator",
    module: __NAME,
    params: &[(S::dtstr, p::Kind::Normal)],
};
pub fn _find_isoformat_datetime_separator__f() -> Val {
    p::cached(&__G, 40, || {
        p::Func::plain(&_find_isoformat_datetime_separator__D, _find_isoformat_datetime_separator__v, vec![])
    })
}
pub fn _parse_isoformat_date(mut dtstr: Val) -> R {
    let mut year = Val::Unbound;
    let mut has_sep = Val::Unbound;
    let mut pos = Val::Unbound;
    let mut weekno = Val::Unbound;
    let mut dayno = Val::Unbound;
    let mut month = Val::Unbound;
    let mut day = Val::Unbound;
    if !p::contains(&__k(49), &Val::Int(p::len(&dtstr)?))? {
        return Err(p::exc(T::AssertionError, ""));
    }
    year = p::builtins::to_int(&p::slice(&dtstr, &Val::Int(0i64), &Val::Int(4i64), &Val::None)?)?;
    has_sep = p::eq_v(&p::at(&dtstr, 4i64)?, &__k(37))?;
    pos = p::add(4i64, &has_sep)?;
    if p::eq_str(&p::slice(&dtstr, &pos, &p::add(&pos, 1i64)?, &Val::None)?, "W")? {
        p::augment(p::Op::Add, Val::Int(1i64), &mut pos)?;
        weekno = p::builtins::to_int(&p::slice(&dtstr, &pos, &p::add(&pos, 2i64)?, &Val::None)?)?;
        p::augment(p::Op::Add, Val::Int(2i64), &mut pos)?;
        dayno = Val::Int(1i64);
        if p::gt(p::len(&dtstr)?, &pos)? {
            if p::ne(&p::eq_v(&p::slice(&dtstr, &pos, &p::add(&pos, 1i64)?, &Val::None)?, &__k(37))?, &has_sep)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(50)]))?);
                    return Err(e);
                }
            }
            p::augment(p::Op::Add, has_sep.clone(), &mut pos)?;
            dayno = p::builtins::to_int(&p::slice(&dtstr, &pos, &p::add(&pos, 1i64)?, &Val::None)?)?;
        }
        return Ok(Val::list(p::to_vec(&_isoweek_to_gregorian(year.clone(), weekno.clone(), dayno.clone())?)?));
    } else {
        month = p::builtins::to_int(&p::slice(&dtstr, &pos, &p::add(&pos, 2i64)?, &Val::None)?)?;
        p::augment(p::Op::Add, Val::Int(2i64), &mut pos)?;
        if p::ne(&p::eq_v(&p::slice(&dtstr, &pos, &p::add(&pos, 1i64)?, &Val::None)?, &__k(37))?, &has_sep)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(50)]))?);
                return Err(e);
            }
        }
        p::augment(p::Op::Add, has_sep.clone(), &mut pos)?;
        day = p::builtins::to_int(&p::slice(&dtstr, &pos, &p::add(&pos, 2i64)?, &Val::None)?)?;
        return Ok(Val::list(vec![year.clone(), month.clone(), day.clone()]));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parse_isoformat_date__v(a: &mut [Val]) -> R {
    _parse_isoformat_date(std::mem::take(&mut a[0]))
}
static _parse_isoformat_date__D: p::FnDef = p::FnDef {
    name: "_parse_isoformat_date",
    qualname: "_parse_isoformat_date",
    module: __NAME,
    params: &[(S::dtstr, p::Kind::Normal)],
};
pub fn _parse_isoformat_date__f() -> Val {
    p::cached(&__G, 41, || p::Func::plain(&_parse_isoformat_date__D, _parse_isoformat_date__v, vec![]))
}
pub fn _parse_hh_mm_ss_ff(mut tstr: Val) -> R {
    let mut len_str = Val::Unbound;
    let mut time_comps = Val::Unbound;
    let mut pos = Val::Unbound;
    let mut comp = Val::Unbound;
    let mut next_char = Val::Unbound;
    let mut has_sep = Val::Unbound;
    let mut len_remainder = Val::Unbound;
    let mut to_parse = Val::Unbound;
    len_str = Val::Int(p::len(&tstr)?);
    time_comps = Val::list(vec![Val::Int(0i64), Val::Int(0i64), Val::Int(0i64), Val::Int(0i64)]);
    pos = Val::Int(0i64);
    let mut it47_ = p::range_iter(&[Val::Int(0i64), Val::Int(3i64)])?;
    'l49_: while let Some(t48_) = it47_.next()? {
        comp = t48_;
        if p::lt(&p::sub(&len_str, &pos)?, 2i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(51)]))?);
                return Err(e);
            }
        }
        let t50_ = p::builtins::to_int(&p::slice(&tstr, &pos, &p::add(&pos, 2i64)?, &Val::None)?)?;
        p::setitem(&time_comps, &comp, t50_)?;
        p::augment(p::Op::Add, Val::Int(2i64), &mut pos)?;
        next_char = p::slice(&tstr, &pos, &p::add(&pos, 1i64)?, &Val::None)?;
        if p::eq(&comp, 0i64)? {
            has_sep = p::eq_v(&next_char, &__k(44))?;
        }
        if (!p::truthy(&next_char)? || p::ge(&comp, 2i64)?) {
            break 'l49_;
        }
        if (p::truthy(&(*p::bound(&has_sep, "has_sep")?))? && !p::eq_str(&next_char, ":")?) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(52), &next_char)?]))?);
                return Err(e);
            }
        }
        p::augment(p::Op::Add, (*p::bound(&has_sep, "has_sep")?).clone(), &mut pos)?;
    }
    if p::lt(&pos, &len_str)? {
        if !p::contains(&__k(53), &p::getitem(&tstr, &pos)?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(54)]))?);
                return Err(e);
            }
        } else {
            p::augment(p::Op::Add, Val::Int(1i64), &mut pos)?;
            if !p::builtins::all(&mut p::iter(&p::call(
                &__k(55),
                Args::from([_is_ascii_digit__f(), p::slice(&tstr, &pos, &Val::None, &Val::None)?]),
            )?)?)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(56)]))?);
                    return Err(e);
                }
            }
            len_remainder = p::sub(&len_str, &pos)?;
            if p::ge(&len_remainder, 6i64)? {
                to_parse = Val::Int(6i64);
            } else {
                to_parse = len_remainder.clone();
            }
            let t51_ = p::builtins::to_int(&p::slice(&tstr, &pos, &p::add(&pos, &to_parse)?, &Val::None)?)?;
            p::setitem(&time_comps, &Val::Int(3i64), t51_)?;
            if p::lt(&to_parse, 6i64)? {
                let t52_ = time_comps.clone();
                let t53_ = Val::Int(3i64);
                let t54_ = p::getitem(&t52_, &t53_)?;
                let t54_ = p::inplace(p::Op::Mul, &t54_, &p::getitem(&__g(13)?, &p::sub(&to_parse, 1i64)?)?)?;
                p::setitem(&t52_, &t53_, t54_)?;
            }
        }
    }
    return Ok(time_comps.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parse_hh_mm_ss_ff__v(a: &mut [Val]) -> R {
    _parse_hh_mm_ss_ff(std::mem::take(&mut a[0]))
}
static _parse_hh_mm_ss_ff__D: p::FnDef = p::FnDef {
    name: "_parse_hh_mm_ss_ff",
    qualname: "_parse_hh_mm_ss_ff",
    module: __NAME,
    params: &[(S::tstr, p::Kind::Normal)],
};
pub fn _parse_hh_mm_ss_ff__f() -> Val {
    p::cached(&__G, 42, || p::Func::plain(&_parse_hh_mm_ss_ff__D, _parse_hh_mm_ss_ff__v, vec![]))
}
pub fn _parse_isoformat_time(mut tstr: Val) -> R {
    let mut len_str = Val::Unbound;
    let mut tz_pos = Val::Unbound;
    let mut timestr = Val::Unbound;
    let mut time_comps = Val::Unbound;
    let mut tzi = Val::Unbound;
    let mut tzstr = Val::Unbound;
    let mut tz_comps = Val::Unbound;
    let mut tzsign = Val::Unbound;
    let mut td = Val::Unbound;
    len_str = Val::Int(p::len(&tstr)?);
    if p::lt(&len_str, 2i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(57)]))?);
            return Err(e);
        }
    }
    tz_pos = {
        let t56_ = p::add(&p::call_method(&tstr, S::find, Args::from([__k(37)]))?, 1i64)?;
        if !p::truthy(&t56_)? {
            {
                let t55_ = p::add(&p::call_method(&tstr, S::find, Args::from([__k(38)]))?, 1i64)?;
                if !p::truthy(&t55_)? {
                    p::add(&p::call_method(&tstr, S::find, Args::from([__k(58)]))?, 1i64)?
                } else {
                    t55_
                }
            }
        } else {
            t56_
        }
    };
    timestr = (if p::gt(&tz_pos, 0i64)? {
        p::slice(&tstr, &Val::None, &p::sub(&tz_pos, 1i64)?, &Val::None)?
    } else {
        tstr.clone()
    });
    time_comps = _parse_hh_mm_ss_ff(timestr.clone())?;
    tzi = Val::None;
    if (p::eq(&tz_pos, &len_str)? && p::eq_str(&p::at(&tstr, (-1i64))?, "Z")?) {
        tzi = p::attr(&__g(24)?, S::utc)?;
    } else {
        if p::gt(&tz_pos, 0i64)? {
            tzstr = p::slice(&tstr, &tz_pos, &Val::None, &Val::None)?;
            if p::contains(&__k(59), &Val::Int(p::len(&tzstr)?))? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(60)]))?);
                    return Err(e);
                }
            }
            tz_comps = _parse_hh_mm_ss_ff(tzstr.clone())?;
            if 'any58_: {
                let mut it59_ = p::iter(&tz_comps)?;
                while let Some(t60_) = it59_.next()? {
                    let mut x = Val::Unbound;
                    x = t60_;
                    if !p::eq(&x, 0i64)? {
                        break 'any58_ false;
                    }
                }
                true
            } {
                tzi = p::attr(&__g(24)?, S::utc)?;
            } else {
                tzsign = Val::Int(
                    (if p::eq_str(&p::getitem(&tstr, &p::sub(&tz_pos, 1i64)?)?, "-")? { (-1i64) } else { 1i64 }),
                );
                td = p::call(
                    &__g(14)?,
                    Args::default()
                        .with(S::hours, p::at(&tz_comps, 0i64)?)
                        .with(S::minutes, p::at(&tz_comps, 1i64)?)
                        .with(S::seconds, p::at(&tz_comps, 2i64)?)
                        .with(S::microseconds, p::at(&tz_comps, 3i64)?),
                )?;
                tzi = p::call(&__g(24)?, Args::from([p::mul(&tzsign, &td)?]))?;
            }
        }
    }
    p::call_method(&time_comps, S::append, Args::from([tzi.clone()]))?;
    return Ok(time_comps.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parse_isoformat_time__v(a: &mut [Val]) -> R {
    _parse_isoformat_time(std::mem::take(&mut a[0]))
}
static _parse_isoformat_time__D: p::FnDef = p::FnDef {
    name: "_parse_isoformat_time",
    qualname: "_parse_isoformat_time",
    module: __NAME,
    params: &[(S::tstr, p::Kind::Normal)],
};
pub fn _parse_isoformat_time__f() -> Val {
    p::cached(&__G, 43, || p::Func::plain(&_parse_isoformat_time__D, _parse_isoformat_time__v, vec![]))
}
pub fn _isoweek_to_gregorian(mut year: Val, mut week: Val, mut day: Val) -> R {
    let mut out_of_range = Val::Unbound;
    let mut first_weekday = Val::Unbound;
    let mut day_offset = Val::Unbound;
    let mut day_1 = Val::Unbound;
    let mut ord_day = Val::Unbound;
    if !({
        let t61_ = __g(1)?;
        let t62_ = year.clone();
        if !p::le(&t61_, &t62_)? { false } else { p::le(&t62_, &__g(2)?)? }
    }) {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s63_ = String::new();
                    s63_.push_str("Year is out of range: ");
                    p::piece(&mut s63_, &year, ' ', "")?;
                    Val::str(s63_)
                }]),
            )?);
            return Err(e);
        }
    }
    if !({
        let t64_ = 0i64;
        let t65_ = week.clone();
        if !p::lt(t64_, &t65_)? { false } else { p::lt(&t65_, 53i64)? }
    }) {
        out_of_range = Val::Bool(true);
        if p::eq(&week, 53i64)? {
            first_weekday = p::modulo(&_ymd2ord(year.clone(), Val::Int(1i64), Val::Int(1i64))?, 7i64)?;
            if (p::eq(&first_weekday, 4i64)? || (p::eq(&first_weekday, 3i64)? && p::truthy(&_is_leap(year.clone())?)?))
            {
                out_of_range = Val::Bool(false);
            }
        }
        if p::truthy(&out_of_range)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([{
                        let mut s66_ = String::new();
                        s66_.push_str("Invalid week: ");
                        p::piece(&mut s66_, &week, ' ', "")?;
                        Val::str(s66_)
                    }]),
                )?);
                return Err(e);
            }
        }
    }
    if !({
        let t67_ = 0i64;
        let t68_ = day.clone();
        if !p::lt(t67_, &t68_)? { false } else { p::lt(&t68_, 8i64)? }
    }) {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s69_ = String::new();
                    s69_.push_str("Invalid weekday: ");
                    p::piece(&mut s69_, &day, ' ', "")?;
                    s69_.push_str(" (range is [1, 7])");
                    Val::str(s69_)
                }]),
            )?);
            return Err(e);
        }
    }
    day_offset = p::add(&p::mul(&p::sub(&week, 1i64)?, 7i64)?, &p::sub(&day, 1i64)?)?;
    day_1 = _isoweek1monday(year.clone())?;
    ord_day = p::add(&day_1, &day_offset)?;
    return Ok(_ord2ymd(ord_day.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _isoweek_to_gregorian__v(a: &mut [Val]) -> R {
    _isoweek_to_gregorian(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _isoweek_to_gregorian__D: p::FnDef = p::FnDef {
    name: "_isoweek_to_gregorian",
    qualname: "_isoweek_to_gregorian",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal), (S::week, p::Kind::Normal), (S::day, p::Kind::Normal)],
};
pub fn _isoweek_to_gregorian__f() -> Val {
    p::cached(&__G, 44, || p::Func::plain(&_isoweek_to_gregorian__D, _isoweek_to_gregorian__v, vec![]))
}
pub fn _check_tzname(mut name: Val) -> R {
    if (!name.is_none() && !p::is_a(&name, T::Str)) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(61), &Val::Class(p::class_of(&name)))?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_tzname__v(a: &mut [Val]) -> R {
    _check_tzname(std::mem::take(&mut a[0]))
}
static _check_tzname__D: p::FnDef = p::FnDef {
    name: "_check_tzname",
    qualname: "_check_tzname",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal)],
};
pub fn _check_tzname__f() -> Val {
    p::cached(&__G, 45, || p::Func::plain(&_check_tzname__D, _check_tzname__v, vec![]))
}
pub fn _check_utc_offset(mut name: Val, mut offset: Val) -> R {
    if !p::contains(&__k(62), &name)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if offset.is_none() {
        return Ok(Val::None);
    }
    if !p::isinstance(&offset, &__g(14)?)? {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(63), &Val::tuple([name.clone(), Val::Class(p::class_of(&offset))]))?]),
            )?);
            return Err(e);
        }
    }
    if !({
        let t70_ = p::neg(&p::call(&__g(14)?, Args::from([Val::Int(1i64)]))?)?;
        let t71_ = offset.clone();
        if !p::lt(&t70_, &t71_)? { false } else { p::lt(&t71_, &p::call(&__g(14)?, Args::from([Val::Int(1i64)]))?)? }
    }) {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(64), &Val::tuple([name.clone(), offset.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_utc_offset__v(a: &mut [Val]) -> R {
    _check_utc_offset(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _check_utc_offset__D: p::FnDef = p::FnDef {
    name: "_check_utc_offset",
    qualname: "_check_utc_offset",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal), (S::offset, p::Kind::Normal)],
};
pub fn _check_utc_offset__f() -> Val {
    p::cached(&__G, 46, || p::Func::plain(&_check_utc_offset__D, _check_utc_offset__v, vec![]))
}
pub fn _check_date_fields(mut year: Val, mut month: Val, mut day: Val) -> R {
    let mut dim = Val::Unbound;
    year = p::functools::operator::index(Args::from([year.clone()]))?;
    month = p::functools::operator::index(Args::from([month.clone()]))?;
    day = p::functools::operator::index(Args::from([day.clone()]))?;
    if !({
        let t72_ = __g(1)?;
        let t73_ = year.clone();
        if !p::le(&t72_, &t73_)? { false } else { p::le(&t73_, &__g(2)?)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(65), &year)?]))?);
            return Err(e);
        }
    }
    if !({
        let t74_ = 1i64;
        let t75_ = month.clone();
        if !p::le(t74_, &t75_)? { false } else { p::le(&t75_, 12i64)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(2)]))?);
            return Err(e);
        }
    }
    dim = _days_in_month(year.clone(), month.clone())?;
    if !({
        let t76_ = 1i64;
        let t77_ = day.clone();
        if !p::le(t76_, &t77_)? { false } else { p::le(&t77_, &dim)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(66)]))?);
            return Err(e);
        }
    }
    return Ok(Val::tuple([year.clone(), month.clone(), day.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_date_fields__v(a: &mut [Val]) -> R {
    _check_date_fields(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _check_date_fields__D: p::FnDef = p::FnDef {
    name: "_check_date_fields",
    qualname: "_check_date_fields",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal), (S::month, p::Kind::Normal), (S::day, p::Kind::Normal)],
};
pub fn _check_date_fields__f() -> Val {
    p::cached(&__G, 47, || p::Func::plain(&_check_date_fields__D, _check_date_fields__v, vec![]))
}
pub fn _check_time_fields(mut hour: Val, mut minute: Val, mut second: Val, mut microsecond: Val, mut fold: Val) -> R {
    hour = p::functools::operator::index(Args::from([hour.clone()]))?;
    minute = p::functools::operator::index(Args::from([minute.clone()]))?;
    second = p::functools::operator::index(Args::from([second.clone()]))?;
    microsecond = p::functools::operator::index(Args::from([microsecond.clone()]))?;
    if !({
        let t78_ = 0i64;
        let t79_ = hour.clone();
        if !p::le(t78_, &t79_)? { false } else { p::le(&t79_, 23i64)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(67)]))?);
            return Err(e);
        }
    }
    if !({
        let t80_ = 0i64;
        let t81_ = minute.clone();
        if !p::le(t80_, &t81_)? { false } else { p::le(&t81_, 59i64)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(68)]))?);
            return Err(e);
        }
    }
    if !({
        let t82_ = 0i64;
        let t83_ = second.clone();
        if !p::le(t82_, &t83_)? { false } else { p::le(&t83_, 59i64)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(69)]))?);
            return Err(e);
        }
    }
    if !({
        let t84_ = 0i64;
        let t85_ = microsecond.clone();
        if !p::le(t84_, &t85_)? { false } else { p::le(&t85_, 999999i64)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(70)]))?);
            return Err(e);
        }
    }
    if !p::contains(&__k(71), &fold)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(72)]))?);
            return Err(e);
        }
    }
    return Ok(Val::tuple([hour.clone(), minute.clone(), second.clone(), microsecond.clone(), fold.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_time_fields__v(a: &mut [Val]) -> R {
    _check_time_fields(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _check_time_fields__D: p::FnDef = p::FnDef {
    name: "_check_time_fields",
    qualname: "_check_time_fields",
    module: __NAME,
    params: &[
        (S::hour, p::Kind::Normal),
        (S::minute, p::Kind::Normal),
        (S::second, p::Kind::Normal),
        (S::microsecond, p::Kind::Normal),
        (S::fold, p::Kind::Normal),
    ],
};
pub fn _check_time_fields__f() -> Val {
    p::cached(&__G, 48, || p::Func::plain(&_check_time_fields__D, _check_time_fields__v, vec![]))
}
pub fn _check_tzinfo_arg(mut tz: Val) -> R {
    if (!tz.is_none() && !p::isinstance(&tz, &__g(17)?)?) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(73)]))?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_tzinfo_arg__v(a: &mut [Val]) -> R {
    _check_tzinfo_arg(std::mem::take(&mut a[0]))
}
static _check_tzinfo_arg__D: p::FnDef = p::FnDef {
    name: "_check_tzinfo_arg",
    qualname: "_check_tzinfo_arg",
    module: __NAME,
    params: &[(S::tz, p::Kind::Normal)],
};
pub fn _check_tzinfo_arg__f() -> Val {
    p::cached(&__G, 49, || p::Func::plain(&_check_tzinfo_arg__D, _check_tzinfo_arg__v, vec![]))
}
pub fn _cmperror(mut x: Val, mut y: Val) -> R {
    {
        let e = p::raised(p::construct(
            T::TypeError,
            Args::from([p::modulo(
                &__k(74),
                &Val::tuple([
                    p::attr(&Val::Class(p::class_of(&x)), S::__name__)?,
                    p::attr(&Val::Class(p::class_of(&y)), S::__name__)?,
                ]),
            )?]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _cmperror__v(a: &mut [Val]) -> R {
    _cmperror(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _cmperror__D: p::FnDef = p::FnDef {
    name: "_cmperror",
    qualname: "_cmperror",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal), (S::y, p::Kind::Normal)],
};
pub fn _cmperror__f() -> Val {
    p::cached(&__G, 50, || p::Func::plain(&_cmperror__D, _cmperror__v, vec![]))
}
pub fn _divide_and_round(mut a: Val, mut b: Val) -> R {
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    let mut greater_than_half = Val::Unbound;
    let t86_ = p::call(&__k(4), Args::from([a.clone(), b.clone()]))?;
    let [t87_, t88_] = p::unpack::<2>(&t86_)?;
    q = t87_;
    r = t88_;
    p::augment(p::Op::Mul, Val::Int(2i64), &mut r)?;
    greater_than_half = (if p::gt(&b, 0i64)? { p::gt_v(&r, &b)? } else { p::lt_v(&r, &b)? });
    if (p::truthy(&greater_than_half)? || (p::eq(&r, &b)? && p::eq(&p::modulo(&q, 2i64)?, 1i64)?)) {
        p::augment(p::Op::Add, Val::Int(1i64), &mut q)?;
    }
    return Ok(q.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _divide_and_round__v(a: &mut [Val]) -> R {
    _divide_and_round(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _divide_and_round__D: p::FnDef = p::FnDef {
    name: "_divide_and_round",
    qualname: "_divide_and_round",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn _divide_and_round__f() -> Val {
    p::cached(&__G, 51, || p::Func::plain(&_divide_and_round__D, _divide_and_round__v, vec![]))
}
pub fn timedelta___new___89(
    mut cls: Val,
    mut days: Val,
    mut seconds: Val,
    mut microseconds: Val,
    mut milliseconds: Val,
    mut minutes: Val,
    mut hours: Val,
    mut weeks: Val,
) -> R {
    let mut d = Val::Unbound;
    let mut s = Val::Unbound;
    let mut us = Val::Unbound;
    let mut dayfrac = Val::Unbound;
    let mut daysecondsfrac = Val::Unbound;
    let mut daysecondswhole = Val::Unbound;
    let mut secondsfrac = Val::Unbound;
    let mut usdouble = Val::Unbound;
    let mut self_ = Val::Unbound;
    let t90_ = Val::Int(0i64);
    d = t90_.clone();
    s = t90_.clone();
    us = t90_;
    p::augment(p::Op::Add, p::mul(&weeks, 7i64)?, &mut days)?;
    p::augment(p::Op::Add, p::add(&p::mul(&minutes, 60i64)?, &p::mul(&hours, 3600i64)?)?, &mut seconds)?;
    p::augment(p::Op::Add, p::mul(&milliseconds, 1000i64)?, &mut microseconds)?;
    if p::is_a(&days, T::Float) {
        let t91_ = p::math::modf(Args::from([days.clone()]))?;
        let [t92_, t93_] = p::unpack::<2>(&t91_)?;
        dayfrac = t92_;
        days = t93_;
        let t94_ = p::math::modf(Args::from([p::mul(&dayfrac, 86400.0f64)?]))?;
        let [t95_, t96_] = p::unpack::<2>(&t94_)?;
        daysecondsfrac = t95_;
        daysecondswhole = t96_;
        if !p::eq(&daysecondswhole, &p::builtins::to_int(&daysecondswhole)?)? {
            return Err(p::exc(T::AssertionError, ""));
        }
        s = p::builtins::to_int(&daysecondswhole)?;
        if !p::eq(&days, &p::builtins::to_int(&days)?)? {
            return Err(p::exc(T::AssertionError, ""));
        }
        d = p::builtins::to_int(&days)?;
    } else {
        daysecondsfrac = Val::Float(0.0f64);
        d = days.clone();
    }
    if !p::is_a(&daysecondsfrac, T::Float) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::le(&p::builtins::abs(&daysecondsfrac)?, 1.0f64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::is_a(&d, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::le(&p::builtins::abs(&s)?, 86400i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if p::is_a(&seconds, T::Float) {
        let t97_ = p::math::modf(Args::from([seconds.clone()]))?;
        let [t98_, t99_] = p::unpack::<2>(&t97_)?;
        secondsfrac = t98_;
        seconds = t99_;
        if !p::eq(&seconds, &p::builtins::to_int(&seconds)?)? {
            return Err(p::exc(T::AssertionError, ""));
        }
        seconds = p::builtins::to_int(&seconds)?;
        p::augment(p::Op::Add, daysecondsfrac.clone(), &mut secondsfrac)?;
        if !p::le(&p::builtins::abs(&secondsfrac)?, 2.0f64)? {
            return Err(p::exc(T::AssertionError, ""));
        }
    } else {
        secondsfrac = daysecondsfrac.clone();
    }
    if !p::is_a(&secondsfrac, T::Float) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::le(&p::builtins::abs(&secondsfrac)?, 2.0f64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::is_a(&seconds, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    let t100_ = p::call(&__k(4), Args::from([seconds.clone(), Val::Int(86400i64)]))?;
    let [t101_, t102_] = p::unpack::<2>(&t100_)?;
    days = t101_;
    seconds = t102_;
    p::augment(p::Op::Add, days.clone(), &mut d)?;
    p::augment(p::Op::Add, p::builtins::to_int(&seconds)?, &mut s)?;
    if !p::is_a(&s, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::le(&p::builtins::abs(&s)?, 172800i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    usdouble = p::mul(&secondsfrac, 1000000.0f64)?;
    if !p::lt(&p::builtins::abs(&usdouble)?, 2100000.0f64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if p::is_a(&microseconds, T::Float) {
        microseconds = p::builtins::round(&p::add(&microseconds, &usdouble)?, &Val::Unbound)?;
        let t103_ = p::call(&__k(4), Args::from([microseconds.clone(), Val::Int(1000000i64)]))?;
        let [t104_, t105_] = p::unpack::<2>(&t103_)?;
        seconds = t104_;
        microseconds = t105_;
        let t106_ = p::call(&__k(4), Args::from([seconds.clone(), Val::Int(86400i64)]))?;
        let [t107_, t108_] = p::unpack::<2>(&t106_)?;
        days = t107_;
        seconds = t108_;
        p::augment(p::Op::Add, days.clone(), &mut d)?;
        p::augment(p::Op::Add, seconds.clone(), &mut s)?;
    } else {
        microseconds = p::builtins::to_int(&microseconds)?;
        let t109_ = p::call(&__k(4), Args::from([microseconds.clone(), Val::Int(1000000i64)]))?;
        let [t110_, t111_] = p::unpack::<2>(&t109_)?;
        seconds = t110_;
        microseconds = t111_;
        let t112_ = p::call(&__k(4), Args::from([seconds.clone(), Val::Int(86400i64)]))?;
        let [t113_, t114_] = p::unpack::<2>(&t112_)?;
        days = t113_;
        seconds = t114_;
        p::augment(p::Op::Add, days.clone(), &mut d)?;
        p::augment(p::Op::Add, seconds.clone(), &mut s)?;
        microseconds = p::builtins::round(&p::add(&microseconds, &usdouble)?, &Val::Unbound)?;
    }
    if !p::is_a(&s, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::is_a(&microseconds, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::le(&p::builtins::abs(&s)?, 259200i64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !p::lt(&p::builtins::abs(&microseconds)?, 3100000.0f64)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    let t115_ = p::call(&__k(4), Args::from([microseconds.clone(), Val::Int(1000000i64)]))?;
    let [t116_, t117_] = p::unpack::<2>(&t115_)?;
    seconds = t116_;
    us = t117_;
    p::augment(p::Op::Add, seconds.clone(), &mut s)?;
    let t118_ = p::call(&__k(4), Args::from([s.clone(), Val::Int(86400i64)]))?;
    let [t119_, t120_] = p::unpack::<2>(&t118_)?;
    days = t119_;
    s = t120_;
    p::augment(p::Op::Add, days.clone(), &mut d)?;
    if !p::is_a(&d, T::Int) {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !(p::is_a(&s, T::Int)
        && ({
            let t121_ = 0i64;
            let t122_ = s.clone();
            if !p::le(t121_, &t122_)? { false } else { p::lt(&t122_, 86400i64)? }
        }))
    {
        return Err(p::exc(T::AssertionError, ""));
    }
    if !(p::is_a(&us, T::Int)
        && ({
            let t123_ = 0i64;
            let t124_ = us.clone();
            if !p::le(t123_, &t124_)? { false } else { p::lt(&t124_, 1000000i64)? }
        }))
    {
        return Err(p::exc(T::AssertionError, ""));
    }
    if p::gt(&p::builtins::abs(&d)?, 999999999i64)? {
        {
            let e = p::raised(p::construct(T::OverflowError, Args::from([p::modulo(&__k(76), &d)?]))?);
            return Err(e);
        }
    }
    self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
    let t125_ = d.clone();
    p::set_attr(&self_, S::_days, t125_)?;
    let t126_ = s.clone();
    p::set_attr(&self_, S::_seconds, t126_)?;
    let t127_ = us.clone();
    p::set_attr(&self_, S::_microseconds, t127_)?;
    let t128_ = Val::Int((-1i64));
    p::set_attr(&self_, S::_hashcode, t128_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___new___89__v(a: &mut [Val]) -> R {
    timedelta___new___89(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
    )
}
static timedelta___new___89__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "timedelta.__new__",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::days, p::Kind::Normal),
        (S::seconds, p::Kind::Normal),
        (S::microseconds, p::Kind::Normal),
        (S::milliseconds, p::Kind::Normal),
        (S::minutes, p::Kind::Normal),
        (S::hours, p::Kind::Normal),
        (S::weeks, p::Kind::Normal),
    ],
};
pub fn timedelta___repr___129(mut self_: Val) -> R {
    let mut args = Val::Unbound;
    args = Val::list(vec![]);
    if p::truthy(&p::attr(&self_, S::_days)?)? {
        p::call_method(&args, S::append, Args::from([p::modulo(&__k(78), &p::attr(&self_, S::_days)?)?]))?;
    }
    if p::truthy(&p::attr(&self_, S::_seconds)?)? {
        p::call_method(&args, S::append, Args::from([p::modulo(&__k(79), &p::attr(&self_, S::_seconds)?)?]))?;
    }
    if p::truthy(&p::attr(&self_, S::_microseconds)?)? {
        p::call_method(&args, S::append, Args::from([p::modulo(&__k(80), &p::attr(&self_, S::_microseconds)?)?]))?;
    }
    if !p::truthy(&args)? {
        p::call_method(&args, S::append, Args::from([__k(81)]))?;
    }
    return Ok(p::modulo(
        &__k(82),
        &Val::tuple([
            _get_class_module(self_.clone())?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
            p::strs::join(", ", &args)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___repr___129__v(a: &mut [Val]) -> R {
    timedelta___repr___129(std::mem::take(&mut a[0]))
}
static timedelta___repr___129__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "timedelta.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta___str___plural_137(mut n: Val) -> R {
    return Ok(Val::tuple([n.clone(), {
        let t139_ = {
            let t138_ = p::ne_v(&p::builtins::abs(&n)?, 1i64)?;
            if p::truthy(&t138_)? { __k(84) } else { t138_ }
        };
        if !p::truthy(&t139_)? { __k(36) } else { t139_ }
    }]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___str___plural_137__v(a: &mut [Val]) -> R {
    timedelta___str___plural_137(std::mem::take(&mut a[0]))
}
static timedelta___str___plural_137__D: p::FnDef = p::FnDef {
    name: "plural",
    qualname: "timedelta.__str__.<locals>.plural",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal)],
};
pub fn timedelta___str___130(mut self_: Val) -> R {
    let mut mm = Val::Unbound;
    let mut ss = Val::Unbound;
    let mut hh = Val::Unbound;
    let mut s = Val::Unbound;
    let mut plural = Val::Unbound;
    let t131_ = p::call(&__k(4), Args::from([p::attr(&self_, S::_seconds)?, Val::Int(60i64)]))?;
    let [t132_, t133_] = p::unpack::<2>(&t131_)?;
    mm = t132_;
    ss = t133_;
    let t134_ = p::call(&__k(4), Args::from([mm.clone(), Val::Int(60i64)]))?;
    let [t135_, t136_] = p::unpack::<2>(&t134_)?;
    hh = t135_;
    mm = t136_;
    s = p::modulo(&__k(83), &Val::tuple([hh.clone(), mm.clone(), ss.clone()]))?;
    if p::truthy(&p::attr(&self_, S::_days)?)? {
        plural = p::Func::plain(&timedelta___str___plural_137__D, timedelta___str___plural_137__v, vec![]);
        s = p::add(&p::modulo(&__k(85), &p::call(&plural, Args::from([p::attr(&self_, S::_days)?]))?)?, &s)?;
    }
    if p::truthy(&p::attr(&self_, S::_microseconds)?)? {
        s = p::add(&s, &p::modulo(&__k(41), &p::attr(&self_, S::_microseconds)?)?)?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___str___130__v(a: &mut [Val]) -> R {
    timedelta___str___130(std::mem::take(&mut a[0]))
}
static timedelta___str___130__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "timedelta.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta_total_seconds_140(mut self_: Val) -> R {
    return Ok(p::div(
        &p::add(
            &p::mul(
                &p::add(&p::mul(&p::attr(&self_, S::days)?, 86400i64)?, &p::attr(&self_, S::seconds)?)?,
                1000000i64,
            )?,
            &p::attr(&self_, S::microseconds)?,
        )?,
        1000000i64,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta_total_seconds_140__v(a: &mut [Val]) -> R {
    timedelta_total_seconds_140(std::mem::take(&mut a[0]))
}
static timedelta_total_seconds_140__D: p::FnDef = p::FnDef {
    name: "total_seconds",
    qualname: "timedelta.total_seconds",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta_days_141(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_days)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta_days_141__v(a: &mut [Val]) -> R {
    timedelta_days_141(std::mem::take(&mut a[0]))
}
static timedelta_days_141__D: p::FnDef =
    p::FnDef { name: "days", qualname: "timedelta.days", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta_seconds_142(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_seconds)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta_seconds_142__v(a: &mut [Val]) -> R {
    timedelta_seconds_142(std::mem::take(&mut a[0]))
}
static timedelta_seconds_142__D: p::FnDef =
    p::FnDef { name: "seconds", qualname: "timedelta.seconds", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta_microseconds_143(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_microseconds)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta_microseconds_143__v(a: &mut [Val]) -> R {
    timedelta_microseconds_143(std::mem::take(&mut a[0]))
}
static timedelta_microseconds_143__D: p::FnDef = p::FnDef {
    name: "microseconds",
    qualname: "timedelta.microseconds",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta___add___144(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::call(
            &__g(14)?,
            Args::from([
                p::add(&p::attr(&self_, S::_days)?, &p::attr(&other, S::_days)?)?,
                p::add(&p::attr(&self_, S::_seconds)?, &p::attr(&other, S::_seconds)?)?,
                p::add(&p::attr(&self_, S::_microseconds)?, &p::attr(&other, S::_microseconds)?)?,
            ]),
        )?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___add___144__v(a: &mut [Val]) -> R {
    timedelta___add___144(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___add___144__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "timedelta.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___sub___145(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::call(
            &__g(14)?,
            Args::from([
                p::sub(&p::attr(&self_, S::_days)?, &p::attr(&other, S::_days)?)?,
                p::sub(&p::attr(&self_, S::_seconds)?, &p::attr(&other, S::_seconds)?)?,
                p::sub(&p::attr(&self_, S::_microseconds)?, &p::attr(&other, S::_microseconds)?)?,
            ]),
        )?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___sub___145__v(a: &mut [Val]) -> R {
    timedelta___sub___145(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___sub___145__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "timedelta.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___rsub___146(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::add(&p::neg(&self_)?, &other)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___rsub___146__v(a: &mut [Val]) -> R {
    timedelta___rsub___146(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___rsub___146__D: p::FnDef = p::FnDef {
    name: "__rsub__",
    qualname: "timedelta.__rsub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___neg___147(mut self_: Val) -> R {
    return Ok(p::call(
        &__g(14)?,
        Args::from([
            p::neg(&p::attr(&self_, S::_days)?)?,
            p::neg(&p::attr(&self_, S::_seconds)?)?,
            p::neg(&p::attr(&self_, S::_microseconds)?)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___neg___147__v(a: &mut [Val]) -> R {
    timedelta___neg___147(std::mem::take(&mut a[0]))
}
static timedelta___neg___147__D: p::FnDef =
    p::FnDef { name: "__neg__", qualname: "timedelta.__neg__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta___pos___148(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___pos___148__v(a: &mut [Val]) -> R {
    timedelta___pos___148(std::mem::take(&mut a[0]))
}
static timedelta___pos___148__D: p::FnDef =
    p::FnDef { name: "__pos__", qualname: "timedelta.__pos__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta___abs___149(mut self_: Val) -> R {
    if p::lt(&p::attr(&self_, S::_days)?, 0i64)? {
        return Ok(p::neg(&self_)?);
    } else {
        return Ok(self_.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___abs___149__v(a: &mut [Val]) -> R {
    timedelta___abs___149(std::mem::take(&mut a[0]))
}
static timedelta___abs___149__D: p::FnDef =
    p::FnDef { name: "__abs__", qualname: "timedelta.__abs__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timedelta___mul___150(mut self_: Val, mut other: Val) -> R {
    let mut usec = Val::Unbound;
    let mut a = Val::Unbound;
    let mut b = Val::Unbound;
    if p::is_a(&other, T::Int) {
        return Ok(p::call(
            &__g(14)?,
            Args::from([
                p::mul(&p::attr(&self_, S::_days)?, &other)?,
                p::mul(&p::attr(&self_, S::_seconds)?, &other)?,
                p::mul(&p::attr(&self_, S::_microseconds)?, &other)?,
            ]),
        )?);
    }
    if p::is_a(&other, T::Float) {
        usec = p::call_method(&self_, S::_to_microseconds, Args::default())?;
        let t151_ = p::call_method(&other, S::as_integer_ratio, Args::default())?;
        let [t152_, t153_] = p::unpack::<2>(&t151_)?;
        a = t152_;
        b = t153_;
        return Ok(p::call(
            &__g(14)?,
            Args::from([Val::Int(0i64), Val::Int(0i64), _divide_and_round(p::mul(&usec, &a)?, b.clone())?]),
        )?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___mul___150__v(a: &mut [Val]) -> R {
    timedelta___mul___150(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___mul___150__D: p::FnDef = p::FnDef {
    name: "__mul__",
    qualname: "timedelta.__mul__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta__to_microseconds_154(mut self_: Val) -> R {
    return Ok(p::add(
        &p::mul(&p::add(&p::mul(&p::attr(&self_, S::_days)?, 86400i64)?, &p::attr(&self_, S::_seconds)?)?, 1000000i64)?,
        &p::attr(&self_, S::_microseconds)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta__to_microseconds_154__v(a: &mut [Val]) -> R {
    timedelta__to_microseconds_154(std::mem::take(&mut a[0]))
}
static timedelta__to_microseconds_154__D: p::FnDef = p::FnDef {
    name: "_to_microseconds",
    qualname: "timedelta._to_microseconds",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta___floordiv___155(mut self_: Val, mut other: Val) -> R {
    let mut usec = Val::Unbound;
    if !p::isinstance(&other, &Val::tuple([__k(87), __g(14)?]))? {
        return Ok(Val::NotImplemented);
    }
    usec = p::call_method(&self_, S::_to_microseconds, Args::default())?;
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::floordiv(&usec, &p::call_method(&other, S::_to_microseconds, Args::default())?)?);
    }
    if p::is_a(&other, T::Int) {
        return Ok(p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(0i64), p::floordiv(&usec, &other)?]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___floordiv___155__v(a: &mut [Val]) -> R {
    timedelta___floordiv___155(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___floordiv___155__D: p::FnDef = p::FnDef {
    name: "__floordiv__",
    qualname: "timedelta.__floordiv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___truediv___156(mut self_: Val, mut other: Val) -> R {
    let mut usec = Val::Unbound;
    let mut a = Val::Unbound;
    let mut b = Val::Unbound;
    if !p::isinstance(&other, &Val::tuple([__k(87), __k(88), __g(14)?]))? {
        return Ok(Val::NotImplemented);
    }
    usec = p::call_method(&self_, S::_to_microseconds, Args::default())?;
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::div(&usec, &p::call_method(&other, S::_to_microseconds, Args::default())?)?);
    }
    if p::is_a(&other, T::Int) {
        return Ok(p::call(
            &__g(14)?,
            Args::from([Val::Int(0i64), Val::Int(0i64), _divide_and_round(usec.clone(), other.clone())?]),
        )?);
    }
    if p::is_a(&other, T::Float) {
        let t157_ = p::call_method(&other, S::as_integer_ratio, Args::default())?;
        let [t158_, t159_] = p::unpack::<2>(&t157_)?;
        a = t158_;
        b = t159_;
        return Ok(p::call(
            &__g(14)?,
            Args::from([Val::Int(0i64), Val::Int(0i64), _divide_and_round(p::mul(&b, &usec)?, a.clone())?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___truediv___156__v(a: &mut [Val]) -> R {
    timedelta___truediv___156(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___truediv___156__D: p::FnDef = p::FnDef {
    name: "__truediv__",
    qualname: "timedelta.__truediv__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___mod___160(mut self_: Val, mut other: Val) -> R {
    let mut r = Val::Unbound;
    if p::isinstance(&other, &__g(14)?)? {
        r = p::modulo(
            &p::call_method(&self_, S::_to_microseconds, Args::default())?,
            &p::call_method(&other, S::_to_microseconds, Args::default())?,
        )?;
        return Ok(p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(0i64), r.clone()]))?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___mod___160__v(a: &mut [Val]) -> R {
    timedelta___mod___160(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___mod___160__D: p::FnDef = p::FnDef {
    name: "__mod__",
    qualname: "timedelta.__mod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___divmod___161(mut self_: Val, mut other: Val) -> R {
    let mut q = Val::Unbound;
    let mut r = Val::Unbound;
    if p::isinstance(&other, &__g(14)?)? {
        let t162_ = p::call(
            &__k(4),
            Args::from([
                p::call_method(&self_, S::_to_microseconds, Args::default())?,
                p::call_method(&other, S::_to_microseconds, Args::default())?,
            ]),
        )?;
        let [t163_, t164_] = p::unpack::<2>(&t162_)?;
        q = t163_;
        r = t164_;
        return Ok(Val::tuple([
            q.clone(),
            p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(0i64), r.clone()]))?,
        ]));
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___divmod___161__v(a: &mut [Val]) -> R {
    timedelta___divmod___161(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___divmod___161__D: p::FnDef = p::FnDef {
    name: "__divmod__",
    qualname: "timedelta.__divmod__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___eq___165(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::eq_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___eq___165__v(a: &mut [Val]) -> R {
    timedelta___eq___165(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___eq___165__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "timedelta.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___le___166(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::le_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___le___166__v(a: &mut [Val]) -> R {
    timedelta___le___166(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___le___166__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "timedelta.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___lt___167(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::lt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___lt___167__v(a: &mut [Val]) -> R {
    timedelta___lt___167(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___lt___167__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "timedelta.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___ge___168(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::ge_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___ge___168__v(a: &mut [Val]) -> R {
    timedelta___ge___168(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___ge___168__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "timedelta.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___gt___169(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::gt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___gt___169__v(a: &mut [Val]) -> R {
    timedelta___gt___169(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta___gt___169__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "timedelta.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta__cmp_170(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(14)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    return Ok(_cmp(
        p::call_method(&self_, S::_getstate, Args::default())?,
        p::call_method(&other, S::_getstate, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta__cmp_170__v(a: &mut [Val]) -> R {
    timedelta__cmp_170(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timedelta__cmp_170__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "timedelta._cmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timedelta___hash___171(mut self_: Val) -> R {
    if p::eq(&p::attr(&self_, S::_hashcode)?, (-1i64))? {
        let t172_ = Val::Int(p::hash_of(&p::call_method(&self_, S::_getstate, Args::default())?)?);
        p::set_attr(&self_, S::_hashcode, t172_)?;
    }
    return Ok(p::attr(&self_, S::_hashcode)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___hash___171__v(a: &mut [Val]) -> R {
    timedelta___hash___171(std::mem::take(&mut a[0]))
}
static timedelta___hash___171__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "timedelta.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta___bool___173(mut self_: Val) -> R {
    return Ok({
        let t175_ = p::ne_v(&p::attr(&self_, S::_days)?, 0i64)?;
        if !p::truthy(&t175_)? {
            {
                let t174_ = p::ne_v(&p::attr(&self_, S::_seconds)?, 0i64)?;
                if !p::truthy(&t174_)? { p::ne_v(&p::attr(&self_, S::_microseconds)?, 0i64)? } else { t174_ }
            }
        } else {
            t175_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___bool___173__v(a: &mut [Val]) -> R {
    timedelta___bool___173(std::mem::take(&mut a[0]))
}
static timedelta___bool___173__D: p::FnDef = p::FnDef {
    name: "__bool__",
    qualname: "timedelta.__bool__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta__getstate_176(mut self_: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::_days)?,
        p::attr(&self_, S::_seconds)?,
        p::attr(&self_, S::_microseconds)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta__getstate_176__v(a: &mut [Val]) -> R {
    timedelta__getstate_176(std::mem::take(&mut a[0]))
}
static timedelta__getstate_176__D: p::FnDef = p::FnDef {
    name: "_getstate",
    qualname: "timedelta._getstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timedelta___reduce___177(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, p::call_method(&self_, S::_getstate, Args::default())?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timedelta___reduce___177__v(a: &mut [Val]) -> R {
    timedelta___reduce___177(std::mem::take(&mut a[0]))
}
static timedelta___reduce___177__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "timedelta.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn date___new___181(mut cls: Val, mut year: Val, mut month: Val, mut day: Val) -> R {
    let mut self_ = Val::Unbound;
    if (month.is_none()
        && (p::is_a(&year, T::Bytes) || p::is_a(&year, T::Str))
        && p::eq(p::len(&year)?, 4i64)?
        && ({
            let t182_ = 1i64;
            let t183_ = p::builtins::ord(&p::slice(&year, &Val::Int(2i64), &Val::Int(3i64), &Val::None)?)?;
            if !p::le(t182_, &t183_)? { false } else { p::le(&t183_, 12i64)? }
        }))
    {
        if p::is_a(&year, T::Str) {
            let r185_: R<()> = 'try184_: {
                year = p::t!('try184_, p::call_method(&year, S::encode, Args::from([__k(90)])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r185_ {
                Ok(()) => {}
                Err(e186_) => {
                    if e186_.is(T::UnicodeEncodeError) {
                        {
                            let e = p::raised(p::construct(T::ValueError, Args::from([__k(91)]))?).during(&e186_);
                            return Err(e);
                        }
                    } else {
                        return Err(e186_);
                    }
                }
            }
        }
        self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
        p::call_method(&self_, S::_date__setstate, Args::from([year.clone()]))?;
        let t187_ = Val::Int((-1i64));
        p::set_attr(&self_, S::_hashcode, t187_)?;
        return Ok(self_.clone());
    }
    let t188_ = _check_date_fields(year.clone(), month.clone(), day.clone())?;
    let [t189_, t190_, t191_] = p::unpack::<3>(&t188_)?;
    year = t189_;
    month = t190_;
    day = t191_;
    self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
    let t192_ = year.clone();
    p::set_attr(&self_, S::_year, t192_)?;
    let t193_ = month.clone();
    p::set_attr(&self_, S::_month, t193_)?;
    let t194_ = day.clone();
    p::set_attr(&self_, S::_day, t194_)?;
    let t195_ = Val::Int((-1i64));
    p::set_attr(&self_, S::_hashcode, t195_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___new___181__v(a: &mut [Val]) -> R {
    date___new___181(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static date___new___181__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "date.__new__",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::year, p::Kind::Normal),
        (S::month, p::Kind::Normal),
        (S::day, p::Kind::Normal),
    ],
};
pub fn date_fromtimestamp_196(mut cls: Val, mut t: Val) -> R {
    let mut y = Val::Unbound;
    let mut m = Val::Unbound;
    let mut d = Val::Unbound;
    let mut hh = Val::Unbound;
    let mut mm = Val::Unbound;
    let mut ss = Val::Unbound;
    let mut weekday = Val::Unbound;
    let mut jday = Val::Unbound;
    let mut dst = Val::Unbound;
    if t.is_none() {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(92)]))?);
            return Err(e);
        }
    }
    let t197_ = p::time::localtime(Args::from([t.clone()]))?;
    let [t198_, t199_, t200_, t201_, t202_, t203_, t204_, t205_, t206_] = p::unpack::<9>(&t197_)?;
    y = t198_;
    m = t199_;
    d = t200_;
    hh = t201_;
    mm = t202_;
    ss = t203_;
    weekday = t204_;
    jday = t205_;
    dst = t206_;
    return Ok(p::call(&cls, Args::from([y.clone(), m.clone(), d.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_fromtimestamp_196__v(a: &mut [Val]) -> R {
    date_fromtimestamp_196(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date_fromtimestamp_196__D: p::FnDef = p::FnDef {
    name: "fromtimestamp",
    qualname: "date.fromtimestamp",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::t, p::Kind::Normal)],
};
pub fn date_today_207(mut cls: Val) -> R {
    let mut t = Val::Unbound;
    t = p::time::time(Args::default())?;
    return Ok(p::call_method(&cls, S::fromtimestamp, Args::from([t.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_today_207__v(a: &mut [Val]) -> R {
    date_today_207(std::mem::take(&mut a[0]))
}
static date_today_207__D: p::FnDef =
    p::FnDef { name: "today", qualname: "date.today", module: __NAME, params: &[(S::cls, p::Kind::Normal)] };
pub fn date_fromordinal_208(mut cls: Val, mut n: Val) -> R {
    let mut y = Val::Unbound;
    let mut m = Val::Unbound;
    let mut d = Val::Unbound;
    let t209_ = _ord2ymd(n.clone())?;
    let [t210_, t211_, t212_] = p::unpack::<3>(&t209_)?;
    y = t210_;
    m = t211_;
    d = t212_;
    return Ok(p::call(&cls, Args::from([y.clone(), m.clone(), d.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_fromordinal_208__v(a: &mut [Val]) -> R {
    date_fromordinal_208(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date_fromordinal_208__D: p::FnDef = p::FnDef {
    name: "fromordinal",
    qualname: "date.fromordinal",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn date_fromisoformat_213(mut cls: Val, mut date_string: Val) -> R {
    let mut fields = Val::Unbound;
    if !p::is_a(&date_string, T::Str) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(94)]))?);
            return Err(e);
        }
    }
    if !p::contains(&__k(49), &Val::Int(p::len(&date_string)?))? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s214_ = String::new();
                    s214_.push_str("Invalid isoformat string: ");
                    p::piece(&mut s214_, &date_string, 'r', "")?;
                    Val::str(s214_)
                }]),
            )?);
            return Err(e);
        }
    }
    let r216_: R<()> = 'try215_: {
        fields = p::t!('try215_, _parse_isoformat_date(date_string.clone()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r216_ {
        Ok(()) => {}
        Err(e217_) => {
            if e217_.is(T::Exception) {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([{
                            let mut s218_ = String::new();
                            s218_.push_str("Invalid isoformat string: ");
                            p::piece(&mut s218_, &date_string, 'r', "")?;
                            Val::str(s218_)
                        }]),
                    )?)
                    .during(&e217_);
                    return Err(e);
                }
            } else {
                return Err(e217_);
            }
        }
    }
    return Ok(p::call(&cls, {
        let mut a219_ = Args::default();
        a219_.extend(&fields)?;
        a219_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_fromisoformat_213__v(a: &mut [Val]) -> R {
    date_fromisoformat_213(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date_fromisoformat_213__D: p::FnDef = p::FnDef {
    name: "fromisoformat",
    qualname: "date.fromisoformat",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::date_string, p::Kind::Normal)],
};
pub fn date_fromisocalendar_220(mut cls: Val, mut year: Val, mut week: Val, mut day: Val) -> R {
    return Ok(p::call(&cls, {
        let mut a221_ = Args::default();
        a221_.extend(&_isoweek_to_gregorian(year.clone(), week.clone(), day.clone())?)?;
        a221_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_fromisocalendar_220__v(a: &mut [Val]) -> R {
    date_fromisocalendar_220(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static date_fromisocalendar_220__D: p::FnDef = p::FnDef {
    name: "fromisocalendar",
    qualname: "date.fromisocalendar",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::year, p::Kind::Normal),
        (S::week, p::Kind::Normal),
        (S::day, p::Kind::Normal),
    ],
};
pub fn date___repr___222(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(95),
        &Val::tuple([
            _get_class_module(self_.clone())?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
            p::attr(&self_, S::_year)?,
            p::attr(&self_, S::_month)?,
            p::attr(&self_, S::_day)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___repr___222__v(a: &mut [Val]) -> R {
    date___repr___222(std::mem::take(&mut a[0]))
}
static date___repr___222__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "date.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_ctime_223(mut self_: Val) -> R {
    let mut weekday = Val::Unbound;
    weekday = {
        let t224_ = p::modulo(&p::call_method(&self_, S::toordinal, Args::default())?, 7i64)?;
        if !p::truthy(&t224_)? { Val::Int(7i64) } else { t224_ }
    };
    return Ok(p::modulo(
        &__k(96),
        &Val::tuple([
            p::getitem(&__g(12)?, &weekday)?,
            p::getitem(&__g(11)?, &p::attr(&self_, S::_month)?)?,
            p::attr(&self_, S::_day)?,
            p::attr(&self_, S::_year)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_ctime_223__v(a: &mut [Val]) -> R {
    date_ctime_223(std::mem::take(&mut a[0]))
}
static date_ctime_223__D: p::FnDef =
    p::FnDef { name: "ctime", qualname: "date.ctime", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_strftime_225(mut self_: Val, mut format: Val) -> R {
    return Ok(_wrap_strftime(self_.clone(), format.clone(), p::call_method(&self_, S::timetuple, Args::default())?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_strftime_225__v(a: &mut [Val]) -> R {
    date_strftime_225(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date_strftime_225__D: p::FnDef = p::FnDef {
    name: "strftime",
    qualname: "date.strftime",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::format, p::Kind::Normal)],
};
pub fn date___format___226(mut self_: Val, mut fmt: Val) -> R {
    if !p::is_a(&fmt, T::Str) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(97), &p::attr(&Val::Class(p::class_of(&fmt)), S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    if p::ne(p::len(&fmt)?, 0i64)? {
        return Ok(p::call_method(&self_, S::strftime, Args::from([fmt.clone()]))?);
    }
    return Ok(Val::Str(p::str(&self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___format___226__v(a: &mut [Val]) -> R {
    date___format___226(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___format___226__D: p::FnDef = p::FnDef {
    name: "__format__",
    qualname: "date.__format__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fmt, p::Kind::Normal)],
};
pub fn date_isoformat_227(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(98),
        &Val::tuple([p::attr(&self_, S::_year)?, p::attr(&self_, S::_month)?, p::attr(&self_, S::_day)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_isoformat_227__v(a: &mut [Val]) -> R {
    date_isoformat_227(std::mem::take(&mut a[0]))
}
static date_isoformat_227__D: p::FnDef =
    p::FnDef { name: "isoformat", qualname: "date.isoformat", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_year_228(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_year)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_year_228__v(a: &mut [Val]) -> R {
    date_year_228(std::mem::take(&mut a[0]))
}
static date_year_228__D: p::FnDef =
    p::FnDef { name: "year", qualname: "date.year", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_month_229(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_month)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_month_229__v(a: &mut [Val]) -> R {
    date_month_229(std::mem::take(&mut a[0]))
}
static date_month_229__D: p::FnDef =
    p::FnDef { name: "month", qualname: "date.month", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_day_230(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_day)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_day_230__v(a: &mut [Val]) -> R {
    date_day_230(std::mem::take(&mut a[0]))
}
static date_day_230__D: p::FnDef =
    p::FnDef { name: "day", qualname: "date.day", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_timetuple_231(mut self_: Val) -> R {
    return Ok(_build_struct_time(
        p::attr(&self_, S::_year)?,
        p::attr(&self_, S::_month)?,
        p::attr(&self_, S::_day)?,
        Val::Int(0i64),
        Val::Int(0i64),
        Val::Int(0i64),
        Val::Int((-1i64)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_timetuple_231__v(a: &mut [Val]) -> R {
    date_timetuple_231(std::mem::take(&mut a[0]))
}
static date_timetuple_231__D: p::FnDef =
    p::FnDef { name: "timetuple", qualname: "date.timetuple", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_toordinal_232(mut self_: Val) -> R {
    return Ok(_ymd2ord(p::attr(&self_, S::_year)?, p::attr(&self_, S::_month)?, p::attr(&self_, S::_day)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_toordinal_232__v(a: &mut [Val]) -> R {
    date_toordinal_232(std::mem::take(&mut a[0]))
}
static date_toordinal_232__D: p::FnDef =
    p::FnDef { name: "toordinal", qualname: "date.toordinal", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_replace_233(mut self_: Val, mut year: Val, mut month: Val, mut day: Val) -> R {
    if year.is_none() {
        year = p::attr(&self_, S::_year)?;
    }
    if month.is_none() {
        month = p::attr(&self_, S::_month)?;
    }
    if day.is_none() {
        day = p::attr(&self_, S::_day)?;
    }
    return Ok(p::call(&Val::Class(p::class_of(&self_)), Args::from([year.clone(), month.clone(), day.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_replace_233__v(a: &mut [Val]) -> R {
    date_replace_233(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static date_replace_233__D: p::FnDef = p::FnDef {
    name: "replace",
    qualname: "date.replace",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::year, p::Kind::Normal),
        (S::month, p::Kind::Normal),
        (S::day, p::Kind::Normal),
    ],
};
pub fn date___eq___234(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(15)?)? {
        return Ok(p::eq_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___eq___234__v(a: &mut [Val]) -> R {
    date___eq___234(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___eq___234__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "date.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___le___235(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(15)?)? {
        return Ok(p::le_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___le___235__v(a: &mut [Val]) -> R {
    date___le___235(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___le___235__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "date.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___lt___236(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(15)?)? {
        return Ok(p::lt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___lt___236__v(a: &mut [Val]) -> R {
    date___lt___236(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___lt___236__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "date.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___ge___237(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(15)?)? {
        return Ok(p::ge_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___ge___237__v(a: &mut [Val]) -> R {
    date___ge___237(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___ge___237__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "date.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___gt___238(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(15)?)? {
        return Ok(p::gt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___gt___238__v(a: &mut [Val]) -> R {
    date___gt___238(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___gt___238__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "date.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date__cmp_239(mut self_: Val, mut other: Val) -> R {
    let mut y = Val::Unbound;
    let mut m = Val::Unbound;
    let mut d = Val::Unbound;
    let mut y2 = Val::Unbound;
    let mut m2 = Val::Unbound;
    let mut d2 = Val::Unbound;
    if !p::isinstance(&other, &__g(15)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    let t240_ = p::attr(&self_, S::_year)?;
    let t241_ = p::attr(&self_, S::_month)?;
    let t242_ = p::attr(&self_, S::_day)?;
    y = t240_;
    m = t241_;
    d = t242_;
    let t243_ = p::attr(&other, S::_year)?;
    let t244_ = p::attr(&other, S::_month)?;
    let t245_ = p::attr(&other, S::_day)?;
    y2 = t243_;
    m2 = t244_;
    d2 = t245_;
    return Ok(_cmp(Val::tuple([y.clone(), m.clone(), d.clone()]), Val::tuple([y2.clone(), m2.clone(), d2.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date__cmp_239__v(a: &mut [Val]) -> R {
    date__cmp_239(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date__cmp_239__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "date._cmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___hash___246(mut self_: Val) -> R {
    if p::eq(&p::attr(&self_, S::_hashcode)?, (-1i64))? {
        let t247_ = Val::Int(p::hash_of(&p::call_method(&self_, S::_getstate, Args::default())?)?);
        p::set_attr(&self_, S::_hashcode, t247_)?;
    }
    return Ok(p::attr(&self_, S::_hashcode)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___hash___246__v(a: &mut [Val]) -> R {
    date___hash___246(std::mem::take(&mut a[0]))
}
static date___hash___246__D: p::FnDef =
    p::FnDef { name: "__hash__", qualname: "date.__hash__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date___add___248(mut self_: Val, mut other: Val) -> R {
    let mut o = Val::Unbound;
    if p::isinstance(&other, &__g(14)?)? {
        o = p::add(&p::call_method(&self_, S::toordinal, Args::default())?, &p::attr(&other, S::days)?)?;
        if ({
            let t249_ = 0i64;
            let t250_ = o.clone();
            if !p::lt(t249_, &t250_)? { false } else { p::le(&t250_, &__g(3)?)? }
        }) {
            return Ok(p::call_method(&Val::Class(p::class_of(&self_)), S::fromordinal, Args::from([o.clone()]))?);
        }
        {
            let e = p::raised(p::construct(T::OverflowError, Args::from([__k(99)]))?);
            return Err(e);
        }
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___add___248__v(a: &mut [Val]) -> R {
    date___add___248(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___add___248__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "date.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date___sub___251(mut self_: Val, mut other: Val) -> R {
    let mut days1 = Val::Unbound;
    let mut days2 = Val::Unbound;
    if p::isinstance(&other, &__g(14)?)? {
        return Ok(p::add(&self_, &p::call(&__g(14)?, Args::from([p::neg(&p::attr(&other, S::days)?)?]))?)?);
    }
    if p::isinstance(&other, &__g(15)?)? {
        days1 = p::call_method(&self_, S::toordinal, Args::default())?;
        days2 = p::call_method(&other, S::toordinal, Args::default())?;
        return Ok(p::call(&__g(14)?, Args::from([p::sub(&days1, &days2)?]))?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___sub___251__v(a: &mut [Val]) -> R {
    date___sub___251(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___sub___251__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "date.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn date_weekday_252(mut self_: Val) -> R {
    return Ok(p::modulo(&p::add(&p::call_method(&self_, S::toordinal, Args::default())?, 6i64)?, 7i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_weekday_252__v(a: &mut [Val]) -> R {
    date_weekday_252(std::mem::take(&mut a[0]))
}
static date_weekday_252__D: p::FnDef =
    p::FnDef { name: "weekday", qualname: "date.weekday", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date_isoweekday_253(mut self_: Val) -> R {
    return Ok({
        let t254_ = p::modulo(&p::call_method(&self_, S::toordinal, Args::default())?, 7i64)?;
        if !p::truthy(&t254_)? { Val::Int(7i64) } else { t254_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_isoweekday_253__v(a: &mut [Val]) -> R {
    date_isoweekday_253(std::mem::take(&mut a[0]))
}
static date_isoweekday_253__D: p::FnDef = p::FnDef {
    name: "isoweekday",
    qualname: "date.isoweekday",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn date_isocalendar_255(mut self_: Val) -> R {
    let mut year = Val::Unbound;
    let mut week1monday = Val::Unbound;
    let mut today = Val::Unbound;
    let mut week = Val::Unbound;
    let mut day = Val::Unbound;
    year = p::attr(&self_, S::_year)?;
    week1monday = _isoweek1monday(year.clone())?;
    today = _ymd2ord(p::attr(&self_, S::_year)?, p::attr(&self_, S::_month)?, p::attr(&self_, S::_day)?)?;
    let t256_ = p::call(&__k(4), Args::from([p::sub(&today, &week1monday)?, Val::Int(7i64)]))?;
    let [t257_, t258_] = p::unpack::<2>(&t256_)?;
    week = t257_;
    day = t258_;
    if p::lt(&week, 0i64)? {
        p::augment(p::Op::Sub, Val::Int(1i64), &mut year)?;
        week1monday = _isoweek1monday(year.clone())?;
        let t259_ = p::call(&__k(4), Args::from([p::sub(&today, &week1monday)?, Val::Int(7i64)]))?;
        let [t260_, t261_] = p::unpack::<2>(&t259_)?;
        week = t260_;
        day = t261_;
    } else {
        if p::ge(&week, 52i64)? {
            if p::ge(&today, &_isoweek1monday(p::add(&year, 1i64)?)?)? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut year)?;
                week = Val::Int(0i64);
            }
        }
    }
    return Ok(p::call(&__g(19)?, Args::from([year.clone(), p::add(&week, 1i64)?, p::add(&day, 1i64)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date_isocalendar_255__v(a: &mut [Val]) -> R {
    date_isocalendar_255(std::mem::take(&mut a[0]))
}
static date_isocalendar_255__D: p::FnDef = p::FnDef {
    name: "isocalendar",
    qualname: "date.isocalendar",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn date__getstate_262(mut self_: Val) -> R {
    let mut yhi = Val::Unbound;
    let mut ylo = Val::Unbound;
    let t263_ = p::call(&__k(4), Args::from([p::attr(&self_, S::_year)?, Val::Int(256i64)]))?;
    let [t264_, t265_] = p::unpack::<2>(&t263_)?;
    yhi = t264_;
    ylo = t265_;
    return Ok(Val::tuple([p::construct(
        T::Bytes,
        Args::from([Val::list(vec![yhi.clone(), ylo.clone(), p::attr(&self_, S::_month)?, p::attr(&self_, S::_day)?])]),
    )?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date__getstate_262__v(a: &mut [Val]) -> R {
    date__getstate_262(std::mem::take(&mut a[0]))
}
static date__getstate_262__D: p::FnDef =
    p::FnDef { name: "_getstate", qualname: "date._getstate", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn date___setstate_266(mut self_: Val, mut string: Val) -> R {
    let mut yhi = Val::Unbound;
    let mut ylo = Val::Unbound;
    let t267_ = string.clone();
    let [t268_, t269_, t270_, t271_] = p::unpack::<4>(&t267_)?;
    yhi = t268_;
    ylo = t269_;
    p::set_attr(&self_, S::_month, t270_)?;
    p::set_attr(&self_, S::_day, t271_)?;
    let t272_ = p::add(&p::mul(&yhi, 256i64)?, &ylo)?;
    p::set_attr(&self_, S::_year, t272_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___setstate_266__v(a: &mut [Val]) -> R {
    date___setstate_266(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static date___setstate_266__D: p::FnDef = p::FnDef {
    name: "__setstate",
    qualname: "date.__setstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal)],
};
pub fn date___reduce___273(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, p::call_method(&self_, S::_getstate, Args::default())?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn date___reduce___273__v(a: &mut [Val]) -> R {
    date___reduce___273(std::mem::take(&mut a[0]))
}
static date___reduce___273__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "date.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn tzinfo_tzname_277(mut self_: Val, mut dt: Val) -> R {
    {
        let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(101)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tzinfo_tzname_277__v(a: &mut [Val]) -> R {
    tzinfo_tzname_277(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static tzinfo_tzname_277__D: p::FnDef = p::FnDef {
    name: "tzname",
    qualname: "tzinfo.tzname",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn tzinfo_utcoffset_278(mut self_: Val, mut dt: Val) -> R {
    {
        let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(102)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tzinfo_utcoffset_278__v(a: &mut [Val]) -> R {
    tzinfo_utcoffset_278(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static tzinfo_utcoffset_278__D: p::FnDef = p::FnDef {
    name: "utcoffset",
    qualname: "tzinfo.utcoffset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn tzinfo_dst_279(mut self_: Val, mut dt: Val) -> R {
    {
        let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(103)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tzinfo_dst_279__v(a: &mut [Val]) -> R {
    tzinfo_dst_279(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static tzinfo_dst_279__D: p::FnDef = p::FnDef {
    name: "dst",
    qualname: "tzinfo.dst",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn tzinfo_fromutc_280(mut self_: Val, mut dt: Val) -> R {
    let mut dtoff = Val::Unbound;
    let mut dtdst = Val::Unbound;
    let mut delta = Val::Unbound;
    if !p::isinstance(&dt, &__g(23)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(104)]))?);
            return Err(e);
        }
    }
    if !p::same(&p::attr(&dt, S::tzinfo)?, &self_) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(105)]))?);
            return Err(e);
        }
    }
    dtoff = p::call_method(&dt, S::utcoffset, Args::default())?;
    if dtoff.is_none() {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(106)]))?);
            return Err(e);
        }
    }
    dtdst = p::call_method(&dt, S::dst, Args::default())?;
    if dtdst.is_none() {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(107)]))?);
            return Err(e);
        }
    }
    delta = p::sub(&dtoff, &dtdst)?;
    if p::truthy(&delta)? {
        p::augment(p::Op::Add, delta.clone(), &mut dt)?;
        dtdst = p::call_method(&dt, S::dst, Args::default())?;
        if dtdst.is_none() {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(108)]))?);
                return Err(e);
            }
        }
    }
    return Ok(p::add(&dt, &dtdst)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tzinfo_fromutc_280__v(a: &mut [Val]) -> R {
    tzinfo_fromutc_280(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static tzinfo_fromutc_280__D: p::FnDef = p::FnDef {
    name: "fromutc",
    qualname: "tzinfo.fromutc",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn tzinfo___reduce___281(mut self_: Val) -> R {
    let mut getinitargs = Val::Unbound;
    let mut args = Val::Unbound;
    getinitargs = p::attr_or(&self_, S::__getinitargs__, Val::None)?;
    if p::truthy(&getinitargs)? {
        args = p::call(&getinitargs, Args::default())?;
    } else {
        args = __k(100);
    }
    return Ok(Val::tuple([
        p::attr(&self_, S::__class__)?,
        args.clone(),
        p::call_method(&self_, S::__getstate__, Args::default())?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn tzinfo___reduce___281__v(a: &mut [Val]) -> R {
    tzinfo___reduce___281(std::mem::take(&mut a[0]))
}
static tzinfo___reduce___281__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "tzinfo.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IsoCalendarDate___new___282(mut cls: Val, mut year: Val, mut week: Val, mut weekday: Val) -> R {
    return Ok(p::super_call(
        &__g(52)?,
        &cls,
        S::__new__,
        Args::from([cls.clone(), Val::tuple([year.clone(), week.clone(), weekday.clone()])]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate___new___282__v(a: &mut [Val]) -> R {
    IsoCalendarDate___new___282(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static IsoCalendarDate___new___282__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "IsoCalendarDate.__new__",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::PositionalOnly),
        (S::year, p::Kind::PositionalOnly),
        (S::week, p::Kind::PositionalOnly),
        (S::weekday, p::Kind::PositionalOnly),
    ],
};
pub fn IsoCalendarDate_year_283(mut self_: Val) -> R {
    return Ok(p::at(&self_, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate_year_283__v(a: &mut [Val]) -> R {
    IsoCalendarDate_year_283(std::mem::take(&mut a[0]))
}
static IsoCalendarDate_year_283__D: p::FnDef =
    p::FnDef { name: "year", qualname: "IsoCalendarDate.year", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IsoCalendarDate_week_284(mut self_: Val) -> R {
    return Ok(p::at(&self_, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate_week_284__v(a: &mut [Val]) -> R {
    IsoCalendarDate_week_284(std::mem::take(&mut a[0]))
}
static IsoCalendarDate_week_284__D: p::FnDef =
    p::FnDef { name: "week", qualname: "IsoCalendarDate.week", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IsoCalendarDate_weekday_285(mut self_: Val) -> R {
    return Ok(p::at(&self_, 2i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate_weekday_285__v(a: &mut [Val]) -> R {
    IsoCalendarDate_weekday_285(std::mem::take(&mut a[0]))
}
static IsoCalendarDate_weekday_285__D: p::FnDef = p::FnDef {
    name: "weekday",
    qualname: "IsoCalendarDate.weekday",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IsoCalendarDate___reduce___286(mut self_: Val) -> R {
    return Ok(Val::tuple([__k(109), Val::tuple([p::construct(T::Tuple, Args::from([self_.clone()]))?])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate___reduce___286__v(a: &mut [Val]) -> R {
    IsoCalendarDate___reduce___286(std::mem::take(&mut a[0]))
}
static IsoCalendarDate___reduce___286__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "IsoCalendarDate.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IsoCalendarDate___repr___287(mut self_: Val) -> R {
    return Ok({
        let mut s288_ = String::new();
        s288_.push_str("datetime.");
        p::piece(&mut s288_, &p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, ' ', "")?;
        s288_.push_str("(year=");
        p::piece(&mut s288_, &p::at(&self_, 0i64)?, ' ', "")?;
        s288_.push_str(", week=");
        p::piece(&mut s288_, &p::at(&self_, 1i64)?, ' ', "")?;
        s288_.push_str(", weekday=");
        p::piece(&mut s288_, &p::at(&self_, 2i64)?, ' ', "")?;
        s288_.push_str(")");
        Val::str(s288_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IsoCalendarDate___repr___287__v(a: &mut [Val]) -> R {
    IsoCalendarDate___repr___287(std::mem::take(&mut a[0]))
}
static IsoCalendarDate___repr___287__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "IsoCalendarDate.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn time___new___289(
    mut cls: Val,
    mut hour: Val,
    mut minute: Val,
    mut second: Val,
    mut microsecond: Val,
    mut tzinfo: Val,
    mut fold: Val,
) -> R {
    let mut self_ = Val::Unbound;
    if ((p::is_a(&hour, T::Bytes) || p::is_a(&hour, T::Str))
        && p::eq(p::len(&hour)?, 6i64)?
        && p::lt(
            &p::bitand(&p::builtins::ord(&p::slice(&hour, &Val::Int(0i64), &Val::Int(1i64), &Val::None)?)?, 127i64)?,
            24i64,
        )?)
    {
        if p::is_a(&hour, T::Str) {
            let r291_: R<()> = 'try290_: {
                hour = p::t!('try290_, p::call_method(&hour, S::encode, Args::from([__k(90)])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r291_ {
                Ok(()) => {}
                Err(e292_) => {
                    if e292_.is(T::UnicodeEncodeError) {
                        {
                            let e = p::raised(p::construct(T::ValueError, Args::from([__k(111)]))?).during(&e292_);
                            return Err(e);
                        }
                    } else {
                        return Err(e292_);
                    }
                }
            }
        }
        self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
        p::call_method(
            &self_,
            S::_time__setstate,
            Args::from([hour.clone(), {
                let t293_ = minute.clone();
                if !p::truthy(&t293_)? { Val::None } else { t293_ }
            }]),
        )?;
        let t294_ = Val::Int((-1i64));
        p::set_attr(&self_, S::_hashcode, t294_)?;
        return Ok(self_.clone());
    }
    let t295_ = _check_time_fields(hour.clone(), minute.clone(), second.clone(), microsecond.clone(), fold.clone())?;
    let [t296_, t297_, t298_, t299_, t300_] = p::unpack::<5>(&t295_)?;
    hour = t296_;
    minute = t297_;
    second = t298_;
    microsecond = t299_;
    fold = t300_;
    _check_tzinfo_arg(tzinfo.clone())?;
    self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
    let t301_ = hour.clone();
    p::set_attr(&self_, S::_hour, t301_)?;
    let t302_ = minute.clone();
    p::set_attr(&self_, S::_minute, t302_)?;
    let t303_ = second.clone();
    p::set_attr(&self_, S::_second, t303_)?;
    let t304_ = microsecond.clone();
    p::set_attr(&self_, S::_microsecond, t304_)?;
    let t305_ = tzinfo.clone();
    p::set_attr(&self_, S::_tzinfo, t305_)?;
    let t306_ = Val::Int((-1i64));
    p::set_attr(&self_, S::_hashcode, t306_)?;
    let t307_ = fold.clone();
    p::set_attr(&self_, S::_fold, t307_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___new___289__v(a: &mut [Val]) -> R {
    time___new___289(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static time___new___289__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "time.__new__",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::hour, p::Kind::Normal),
        (S::minute, p::Kind::Normal),
        (S::second, p::Kind::Normal),
        (S::microsecond, p::Kind::Normal),
        (S::tzinfo, p::Kind::Normal),
        (S::fold, p::Kind::KeywordOnly),
    ],
};
pub fn time_hour_308(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_hour)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_hour_308__v(a: &mut [Val]) -> R {
    time_hour_308(std::mem::take(&mut a[0]))
}
static time_hour_308__D: p::FnDef =
    p::FnDef { name: "hour", qualname: "time.hour", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_minute_309(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_minute)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_minute_309__v(a: &mut [Val]) -> R {
    time_minute_309(std::mem::take(&mut a[0]))
}
static time_minute_309__D: p::FnDef =
    p::FnDef { name: "minute", qualname: "time.minute", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_second_310(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_second)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_second_310__v(a: &mut [Val]) -> R {
    time_second_310(std::mem::take(&mut a[0]))
}
static time_second_310__D: p::FnDef =
    p::FnDef { name: "second", qualname: "time.second", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_microsecond_311(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_microsecond)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_microsecond_311__v(a: &mut [Val]) -> R {
    time_microsecond_311(std::mem::take(&mut a[0]))
}
static time_microsecond_311__D: p::FnDef = p::FnDef {
    name: "microsecond",
    qualname: "time.microsecond",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn time_tzinfo_312(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_tzinfo)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_tzinfo_312__v(a: &mut [Val]) -> R {
    time_tzinfo_312(std::mem::take(&mut a[0]))
}
static time_tzinfo_312__D: p::FnDef =
    p::FnDef { name: "tzinfo", qualname: "time.tzinfo", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_fold_313(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_fold)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_fold_313__v(a: &mut [Val]) -> R {
    time_fold_313(std::mem::take(&mut a[0]))
}
static time_fold_313__D: p::FnDef =
    p::FnDef { name: "fold", qualname: "time.fold", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time___eq___314(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(21)?)? {
        return Ok(p::eq_v(
            &p::call_method(&self_, S::_cmp, Args::from([other.clone()]).with(S::allow_mixed, Val::Bool(true)))?,
            0i64,
        )?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___eq___314__v(a: &mut [Val]) -> R {
    time___eq___314(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___eq___314__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "time.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn time___le___315(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(21)?)? {
        return Ok(p::le_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___le___315__v(a: &mut [Val]) -> R {
    time___le___315(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___le___315__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "time.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn time___lt___316(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(21)?)? {
        return Ok(p::lt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___lt___316__v(a: &mut [Val]) -> R {
    time___lt___316(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___lt___316__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "time.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn time___ge___317(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(21)?)? {
        return Ok(p::ge_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___ge___317__v(a: &mut [Val]) -> R {
    time___ge___317(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___ge___317__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "time.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn time___gt___318(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(21)?)? {
        return Ok(p::gt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        return Ok(Val::NotImplemented);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___gt___318__v(a: &mut [Val]) -> R {
    time___gt___318(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___gt___318__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "time.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn time__cmp_319(mut self_: Val, mut other: Val, mut allow_mixed: Val) -> R {
    let mut mytz = Val::Unbound;
    let mut ottz = Val::Unbound;
    let mut myoff = Val::Unbound;
    let mut otoff = Val::Unbound;
    let mut base_compare = Val::Unbound;
    let mut myhhmm = Val::Unbound;
    let mut othhmm = Val::Unbound;
    if !p::isinstance(&other, &__g(21)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    mytz = p::attr(&self_, S::_tzinfo)?;
    ottz = p::attr(&other, S::_tzinfo)?;
    let t320_ = Val::None;
    myoff = t320_.clone();
    otoff = t320_;
    if p::same(&mytz, &ottz) {
        base_compare = Val::Bool(true);
    } else {
        myoff = p::call_method(&self_, S::utcoffset, Args::default())?;
        otoff = p::call_method(&other, S::utcoffset, Args::default())?;
        base_compare = p::eq_v(&myoff, &otoff)?;
    }
    if p::truthy(&base_compare)? {
        return Ok(_cmp(
            Val::tuple([
                p::attr(&self_, S::_hour)?,
                p::attr(&self_, S::_minute)?,
                p::attr(&self_, S::_second)?,
                p::attr(&self_, S::_microsecond)?,
            ]),
            Val::tuple([
                p::attr(&other, S::_hour)?,
                p::attr(&other, S::_minute)?,
                p::attr(&other, S::_second)?,
                p::attr(&other, S::_microsecond)?,
            ]),
        )?);
    }
    if (myoff.is_none() || otoff.is_none()) {
        if p::truthy(&allow_mixed)? {
            return Ok(Val::Int(2i64));
        } else {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(112)]))?);
                return Err(e);
            }
        }
    }
    myhhmm = p::sub(
        &p::add(&p::mul(&p::attr(&self_, S::_hour)?, 60i64)?, &p::attr(&self_, S::_minute)?)?,
        &p::floordiv(&myoff, &p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?)?,
    )?;
    othhmm = p::sub(
        &p::add(&p::mul(&p::attr(&other, S::_hour)?, 60i64)?, &p::attr(&other, S::_minute)?)?,
        &p::floordiv(&otoff, &p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?)?,
    )?;
    return Ok(_cmp(
        Val::tuple([myhhmm.clone(), p::attr(&self_, S::_second)?, p::attr(&self_, S::_microsecond)?]),
        Val::tuple([othhmm.clone(), p::attr(&other, S::_second)?, p::attr(&other, S::_microsecond)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time__cmp_319__v(a: &mut [Val]) -> R {
    time__cmp_319(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static time__cmp_319__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "time._cmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::allow_mixed, p::Kind::Normal)],
};
pub fn time___hash___321(mut self_: Val) -> R {
    let mut t = Val::Unbound;
    let mut tzoff = Val::Unbound;
    let mut h = Val::Unbound;
    let mut m = Val::Unbound;
    if p::eq(&p::attr(&self_, S::_hashcode)?, (-1i64))? {
        if p::truthy(&p::attr(&self_, S::fold)?)? {
            t = p::call_method(&self_, S::replace, Args::default().with(S::fold, Val::Int(0i64)))?;
        } else {
            t = self_.clone();
        }
        tzoff = p::call_method(&t, S::utcoffset, Args::default())?;
        if !p::truthy(&tzoff)? {
            let t322_ = Val::Int(p::hash_of(&p::at(&p::call_method(&t, S::_getstate, Args::default())?, 0i64)?)?);
            p::set_attr(&self_, S::_hashcode, t322_)?;
        } else {
            let t323_ = p::call(
                &__k(4),
                Args::from([
                    p::sub(
                        &p::call(
                            &__g(14)?,
                            Args::default()
                                .with(S::hours, p::attr(&self_, S::hour)?)
                                .with(S::minutes, p::attr(&self_, S::minute)?),
                        )?,
                        &tzoff,
                    )?,
                    p::call(&__g(14)?, Args::default().with(S::hours, Val::Int(1i64)))?,
                ]),
            )?;
            let [t324_, t325_] = p::unpack::<2>(&t323_)?;
            h = t324_;
            m = t325_;
            if !!p::truthy(&p::modulo(&m, &p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?)?)? {
                return Err(p::raised(
                    p::construct(T::AssertionError, Args::from([__k(113)])).unwrap_or_else(|e| e.val()),
                ));
            }
            p::augment(p::Op::FloorDiv, p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?, &mut m)?;
            if ({
                let t326_ = 0i64;
                let t327_ = h.clone();
                if !p::le(t326_, &t327_)? { false } else { p::lt(&t327_, 24i64)? }
            }) {
                let t328_ = Val::Int(p::hash_of(&p::call(
                    &__g(21)?,
                    Args::from([h.clone(), m.clone(), p::attr(&self_, S::second)?, p::attr(&self_, S::microsecond)?]),
                )?)?);
                p::set_attr(&self_, S::_hashcode, t328_)?;
            } else {
                let t329_ = Val::Int(p::hash_of(&Val::tuple([
                    h.clone(),
                    m.clone(),
                    p::attr(&self_, S::second)?,
                    p::attr(&self_, S::microsecond)?,
                ]))?);
                p::set_attr(&self_, S::_hashcode, t329_)?;
            }
        }
    }
    return Ok(p::attr(&self_, S::_hashcode)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___hash___321__v(a: &mut [Val]) -> R {
    time___hash___321(std::mem::take(&mut a[0]))
}
static time___hash___321__D: p::FnDef =
    p::FnDef { name: "__hash__", qualname: "time.__hash__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time__tzstr_330(mut self_: Val) -> R {
    let mut off = Val::Unbound;
    off = p::call_method(&self_, S::utcoffset, Args::default())?;
    return Ok(_format_offset(off.clone(), __k(44))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time__tzstr_330__v(a: &mut [Val]) -> R {
    time__tzstr_330(std::mem::take(&mut a[0]))
}
static time__tzstr_330__D: p::FnDef =
    p::FnDef { name: "_tzstr", qualname: "time._tzstr", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time___repr___331(mut self_: Val) -> R {
    let mut s = Val::Unbound;
    if p::ne(&p::attr(&self_, S::_microsecond)?, 0i64)? {
        s = p::modulo(&__k(114), &Val::tuple([p::attr(&self_, S::_second)?, p::attr(&self_, S::_microsecond)?]))?;
    } else {
        if p::ne(&p::attr(&self_, S::_second)?, 0i64)? {
            s = p::modulo(&__k(115), &p::attr(&self_, S::_second)?)?;
        } else {
            s = __k(36);
        }
    }
    s = p::modulo(
        &__k(116),
        &Val::tuple([
            _get_class_module(self_.clone())?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
            p::attr(&self_, S::_hour)?,
            p::attr(&self_, S::_minute)?,
            s.clone(),
        ]),
    )?;
    if !p::attr(&self_, S::_tzinfo)?.is_none() {
        if !p::eq_str(&p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?, ")")? {
            return Err(p::exc(T::AssertionError, ""));
        }
        s = p::add(
            &p::add(
                &p::slice(&s, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                &p::modulo(&__k(117), &p::attr(&self_, S::_tzinfo)?)?,
            )?,
            &__k(118),
        )?;
    }
    if p::truthy(&p::attr(&self_, S::_fold)?)? {
        if !p::eq_str(&p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?, ")")? {
            return Err(p::exc(T::AssertionError, ""));
        }
        s = p::add(&p::slice(&s, &Val::None, &Val::Int((-1i64)), &Val::None)?, &__k(119))?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___repr___331__v(a: &mut [Val]) -> R {
    time___repr___331(std::mem::take(&mut a[0]))
}
static time___repr___331__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "time.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_isoformat_332(mut self_: Val, mut timespec: Val) -> R {
    let mut s = Val::Unbound;
    let mut tz = Val::Unbound;
    s = _format_time(
        p::attr(&self_, S::_hour)?,
        p::attr(&self_, S::_minute)?,
        p::attr(&self_, S::_second)?,
        p::attr(&self_, S::_microsecond)?,
        timespec.clone(),
    )?;
    tz = p::call_method(&self_, S::_tzstr, Args::default())?;
    if p::truthy(&tz)? {
        p::augment(p::Op::Add, tz.clone(), &mut s)?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_isoformat_332__v(a: &mut [Val]) -> R {
    time_isoformat_332(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time_isoformat_332__D: p::FnDef = p::FnDef {
    name: "isoformat",
    qualname: "time.isoformat",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::timespec, p::Kind::Normal)],
};
pub fn time_fromisoformat_333(mut cls: Val, mut time_string: Val) -> R {
    let mut fields = Val::Unbound;
    if !p::is_a(&time_string, T::Str) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(94)]))?);
            return Err(e);
        }
    }
    time_string = p::call_method(&time_string, S::removeprefix, Args::from([__k(121)]))?;
    let r335_: R<()> = 'try334_: {
        fields = p::t!('try334_, _parse_isoformat_time(time_string.clone()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r335_ {
        Ok(()) => {}
        Err(e336_) => {
            if e336_.is(T::Exception) {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([{
                            let mut s337_ = String::new();
                            s337_.push_str("Invalid isoformat string: ");
                            p::piece(&mut s337_, &time_string, 'r', "")?;
                            Val::str(s337_)
                        }]),
                    )?)
                    .during(&e336_);
                    return Err(e);
                }
            } else {
                return Err(e336_);
            }
        }
    }
    return Ok(p::call(&cls, {
        let mut a338_ = Args::default();
        a338_.extend(&fields)?;
        a338_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_fromisoformat_333__v(a: &mut [Val]) -> R {
    time_fromisoformat_333(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time_fromisoformat_333__D: p::FnDef = p::FnDef {
    name: "fromisoformat",
    qualname: "time.fromisoformat",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::time_string, p::Kind::Normal)],
};
pub fn time_strftime_339(mut self_: Val, mut format: Val) -> R {
    let mut timetuple = Val::Unbound;
    timetuple = Val::tuple([
        Val::Int(1900i64),
        Val::Int(1i64),
        Val::Int(1i64),
        p::attr(&self_, S::_hour)?,
        p::attr(&self_, S::_minute)?,
        p::attr(&self_, S::_second)?,
        Val::Int(0i64),
        Val::Int(1i64),
        Val::Int((-1i64)),
    ]);
    return Ok(_wrap_strftime(self_.clone(), format.clone(), timetuple.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_strftime_339__v(a: &mut [Val]) -> R {
    time_strftime_339(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time_strftime_339__D: p::FnDef = p::FnDef {
    name: "strftime",
    qualname: "time.strftime",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::format, p::Kind::Normal)],
};
pub fn time___format___340(mut self_: Val, mut fmt: Val) -> R {
    if !p::is_a(&fmt, T::Str) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(97), &p::attr(&Val::Class(p::class_of(&fmt)), S::__name__)?)?]),
            )?);
            return Err(e);
        }
    }
    if p::ne(p::len(&fmt)?, 0i64)? {
        return Ok(p::call_method(&self_, S::strftime, Args::from([fmt.clone()]))?);
    }
    return Ok(Val::Str(p::str(&self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___format___340__v(a: &mut [Val]) -> R {
    time___format___340(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___format___340__D: p::FnDef = p::FnDef {
    name: "__format__",
    qualname: "time.__format__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fmt, p::Kind::Normal)],
};
pub fn time_utcoffset_341(mut self_: Val) -> R {
    let mut offset = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    offset = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::utcoffset, Args::from([Val::None]))?;
    _check_utc_offset(__k(122), offset.clone())?;
    return Ok(offset.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_utcoffset_341__v(a: &mut [Val]) -> R {
    time_utcoffset_341(std::mem::take(&mut a[0]))
}
static time_utcoffset_341__D: p::FnDef =
    p::FnDef { name: "utcoffset", qualname: "time.utcoffset", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_tzname_342(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    name = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::tzname, Args::from([Val::None]))?;
    _check_tzname(name.clone())?;
    return Ok(name.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_tzname_342__v(a: &mut [Val]) -> R {
    time_tzname_342(std::mem::take(&mut a[0]))
}
static time_tzname_342__D: p::FnDef =
    p::FnDef { name: "tzname", qualname: "time.tzname", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_dst_343(mut self_: Val) -> R {
    let mut offset = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    offset = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::dst, Args::from([Val::None]))?;
    _check_utc_offset(__k(123), offset.clone())?;
    return Ok(offset.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_dst_343__v(a: &mut [Val]) -> R {
    time_dst_343(std::mem::take(&mut a[0]))
}
static time_dst_343__D: p::FnDef =
    p::FnDef { name: "dst", qualname: "time.dst", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn time_replace_344(
    mut self_: Val,
    mut hour: Val,
    mut minute: Val,
    mut second: Val,
    mut microsecond: Val,
    mut tzinfo: Val,
    mut fold: Val,
) -> R {
    if hour.is_none() {
        hour = p::attr(&self_, S::hour)?;
    }
    if minute.is_none() {
        minute = p::attr(&self_, S::minute)?;
    }
    if second.is_none() {
        second = p::attr(&self_, S::second)?;
    }
    if microsecond.is_none() {
        microsecond = p::attr(&self_, S::microsecond)?;
    }
    if p::same(&tzinfo, &Val::Bool(true)) {
        tzinfo = p::attr(&self_, S::tzinfo)?;
    }
    if fold.is_none() {
        fold = p::attr(&self_, S::_fold)?;
    }
    return Ok(p::call(
        &Val::Class(p::class_of(&self_)),
        Args::from([hour.clone(), minute.clone(), second.clone(), microsecond.clone(), tzinfo.clone()])
            .with(S::fold, fold.clone()),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time_replace_344__v(a: &mut [Val]) -> R {
    time_replace_344(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static time_replace_344__D: p::FnDef = p::FnDef {
    name: "replace",
    qualname: "time.replace",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::hour, p::Kind::Normal),
        (S::minute, p::Kind::Normal),
        (S::second, p::Kind::Normal),
        (S::microsecond, p::Kind::Normal),
        (S::tzinfo, p::Kind::Normal),
        (S::fold, p::Kind::KeywordOnly),
    ],
};
pub fn time__getstate_345(mut self_: Val, mut protocol: Val) -> R {
    let mut us2 = Val::Unbound;
    let mut us3 = Val::Unbound;
    let mut us1 = Val::Unbound;
    let mut h = Val::Unbound;
    let mut basestate = Val::Unbound;
    let t346_ = p::call(&__k(4), Args::from([p::attr(&self_, S::_microsecond)?, Val::Int(256i64)]))?;
    let [t347_, t348_] = p::unpack::<2>(&t346_)?;
    us2 = t347_;
    us3 = t348_;
    let t349_ = p::call(&__k(4), Args::from([us2.clone(), Val::Int(256i64)]))?;
    let [t350_, t351_] = p::unpack::<2>(&t349_)?;
    us1 = t350_;
    us2 = t351_;
    h = p::attr(&self_, S::_hour)?;
    if (p::truthy(&p::attr(&self_, S::_fold)?)? && p::gt(&protocol, 3i64)?) {
        p::augment(p::Op::Add, Val::Int(128i64), &mut h)?;
    }
    basestate = p::construct(
        T::Bytes,
        Args::from([Val::list(vec![
            h.clone(),
            p::attr(&self_, S::_minute)?,
            p::attr(&self_, S::_second)?,
            us1.clone(),
            us2.clone(),
            us3.clone(),
        ])]),
    )?;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::tuple([basestate.clone()]));
    } else {
        return Ok(Val::tuple([basestate.clone(), p::attr(&self_, S::_tzinfo)?]));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time__getstate_345__v(a: &mut [Val]) -> R {
    time__getstate_345(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time__getstate_345__D: p::FnDef = p::FnDef {
    name: "_getstate",
    qualname: "time._getstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::protocol, p::Kind::Normal)],
};
pub fn time___setstate_352(mut self_: Val, mut string: Val, mut tzinfo: Val) -> R {
    let mut h = Val::Unbound;
    let mut us1 = Val::Unbound;
    let mut us2 = Val::Unbound;
    let mut us3 = Val::Unbound;
    if (!tzinfo.is_none() && !p::isinstance(&tzinfo, &__g(20)?)?) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(124)]))?);
            return Err(e);
        }
    }
    let t353_ = string.clone();
    let [t354_, t355_, t356_, t357_, t358_, t359_] = p::unpack::<6>(&t353_)?;
    h = t354_;
    p::set_attr(&self_, S::_minute, t355_)?;
    p::set_attr(&self_, S::_second, t356_)?;
    us1 = t357_;
    us2 = t358_;
    us3 = t359_;
    if p::gt(&h, 127i64)? {
        let t360_ = Val::Int(1i64);
        p::set_attr(&self_, S::_fold, t360_)?;
        let t361_ = p::sub(&h, 128i64)?;
        p::set_attr(&self_, S::_hour, t361_)?;
    } else {
        let t362_ = Val::Int(0i64);
        p::set_attr(&self_, S::_fold, t362_)?;
        let t363_ = h.clone();
        p::set_attr(&self_, S::_hour, t363_)?;
    }
    let t364_ = p::bitor(&p::shl(&p::bitor(&p::shl(&us1, 8i64)?, &us2)?, 8i64)?, &us3)?;
    p::set_attr(&self_, S::_microsecond, t364_)?;
    let t365_ = tzinfo.clone();
    p::set_attr(&self_, S::_tzinfo, t365_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___setstate_352__v(a: &mut [Val]) -> R {
    time___setstate_352(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static time___setstate_352__D: p::FnDef = p::FnDef {
    name: "__setstate",
    qualname: "time.__setstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal), (S::tzinfo, p::Kind::Normal)],
};
pub fn time___reduce_ex___366(mut self_: Val, mut protocol: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::__class__)?,
        p::call_method(&self_, S::_getstate, Args::from([protocol.clone()]))?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___reduce_ex___366__v(a: &mut [Val]) -> R {
    time___reduce_ex___366(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static time___reduce_ex___366__D: p::FnDef = p::FnDef {
    name: "__reduce_ex__",
    qualname: "time.__reduce_ex__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::protocol, p::Kind::Normal)],
};
pub fn time___reduce___367(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::__reduce_ex__, Args::from([Val::Int(2i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn time___reduce___367__v(a: &mut [Val]) -> R {
    time___reduce___367(std::mem::take(&mut a[0]))
}
static time___reduce___367__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "time.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime___new___371(
    mut cls: Val,
    mut year: Val,
    mut month: Val,
    mut day: Val,
    mut hour: Val,
    mut minute: Val,
    mut second: Val,
    mut microsecond: Val,
    mut tzinfo: Val,
    mut fold: Val,
) -> R {
    let mut self_ = Val::Unbound;
    if ((p::is_a(&year, T::Bytes) || p::is_a(&year, T::Str))
        && p::eq(p::len(&year)?, 10i64)?
        && ({
            let t372_ = 1i64;
            let t373_ =
                p::bitand(&p::builtins::ord(&p::slice(&year, &Val::Int(2i64), &Val::Int(3i64), &Val::None)?)?, 127i64)?;
            if !p::le(t372_, &t373_)? { false } else { p::le(&t373_, 12i64)? }
        }))
    {
        if p::is_a(&year, T::Str) {
            let r375_: R<()> = 'try374_: {
                year = p::t!('try374_, p::construct(T::Bytes, Args::from([year.clone(), __k(90)])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r375_ {
                Ok(()) => {}
                Err(e376_) => {
                    if e376_.is(T::UnicodeEncodeError) {
                        {
                            let e = p::raised(p::construct(T::ValueError, Args::from([__k(125)]))?).during(&e376_);
                            return Err(e);
                        }
                    } else {
                        return Err(e376_);
                    }
                }
            }
        }
        self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
        p::call_method(&self_, S::_datetime__setstate, Args::from([year.clone(), month.clone()]))?;
        let t377_ = Val::Int((-1i64));
        p::set_attr(&self_, S::_hashcode, t377_)?;
        return Ok(self_.clone());
    }
    let t378_ = _check_date_fields(year.clone(), month.clone(), day.clone())?;
    let [t379_, t380_, t381_] = p::unpack::<3>(&t378_)?;
    year = t379_;
    month = t380_;
    day = t381_;
    let t382_ = _check_time_fields(hour.clone(), minute.clone(), second.clone(), microsecond.clone(), fold.clone())?;
    let [t383_, t384_, t385_, t386_, t387_] = p::unpack::<5>(&t382_)?;
    hour = t383_;
    minute = t384_;
    second = t385_;
    microsecond = t386_;
    fold = t387_;
    _check_tzinfo_arg(tzinfo.clone())?;
    self_ = p::call_method(&__k(77), S::__new__, Args::from([cls.clone()]))?;
    let t388_ = year.clone();
    p::set_attr(&self_, S::_year, t388_)?;
    let t389_ = month.clone();
    p::set_attr(&self_, S::_month, t389_)?;
    let t390_ = day.clone();
    p::set_attr(&self_, S::_day, t390_)?;
    let t391_ = hour.clone();
    p::set_attr(&self_, S::_hour, t391_)?;
    let t392_ = minute.clone();
    p::set_attr(&self_, S::_minute, t392_)?;
    let t393_ = second.clone();
    p::set_attr(&self_, S::_second, t393_)?;
    let t394_ = microsecond.clone();
    p::set_attr(&self_, S::_microsecond, t394_)?;
    let t395_ = tzinfo.clone();
    p::set_attr(&self_, S::_tzinfo, t395_)?;
    let t396_ = Val::Int((-1i64));
    p::set_attr(&self_, S::_hashcode, t396_)?;
    let t397_ = fold.clone();
    p::set_attr(&self_, S::_fold, t397_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___new___371__v(a: &mut [Val]) -> R {
    datetime___new___371(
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
static datetime___new___371__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "datetime.__new__",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::year, p::Kind::Normal),
        (S::month, p::Kind::Normal),
        (S::day, p::Kind::Normal),
        (S::hour, p::Kind::Normal),
        (S::minute, p::Kind::Normal),
        (S::second, p::Kind::Normal),
        (S::microsecond, p::Kind::Normal),
        (S::tzinfo, p::Kind::Normal),
        (S::fold, p::Kind::KeywordOnly),
    ],
};
pub fn datetime_hour_398(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_hour)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_hour_398__v(a: &mut [Val]) -> R {
    datetime_hour_398(std::mem::take(&mut a[0]))
}
static datetime_hour_398__D: p::FnDef =
    p::FnDef { name: "hour", qualname: "datetime.hour", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_minute_399(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_minute)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_minute_399__v(a: &mut [Val]) -> R {
    datetime_minute_399(std::mem::take(&mut a[0]))
}
static datetime_minute_399__D: p::FnDef =
    p::FnDef { name: "minute", qualname: "datetime.minute", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_second_400(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_second)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_second_400__v(a: &mut [Val]) -> R {
    datetime_second_400(std::mem::take(&mut a[0]))
}
static datetime_second_400__D: p::FnDef =
    p::FnDef { name: "second", qualname: "datetime.second", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_microsecond_401(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_microsecond)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_microsecond_401__v(a: &mut [Val]) -> R {
    datetime_microsecond_401(std::mem::take(&mut a[0]))
}
static datetime_microsecond_401__D: p::FnDef = p::FnDef {
    name: "microsecond",
    qualname: "datetime.microsecond",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime_tzinfo_402(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_tzinfo)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_tzinfo_402__v(a: &mut [Val]) -> R {
    datetime_tzinfo_402(std::mem::take(&mut a[0]))
}
static datetime_tzinfo_402__D: p::FnDef =
    p::FnDef { name: "tzinfo", qualname: "datetime.tzinfo", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_fold_403(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_fold)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_fold_403__v(a: &mut [Val]) -> R {
    datetime_fold_403(std::mem::take(&mut a[0]))
}
static datetime_fold_403__D: p::FnDef =
    p::FnDef { name: "fold", qualname: "datetime.fold", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime__fromtimestamp_404(mut cls: Val, mut t: Val, mut utc: Val, mut tz: Val) -> R {
    let mut frac = Val::Unbound;
    let mut us = Val::Unbound;
    let mut converter = Val::Unbound;
    let mut y = Val::Unbound;
    let mut m = Val::Unbound;
    let mut d = Val::Unbound;
    let mut hh = Val::Unbound;
    let mut mm = Val::Unbound;
    let mut ss = Val::Unbound;
    let mut weekday = Val::Unbound;
    let mut jday = Val::Unbound;
    let mut dst = Val::Unbound;
    let mut result = Val::Unbound;
    let mut max_fold_seconds = Val::Unbound;
    let mut probe1 = Val::Unbound;
    let mut trans = Val::Unbound;
    let mut probe2 = Val::Unbound;
    let t405_ = p::math::modf(Args::from([t.clone()]))?;
    let [t406_, t407_] = p::unpack::<2>(&t405_)?;
    frac = t406_;
    t = t407_;
    us = p::builtins::round(&p::mul(&frac, 1000000.0f64)?, &Val::Unbound)?;
    if p::ge(&us, 1000000i64)? {
        p::augment(p::Op::Add, Val::Int(1i64), &mut t)?;
        p::augment(p::Op::Sub, Val::Int(1000000i64), &mut us)?;
    } else {
        if p::lt(&us, 0i64)? {
            p::augment(p::Op::Sub, Val::Int(1i64), &mut t)?;
            p::augment(p::Op::Add, Val::Int(1000000i64), &mut us)?;
        }
    }
    converter = (if p::truthy(&utc)? { __k(126) } else { __k(127) });
    let t408_ = p::call(&converter, Args::from([t.clone()]))?;
    let [t409_, t410_, t411_, t412_, t413_, t414_, t415_, t416_, t417_] = p::unpack::<9>(&t408_)?;
    y = t409_;
    m = t410_;
    d = t411_;
    hh = t412_;
    mm = t413_;
    ss = t414_;
    weekday = t415_;
    jday = t416_;
    dst = t417_;
    ss = p::builtins::min2(ss.clone(), Val::Int(59i64))?;
    result = p::call(
        &cls,
        Args::from([y.clone(), m.clone(), d.clone(), hh.clone(), mm.clone(), ss.clone(), us.clone(), tz.clone()]),
    )?;
    if (tz.is_none() && !p::truthy(&utc)?) {
        max_fold_seconds = Val::Int(86400i64);
        if (p::lt(&t, &max_fold_seconds)?
            && p::truthy(&p::call_method(&__k(128), S::startswith, Args::from([__k(129)]))?)?)
        {
            return Ok(result.clone());
        }
        let t418_ = p::slice(
            &p::call(&converter, Args::from([p::sub(&t, &max_fold_seconds)?]))?,
            &Val::None,
            &Val::Int(6i64),
            &Val::None,
        )?;
        let [t419_, t420_, t421_, t422_, t423_, t424_] = p::unpack::<6>(&t418_)?;
        y = t419_;
        m = t420_;
        d = t421_;
        hh = t422_;
        mm = t423_;
        ss = t424_;
        probe1 = p::call(
            &cls,
            Args::from([y.clone(), m.clone(), d.clone(), hh.clone(), mm.clone(), ss.clone(), us.clone(), tz.clone()]),
        )?;
        trans = p::sub(
            &p::sub(&result, &probe1)?,
            &p::call(&__g(14)?, Args::from([Val::Int(0i64), max_fold_seconds.clone()]))?,
        )?;
        if p::lt(&p::attr(&trans, S::days)?, 0i64)? {
            let t425_ = p::slice(
                &p::call(
                    &converter,
                    Args::from([p::add(
                        &t,
                        &p::floordiv(&trans, &p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(1i64)]))?)?,
                    )?]),
                )?,
                &Val::None,
                &Val::Int(6i64),
                &Val::None,
            )?;
            let [t426_, t427_, t428_, t429_, t430_, t431_] = p::unpack::<6>(&t425_)?;
            y = t426_;
            m = t427_;
            d = t428_;
            hh = t429_;
            mm = t430_;
            ss = t431_;
            probe2 = p::call(
                &cls,
                Args::from([
                    y.clone(),
                    m.clone(),
                    d.clone(),
                    hh.clone(),
                    mm.clone(),
                    ss.clone(),
                    us.clone(),
                    tz.clone(),
                ]),
            )?;
            if p::eq(&probe2, &result)? {
                let t432_ = Val::Int(1i64);
                p::set_attr(&result, S::_fold, t432_)?;
            }
        }
    } else {
        if !tz.is_none() {
            result = p::call_method(&tz, S::fromutc, Args::from([result.clone()]))?;
        }
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime__fromtimestamp_404__v(a: &mut [Val]) -> R {
    datetime__fromtimestamp_404(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static datetime__fromtimestamp_404__D: p::FnDef = p::FnDef {
    name: "_fromtimestamp",
    qualname: "datetime._fromtimestamp",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::t, p::Kind::Normal), (S::utc, p::Kind::Normal), (S::tz, p::Kind::Normal)],
};
pub fn datetime_fromtimestamp_433(mut cls: Val, mut timestamp: Val, mut tz: Val) -> R {
    _check_tzinfo_arg(tz.clone())?;
    return Ok(p::call_method(
        &cls,
        S::_fromtimestamp,
        Args::from([timestamp.clone(), Val::Bool(!tz.is_none()), tz.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_fromtimestamp_433__v(a: &mut [Val]) -> R {
    datetime_fromtimestamp_433(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static datetime_fromtimestamp_433__D: p::FnDef = p::FnDef {
    name: "fromtimestamp",
    qualname: "datetime.fromtimestamp",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::timestamp, p::Kind::Normal), (S::tz, p::Kind::Normal)],
};
pub fn datetime_utcfromtimestamp_434(mut cls: Val, mut t: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(130), __k(131)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(p::call_method(&cls, S::_fromtimestamp, Args::from([t.clone(), Val::Bool(true), Val::None]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_utcfromtimestamp_434__v(a: &mut [Val]) -> R {
    datetime_utcfromtimestamp_434(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime_utcfromtimestamp_434__D: p::FnDef = p::FnDef {
    name: "utcfromtimestamp",
    qualname: "datetime.utcfromtimestamp",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::t, p::Kind::Normal)],
};
pub fn datetime_now_435(mut cls: Val, mut tz: Val) -> R {
    let mut t = Val::Unbound;
    t = p::time::time(Args::default())?;
    return Ok(p::call_method(&cls, S::fromtimestamp, Args::from([t.clone(), tz.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_now_435__v(a: &mut [Val]) -> R {
    datetime_now_435(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime_now_435__D: p::FnDef = p::FnDef {
    name: "now",
    qualname: "datetime.now",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::tz, p::Kind::Normal)],
};
pub fn datetime_utcnow_436(mut cls: Val) -> R {
    let mut t = Val::Unbound;
    p::weak::warnings::warn(Args::from([__k(132), __k(131)]).with(S::stacklevel, Val::Int(2i64)))?;
    t = p::time::time(Args::default())?;
    return Ok(p::call_method(&cls, S::_fromtimestamp, Args::from([t.clone(), Val::Bool(true), Val::None]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_utcnow_436__v(a: &mut [Val]) -> R {
    datetime_utcnow_436(std::mem::take(&mut a[0]))
}
static datetime_utcnow_436__D: p::FnDef =
    p::FnDef { name: "utcnow", qualname: "datetime.utcnow", module: __NAME, params: &[(S::cls, p::Kind::Normal)] };
pub fn datetime_combine_437(mut cls: Val, mut date: Val, mut time: Val, mut tzinfo: Val) -> R {
    if !p::isinstance(&date, &__g(16)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(133)]))?);
            return Err(e);
        }
    }
    if !p::isinstance(&time, &__g(22)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(134)]))?);
            return Err(e);
        }
    }
    if p::same(&tzinfo, &Val::Bool(true)) {
        tzinfo = p::attr(&time, S::tzinfo)?;
    }
    return Ok(p::call(
        &cls,
        Args::from([
            p::attr(&date, S::year)?,
            p::attr(&date, S::month)?,
            p::attr(&date, S::day)?,
            p::attr(&time, S::hour)?,
            p::attr(&time, S::minute)?,
            p::attr(&time, S::second)?,
            p::attr(&time, S::microsecond)?,
            tzinfo.clone(),
        ])
        .with(S::fold, p::attr(&time, S::fold)?),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_combine_437__v(a: &mut [Val]) -> R {
    datetime_combine_437(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static datetime_combine_437__D: p::FnDef = p::FnDef {
    name: "combine",
    qualname: "datetime.combine",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::date, p::Kind::Normal),
        (S::time, p::Kind::Normal),
        (S::tzinfo, p::Kind::Normal),
    ],
};
pub fn datetime_fromisoformat_438(mut cls: Val, mut date_string: Val) -> R {
    let mut separator_location = Val::Unbound;
    let mut dstr = Val::Unbound;
    let mut tstr = Val::Unbound;
    let mut date_components = Val::Unbound;
    let mut time_components = Val::Unbound;
    if !p::is_a(&date_string, T::Str) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(94)]))?);
            return Err(e);
        }
    }
    if p::lt(p::len(&date_string)?, 7i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s439_ = String::new();
                    s439_.push_str("Invalid isoformat string: ");
                    p::piece(&mut s439_, &date_string, 'r', "")?;
                    Val::str(s439_)
                }]),
            )?);
            return Err(e);
        }
    }
    let r441_: R<()> = 'try440_: {
        separator_location = p::t!('try440_, _find_isoformat_datetime_separator(date_string.clone()));
        dstr = p::t!('try440_, p::slice(&date_string, &Val::Int(0i64), &separator_location, &Val::None));
        tstr = p::t!('try440_, p::slice(&date_string, &p::t!('try440_, p::add(&separator_location, 1i64)), &Val::None, &Val::None));
        date_components = p::t!('try440_, _parse_isoformat_date(dstr.clone()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r441_ {
        Ok(()) => {}
        Err(e442_) => {
            if e442_.is(T::ValueError) {
                {
                    let e = p::raised_from(
                        p::construct(
                            T::ValueError,
                            Args::from([{
                                let mut s443_ = String::new();
                                s443_.push_str("Invalid isoformat string: ");
                                p::piece(&mut s443_, &date_string, 'r', "")?;
                                Val::str(s443_)
                            }]),
                        )?,
                        Val::None,
                    )
                    .during(&e442_);
                    return Err(e);
                }
            } else {
                return Err(e442_);
            }
        }
    }
    if p::truthy(&tstr)? {
        let r445_: R<()> = 'try444_: {
            time_components = p::t!('try444_, _parse_isoformat_time(tstr.clone()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r445_ {
            Ok(()) => {}
            Err(e446_) => {
                if e446_.is(T::ValueError) {
                    {
                        let e = p::raised_from(
                            p::construct(
                                T::ValueError,
                                Args::from([{
                                    let mut s447_ = String::new();
                                    s447_.push_str("Invalid isoformat string: ");
                                    p::piece(&mut s447_, &date_string, 'r', "")?;
                                    Val::str(s447_)
                                }]),
                            )?,
                            Val::None,
                        )
                        .during(&e446_);
                        return Err(e);
                    }
                } else {
                    return Err(e446_);
                }
            }
        }
    } else {
        time_components = Val::list(vec![Val::Int(0i64), Val::Int(0i64), Val::Int(0i64), Val::Int(0i64), Val::None]);
    }
    return Ok(p::call(&cls, {
        let mut a448_ = Args::default();
        a448_.extend(&p::add(&date_components, &time_components)?)?;
        a448_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_fromisoformat_438__v(a: &mut [Val]) -> R {
    datetime_fromisoformat_438(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime_fromisoformat_438__D: p::FnDef = p::FnDef {
    name: "fromisoformat",
    qualname: "datetime.fromisoformat",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::date_string, p::Kind::Normal)],
};
pub fn datetime_timetuple_449(mut self_: Val) -> R {
    let mut dst = Val::Unbound;
    dst = p::call_method(&self_, S::dst, Args::default())?;
    if dst.is_none() {
        dst = Val::Int((-1i64));
    } else {
        if p::truthy(&dst)? {
            dst = Val::Int(1i64);
        } else {
            dst = Val::Int(0i64);
        }
    }
    return Ok(_build_struct_time(
        p::attr(&self_, S::year)?,
        p::attr(&self_, S::month)?,
        p::attr(&self_, S::day)?,
        p::attr(&self_, S::hour)?,
        p::attr(&self_, S::minute)?,
        p::attr(&self_, S::second)?,
        dst.clone(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_timetuple_449__v(a: &mut [Val]) -> R {
    datetime_timetuple_449(std::mem::take(&mut a[0]))
}
static datetime_timetuple_449__D: p::FnDef = p::FnDef {
    name: "timetuple",
    qualname: "datetime.timetuple",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static datetime__mktime_local_451__D: p::FnDef = p::FnDef {
    name: "local",
    qualname: "datetime._mktime.<locals>.local",
    module: __NAME,
    params: &[(S::u, p::Kind::Normal)],
};
pub fn datetime__mktime_450(mut self_: Val) -> R {
    let mut epoch = Val::Unbound;
    let mut max_fold_seconds = Val::Unbound;
    let mut t = Val::Unbound;
    let mut local = Val::Unbound;
    let mut a = Val::Unbound;
    let mut u1 = Val::Unbound;
    let mut t1 = Val::Unbound;
    let mut u2 = Val::Unbound;
    let mut b = Val::Unbound;
    let mut t2 = Val::Unbound;
    epoch = p::call(&__g(23)?, Args::from([Val::Int(1970i64), Val::Int(1i64), Val::Int(1i64)]))?;
    max_fold_seconds = Val::Int(86400i64);
    t = p::floordiv(&p::sub(&self_, &epoch)?, &p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(1i64)]))?)?;
    local = {
        let epoch = epoch.clone();
        p::Func::closure(
            &datetime__mktime_local_451__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut epoch = epoch.clone();
                let mut u = std::mem::take(&mut a__[0]);
                let mut y = Val::Unbound;
                let mut m = Val::Unbound;
                let mut d = Val::Unbound;
                let mut hh = Val::Unbound;
                let mut mm = Val::Unbound;
                let mut ss = Val::Unbound;
                let t452_ =
                    p::slice(&p::time::localtime(Args::from([u.clone()]))?, &Val::None, &Val::Int(6i64), &Val::None)?;
                let [t453_, t454_, t455_, t456_, t457_, t458_] = p::unpack::<6>(&t452_)?;
                y = t453_;
                m = t454_;
                d = t455_;
                hh = t456_;
                mm = t457_;
                ss = t458_;
                return Ok(p::floordiv(
                    &p::sub(
                        &p::call(
                            &__g(23)?,
                            Args::from([y.clone(), m.clone(), d.clone(), hh.clone(), mm.clone(), ss.clone()]),
                        )?,
                        &epoch,
                    )?,
                    &p::call(&__g(14)?, Args::from([Val::Int(0i64), Val::Int(1i64)]))?,
                )?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    a = p::sub(&p::call(&local, Args::from([t.clone()]))?, &t)?;
    u1 = p::sub(&t, &a)?;
    t1 = p::call(&local, Args::from([u1.clone()]))?;
    if p::eq(&t1, &t)? {
        u2 = p::add(
            &u1,
            &p::getitem(
                &Val::tuple([p::neg(&max_fold_seconds)?, max_fold_seconds.clone()]),
                &p::attr(&self_, S::fold)?,
            )?,
        )?;
        b = p::sub(&p::call(&local, Args::from([u2.clone()]))?, &u2)?;
        if p::eq(&a, &b)? {
            return Ok(u1.clone());
        }
    } else {
        b = p::sub(&t1, &u1)?;
        if !p::ne(&a, &b)? {
            return Err(p::exc(T::AssertionError, ""));
        }
    }
    u2 = p::sub(&t, &b)?;
    t2 = p::call(&local, Args::from([u2.clone()]))?;
    if p::eq(&t2, &t)? {
        return Ok(u2.clone());
    }
    if p::eq(&t1, &t)? {
        return Ok(u1.clone());
    }
    return Ok(p::call(
        &p::getitem(&Val::tuple([__k(135), __k(136)]), &p::attr(&self_, S::fold)?)?,
        Args::from([u1.clone(), u2.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime__mktime_450__v(a: &mut [Val]) -> R {
    datetime__mktime_450(std::mem::take(&mut a[0]))
}
static datetime__mktime_450__D: p::FnDef =
    p::FnDef { name: "_mktime", qualname: "datetime._mktime", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_timestamp_459(mut self_: Val) -> R {
    let mut s = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        s = p::call_method(&self_, S::_mktime, Args::default())?;
        return Ok(p::add(&s, &p::div(&p::attr(&self_, S::microsecond)?, 1000000.0f64)?)?);
    } else {
        return Ok(p::call_method(&p::sub(&self_, &__g(26)?)?, S::total_seconds, Args::default())?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_timestamp_459__v(a: &mut [Val]) -> R {
    datetime_timestamp_459(std::mem::take(&mut a[0]))
}
static datetime_timestamp_459__D: p::FnDef = p::FnDef {
    name: "timestamp",
    qualname: "datetime.timestamp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime_utctimetuple_460(mut self_: Val) -> R {
    let mut offset = Val::Unbound;
    let mut y = Val::Unbound;
    let mut m = Val::Unbound;
    let mut d = Val::Unbound;
    let mut hh = Val::Unbound;
    let mut mm = Val::Unbound;
    let mut ss = Val::Unbound;
    offset = p::call_method(&self_, S::utcoffset, Args::default())?;
    if p::truthy(&offset)? {
        p::augment(p::Op::Sub, offset.clone(), &mut self_)?;
    }
    let t461_ = p::attr(&self_, S::year)?;
    let t462_ = p::attr(&self_, S::month)?;
    let t463_ = p::attr(&self_, S::day)?;
    y = t461_;
    m = t462_;
    d = t463_;
    let t464_ = p::attr(&self_, S::hour)?;
    let t465_ = p::attr(&self_, S::minute)?;
    let t466_ = p::attr(&self_, S::second)?;
    hh = t464_;
    mm = t465_;
    ss = t466_;
    return Ok(_build_struct_time(
        y.clone(),
        m.clone(),
        d.clone(),
        hh.clone(),
        mm.clone(),
        ss.clone(),
        Val::Int(0i64),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_utctimetuple_460__v(a: &mut [Val]) -> R {
    datetime_utctimetuple_460(std::mem::take(&mut a[0]))
}
static datetime_utctimetuple_460__D: p::FnDef = p::FnDef {
    name: "utctimetuple",
    qualname: "datetime.utctimetuple",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime_date_467(mut self_: Val) -> R {
    return Ok(p::call(
        &__g(15)?,
        Args::from([p::attr(&self_, S::_year)?, p::attr(&self_, S::_month)?, p::attr(&self_, S::_day)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_date_467__v(a: &mut [Val]) -> R {
    datetime_date_467(std::mem::take(&mut a[0]))
}
static datetime_date_467__D: p::FnDef =
    p::FnDef { name: "date", qualname: "datetime.date", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_time_468(mut self_: Val) -> R {
    return Ok(p::call(
        &__g(21)?,
        Args::from([
            p::attr(&self_, S::hour)?,
            p::attr(&self_, S::minute)?,
            p::attr(&self_, S::second)?,
            p::attr(&self_, S::microsecond)?,
        ])
        .with(S::fold, p::attr(&self_, S::fold)?),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_time_468__v(a: &mut [Val]) -> R {
    datetime_time_468(std::mem::take(&mut a[0]))
}
static datetime_time_468__D: p::FnDef =
    p::FnDef { name: "time", qualname: "datetime.time", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_timetz_469(mut self_: Val) -> R {
    return Ok(p::call(
        &__g(21)?,
        Args::from([
            p::attr(&self_, S::hour)?,
            p::attr(&self_, S::minute)?,
            p::attr(&self_, S::second)?,
            p::attr(&self_, S::microsecond)?,
            p::attr(&self_, S::_tzinfo)?,
        ])
        .with(S::fold, p::attr(&self_, S::fold)?),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_timetz_469__v(a: &mut [Val]) -> R {
    datetime_timetz_469(std::mem::take(&mut a[0]))
}
static datetime_timetz_469__D: p::FnDef =
    p::FnDef { name: "timetz", qualname: "datetime.timetz", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_replace_470(
    mut self_: Val,
    mut year: Val,
    mut month: Val,
    mut day: Val,
    mut hour: Val,
    mut minute: Val,
    mut second: Val,
    mut microsecond: Val,
    mut tzinfo: Val,
    mut fold: Val,
) -> R {
    if year.is_none() {
        year = p::attr(&self_, S::year)?;
    }
    if month.is_none() {
        month = p::attr(&self_, S::month)?;
    }
    if day.is_none() {
        day = p::attr(&self_, S::day)?;
    }
    if hour.is_none() {
        hour = p::attr(&self_, S::hour)?;
    }
    if minute.is_none() {
        minute = p::attr(&self_, S::minute)?;
    }
    if second.is_none() {
        second = p::attr(&self_, S::second)?;
    }
    if microsecond.is_none() {
        microsecond = p::attr(&self_, S::microsecond)?;
    }
    if p::same(&tzinfo, &Val::Bool(true)) {
        tzinfo = p::attr(&self_, S::tzinfo)?;
    }
    if fold.is_none() {
        fold = p::attr(&self_, S::fold)?;
    }
    return Ok(p::call(
        &Val::Class(p::class_of(&self_)),
        Args::from([
            year.clone(),
            month.clone(),
            day.clone(),
            hour.clone(),
            minute.clone(),
            second.clone(),
            microsecond.clone(),
            tzinfo.clone(),
        ])
        .with(S::fold, fold.clone()),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_replace_470__v(a: &mut [Val]) -> R {
    datetime_replace_470(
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
static datetime_replace_470__D: p::FnDef = p::FnDef {
    name: "replace",
    qualname: "datetime.replace",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::year, p::Kind::Normal),
        (S::month, p::Kind::Normal),
        (S::day, p::Kind::Normal),
        (S::hour, p::Kind::Normal),
        (S::minute, p::Kind::Normal),
        (S::second, p::Kind::Normal),
        (S::microsecond, p::Kind::Normal),
        (S::tzinfo, p::Kind::Normal),
        (S::fold, p::Kind::KeywordOnly),
    ],
};
pub fn datetime__local_timezone_471(mut self_: Val) -> R {
    let mut ts = Val::Unbound;
    let mut ts2 = Val::Unbound;
    let mut localtm = Val::Unbound;
    let mut local = Val::Unbound;
    let mut gmtoff = Val::Unbound;
    let mut zone = Val::Unbound;
    if p::attr(&self_, S::tzinfo)?.is_none() {
        ts = p::call_method(&self_, S::_mktime, Args::default())?;
        ts2 = p::call_method(
            &p::call_method(
                &self_,
                S::replace,
                Args::default().with(S::fold, p::sub(1i64, &p::attr(&self_, S::fold)?)?),
            )?,
            S::_mktime,
            Args::default(),
        )?;
        if p::ne(&ts2, &ts)? {
            if p::eq(&p::gt_v(&ts2, &ts)?, &p::attr(&self_, S::fold)?)? {
                ts = ts2.clone();
            }
        }
    } else {
        ts = p::floordiv(
            &p::sub(&self_, &__g(26)?)?,
            &p::call(&__g(14)?, Args::default().with(S::seconds, Val::Int(1i64)))?,
        )?;
    }
    localtm = p::time::localtime(Args::from([ts.clone()]))?;
    local = p::call(&__g(23)?, {
        let mut a472_ = Args::default();
        a472_.extend(&p::slice(&localtm, &Val::None, &Val::Int(6i64), &Val::None)?)?;
        a472_
    })?;
    gmtoff = p::attr(&localtm, S::tm_gmtoff)?;
    zone = p::attr(&localtm, S::tm_zone)?;
    return Ok(p::call(
        &__g(24)?,
        Args::from([p::call(&__g(14)?, Args::default().with(S::seconds, gmtoff.clone()))?, zone.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime__local_timezone_471__v(a: &mut [Val]) -> R {
    datetime__local_timezone_471(std::mem::take(&mut a[0]))
}
static datetime__local_timezone_471__D: p::FnDef = p::FnDef {
    name: "_local_timezone",
    qualname: "datetime._local_timezone",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime_astimezone_473(mut self_: Val, mut tz: Val) -> R {
    let mut mytz = Val::Unbound;
    let mut myoffset = Val::Unbound;
    let mut utc = Val::Unbound;
    if tz.is_none() {
        tz = p::call_method(&self_, S::_local_timezone, Args::default())?;
    } else {
        if !p::isinstance(&tz, &__g(17)?)? {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(137)]))?);
                return Err(e);
            }
        }
    }
    mytz = p::attr(&self_, S::tzinfo)?;
    if mytz.is_none() {
        mytz = p::call_method(&self_, S::_local_timezone, Args::default())?;
        myoffset = p::call_method(&mytz, S::utcoffset, Args::from([self_.clone()]))?;
    } else {
        myoffset = p::call_method(&mytz, S::utcoffset, Args::from([self_.clone()]))?;
        if myoffset.is_none() {
            mytz = p::call_method(
                &p::call_method(&self_, S::replace, Args::default().with(S::tzinfo, Val::None))?,
                S::_local_timezone,
                Args::default(),
            )?;
            myoffset = p::call_method(&mytz, S::utcoffset, Args::from([self_.clone()]))?;
        }
    }
    if p::same(&tz, &mytz) {
        return Ok(self_.clone());
    }
    utc = p::call_method(&p::sub(&self_, &myoffset)?, S::replace, Args::default().with(S::tzinfo, tz.clone()))?;
    return Ok(p::call_method(&tz, S::fromutc, Args::from([utc.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_astimezone_473__v(a: &mut [Val]) -> R {
    datetime_astimezone_473(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime_astimezone_473__D: p::FnDef = p::FnDef {
    name: "astimezone",
    qualname: "datetime.astimezone",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tz, p::Kind::Normal)],
};
pub fn datetime_ctime_474(mut self_: Val) -> R {
    let mut weekday = Val::Unbound;
    weekday = {
        let t475_ = p::modulo(&p::call_method(&self_, S::toordinal, Args::default())?, 7i64)?;
        if !p::truthy(&t475_)? { Val::Int(7i64) } else { t475_ }
    };
    return Ok(p::modulo(
        &__k(138),
        &Val::tuple([
            p::getitem(&__g(12)?, &weekday)?,
            p::getitem(&__g(11)?, &p::attr(&self_, S::_month)?)?,
            p::attr(&self_, S::_day)?,
            p::attr(&self_, S::_hour)?,
            p::attr(&self_, S::_minute)?,
            p::attr(&self_, S::_second)?,
            p::attr(&self_, S::_year)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_ctime_474__v(a: &mut [Val]) -> R {
    datetime_ctime_474(std::mem::take(&mut a[0]))
}
static datetime_ctime_474__D: p::FnDef =
    p::FnDef { name: "ctime", qualname: "datetime.ctime", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_isoformat_476(mut self_: Val, mut sep: Val, mut timespec: Val) -> R {
    let mut s = Val::Unbound;
    let mut off = Val::Unbound;
    let mut tz = Val::Unbound;
    s = p::add(
        &p::modulo(
            &__k(139),
            &Val::tuple([
                p::attr(&self_, S::_year)?,
                p::attr(&self_, S::_month)?,
                p::attr(&self_, S::_day)?,
                sep.clone(),
            ]),
        )?,
        &_format_time(
            p::attr(&self_, S::_hour)?,
            p::attr(&self_, S::_minute)?,
            p::attr(&self_, S::_second)?,
            p::attr(&self_, S::_microsecond)?,
            timespec.clone(),
        )?,
    )?;
    off = p::call_method(&self_, S::utcoffset, Args::default())?;
    tz = _format_offset(off.clone(), __k(44))?;
    if p::truthy(&tz)? {
        p::augment(p::Op::Add, tz.clone(), &mut s)?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_isoformat_476__v(a: &mut [Val]) -> R {
    datetime_isoformat_476(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static datetime_isoformat_476__D: p::FnDef = p::FnDef {
    name: "isoformat",
    qualname: "datetime.isoformat",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sep, p::Kind::Normal), (S::timespec, p::Kind::Normal)],
};
pub fn datetime___repr___477(mut self_: Val) -> R {
    let mut L = Val::Unbound;
    let mut s = Val::Unbound;
    L = Val::list(vec![
        p::attr(&self_, S::_year)?,
        p::attr(&self_, S::_month)?,
        p::attr(&self_, S::_day)?,
        p::attr(&self_, S::_hour)?,
        p::attr(&self_, S::_minute)?,
        p::attr(&self_, S::_second)?,
        p::attr(&self_, S::_microsecond)?,
    ]);
    if p::eq(&p::at(&L, (-1i64))?, 0i64)? {
        p::delitem(&L, &Val::Int((-1i64)))?;
    }
    if p::eq(&p::at(&L, (-1i64))?, 0i64)? {
        p::delitem(&L, &Val::Int((-1i64)))?;
    }
    s = p::modulo(
        &__k(82),
        &Val::tuple([
            _get_class_module(self_.clone())?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
            p::strs::join(", ", &p::call(&__k(55), Args::from([__k(140), L.clone()]))?)?,
        ]),
    )?;
    if !p::attr(&self_, S::_tzinfo)?.is_none() {
        if !p::eq_str(&p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?, ")")? {
            return Err(p::exc(T::AssertionError, ""));
        }
        s = p::add(
            &p::add(
                &p::slice(&s, &Val::None, &Val::Int((-1i64)), &Val::None)?,
                &p::modulo(&__k(117), &p::attr(&self_, S::_tzinfo)?)?,
            )?,
            &__k(118),
        )?;
    }
    if p::truthy(&p::attr(&self_, S::_fold)?)? {
        if !p::eq_str(&p::slice(&s, &Val::Int((-1i64)), &Val::None, &Val::None)?, ")")? {
            return Err(p::exc(T::AssertionError, ""));
        }
        s = p::add(&p::slice(&s, &Val::None, &Val::Int((-1i64)), &Val::None)?, &__k(119))?;
    }
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___repr___477__v(a: &mut [Val]) -> R {
    datetime___repr___477(std::mem::take(&mut a[0]))
}
static datetime___repr___477__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "datetime.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime___str___478(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::isoformat, Args::default().with(S::sep, __k(141)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___str___478__v(a: &mut [Val]) -> R {
    datetime___str___478(std::mem::take(&mut a[0]))
}
static datetime___str___478__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "datetime.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_strptime_479(mut cls: Val, mut date_string: Val, mut format: Val) -> R {
    return Ok(p::call(&__k(142), Args::from([cls.clone(), date_string.clone(), format.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_strptime_479__v(a: &mut [Val]) -> R {
    datetime_strptime_479(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static datetime_strptime_479__D: p::FnDef = p::FnDef {
    name: "strptime",
    qualname: "datetime.strptime",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::date_string, p::Kind::Normal), (S::format, p::Kind::Normal)],
};
pub fn datetime_utcoffset_480(mut self_: Val) -> R {
    let mut offset = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    offset = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::utcoffset, Args::from([self_.clone()]))?;
    _check_utc_offset(__k(122), offset.clone())?;
    return Ok(offset.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_utcoffset_480__v(a: &mut [Val]) -> R {
    datetime_utcoffset_480(std::mem::take(&mut a[0]))
}
static datetime_utcoffset_480__D: p::FnDef = p::FnDef {
    name: "utcoffset",
    qualname: "datetime.utcoffset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime_tzname_481(mut self_: Val) -> R {
    let mut name = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    name = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::tzname, Args::from([self_.clone()]))?;
    _check_tzname(name.clone())?;
    return Ok(name.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_tzname_481__v(a: &mut [Val]) -> R {
    datetime_tzname_481(std::mem::take(&mut a[0]))
}
static datetime_tzname_481__D: p::FnDef =
    p::FnDef { name: "tzname", qualname: "datetime.tzname", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime_dst_482(mut self_: Val) -> R {
    let mut offset = Val::Unbound;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::None);
    }
    offset = p::call_method(&p::attr(&self_, S::_tzinfo)?, S::dst, Args::from([self_.clone()]))?;
    _check_utc_offset(__k(123), offset.clone())?;
    return Ok(offset.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime_dst_482__v(a: &mut [Val]) -> R {
    datetime_dst_482(std::mem::take(&mut a[0]))
}
static datetime_dst_482__D: p::FnDef =
    p::FnDef { name: "dst", qualname: "datetime.dst", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn datetime___eq___483(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(23)?)? {
        return Ok(p::eq_v(
            &p::call_method(&self_, S::_cmp, Args::from([other.clone()]).with(S::allow_mixed, Val::Bool(true)))?,
            0i64,
        )?);
    } else {
        if !p::isinstance(&other, &__g(15)?)? {
            return Ok(Val::NotImplemented);
        } else {
            return Ok(Val::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___eq___483__v(a: &mut [Val]) -> R {
    datetime___eq___483(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___eq___483__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "datetime.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___le___484(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(23)?)? {
        return Ok(p::le_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        if !p::isinstance(&other, &__g(15)?)? {
            return Ok(Val::NotImplemented);
        } else {
            _cmperror(self_.clone(), other.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___le___484__v(a: &mut [Val]) -> R {
    datetime___le___484(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___le___484__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "datetime.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___lt___485(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(23)?)? {
        return Ok(p::lt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        if !p::isinstance(&other, &__g(15)?)? {
            return Ok(Val::NotImplemented);
        } else {
            _cmperror(self_.clone(), other.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___lt___485__v(a: &mut [Val]) -> R {
    datetime___lt___485(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___lt___485__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "datetime.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___ge___486(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(23)?)? {
        return Ok(p::ge_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        if !p::isinstance(&other, &__g(15)?)? {
            return Ok(Val::NotImplemented);
        } else {
            _cmperror(self_.clone(), other.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___ge___486__v(a: &mut [Val]) -> R {
    datetime___ge___486(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___ge___486__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "datetime.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___gt___487(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(23)?)? {
        return Ok(p::gt_v(&p::call_method(&self_, S::_cmp, Args::from([other.clone()]))?, 0i64)?);
    } else {
        if !p::isinstance(&other, &__g(15)?)? {
            return Ok(Val::NotImplemented);
        } else {
            _cmperror(self_.clone(), other.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___gt___487__v(a: &mut [Val]) -> R {
    datetime___gt___487(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___gt___487__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "datetime.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime__cmp_488(mut self_: Val, mut other: Val, mut allow_mixed: Val) -> R {
    let mut mytz = Val::Unbound;
    let mut ottz = Val::Unbound;
    let mut myoff = Val::Unbound;
    let mut otoff = Val::Unbound;
    let mut base_compare = Val::Unbound;
    let mut diff = Val::Unbound;
    if !p::isinstance(&other, &__g(23)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    mytz = p::attr(&self_, S::_tzinfo)?;
    ottz = p::attr(&other, S::_tzinfo)?;
    let t489_ = Val::None;
    myoff = t489_.clone();
    otoff = t489_;
    if p::same(&mytz, &ottz) {
        base_compare = Val::Bool(true);
    } else {
        myoff = p::call_method(&self_, S::utcoffset, Args::default())?;
        otoff = p::call_method(&other, S::utcoffset, Args::default())?;
        if p::truthy(&allow_mixed)? {
            if p::ne(
                &myoff,
                &p::call_method(
                    &p::call_method(
                        &self_,
                        S::replace,
                        Args::default().with(S::fold, Val::Bool(!p::truthy(&p::attr(&self_, S::fold)?)?)),
                    )?,
                    S::utcoffset,
                    Args::default(),
                )?,
            )? {
                return Ok(Val::Int(2i64));
            }
            if p::ne(
                &otoff,
                &p::call_method(
                    &p::call_method(
                        &other,
                        S::replace,
                        Args::default().with(S::fold, Val::Bool(!p::truthy(&p::attr(&other, S::fold)?)?)),
                    )?,
                    S::utcoffset,
                    Args::default(),
                )?,
            )? {
                return Ok(Val::Int(2i64));
            }
        }
        base_compare = p::eq_v(&myoff, &otoff)?;
    }
    if p::truthy(&base_compare)? {
        return Ok(_cmp(
            Val::tuple([
                p::attr(&self_, S::_year)?,
                p::attr(&self_, S::_month)?,
                p::attr(&self_, S::_day)?,
                p::attr(&self_, S::_hour)?,
                p::attr(&self_, S::_minute)?,
                p::attr(&self_, S::_second)?,
                p::attr(&self_, S::_microsecond)?,
            ]),
            Val::tuple([
                p::attr(&other, S::_year)?,
                p::attr(&other, S::_month)?,
                p::attr(&other, S::_day)?,
                p::attr(&other, S::_hour)?,
                p::attr(&other, S::_minute)?,
                p::attr(&other, S::_second)?,
                p::attr(&other, S::_microsecond)?,
            ]),
        )?);
    }
    if (myoff.is_none() || otoff.is_none()) {
        if p::truthy(&allow_mixed)? {
            return Ok(Val::Int(2i64));
        } else {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(143)]))?);
                return Err(e);
            }
        }
    }
    diff = p::sub(&self_, &other)?;
    if p::lt(&p::attr(&diff, S::days)?, 0i64)? {
        return Ok(Val::Int((-1i64)));
    }
    return Ok({
        let t491_ = {
            let t490_ = diff.clone();
            if p::truthy(&t490_)? { Val::Int(1i64) } else { t490_ }
        };
        if !p::truthy(&t491_)? { Val::Int(0i64) } else { t491_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime__cmp_488__v(a: &mut [Val]) -> R {
    datetime__cmp_488(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static datetime__cmp_488__D: p::FnDef = p::FnDef {
    name: "_cmp",
    qualname: "datetime._cmp",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal), (S::allow_mixed, p::Kind::Normal)],
};
pub fn datetime___add___492(mut self_: Val, mut other: Val) -> R {
    let mut delta = Val::Unbound;
    let mut hour = Val::Unbound;
    let mut rem = Val::Unbound;
    let mut minute = Val::Unbound;
    let mut second = Val::Unbound;
    if !p::isinstance(&other, &__g(14)?)? {
        return Ok(Val::NotImplemented);
    }
    delta = p::call(
        &__g(14)?,
        Args::from([p::call_method(&self_, S::toordinal, Args::default())?])
            .with(S::hours, p::attr(&self_, S::_hour)?)
            .with(S::minutes, p::attr(&self_, S::_minute)?)
            .with(S::seconds, p::attr(&self_, S::_second)?)
            .with(S::microseconds, p::attr(&self_, S::_microsecond)?),
    )?;
    p::augment(p::Op::Add, other.clone(), &mut delta)?;
    let t493_ = p::call(&__k(4), Args::from([p::attr(&delta, S::seconds)?, Val::Int(3600i64)]))?;
    let [t494_, t495_] = p::unpack::<2>(&t493_)?;
    hour = t494_;
    rem = t495_;
    let t496_ = p::call(&__k(4), Args::from([rem.clone(), Val::Int(60i64)]))?;
    let [t497_, t498_] = p::unpack::<2>(&t496_)?;
    minute = t497_;
    second = t498_;
    if ({
        let t499_ = 0i64;
        let t500_ = p::attr(&delta, S::days)?;
        if !p::lt(t499_, &t500_)? { false } else { p::le(&t500_, &__g(3)?)? }
    }) {
        return Ok(p::call_method(
            &Val::Class(p::class_of(&self_)),
            S::combine,
            Args::from([
                p::call_method(&__g(15)?, S::fromordinal, Args::from([p::attr(&delta, S::days)?]))?,
                p::call(
                    &__g(21)?,
                    Args::from([hour.clone(), minute.clone(), second.clone(), p::attr(&delta, S::microseconds)?])
                        .with(S::tzinfo, p::attr(&self_, S::_tzinfo)?),
                )?,
            ]),
        )?);
    }
    {
        let e = p::raised(p::construct(T::OverflowError, Args::from([__k(99)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___add___492__v(a: &mut [Val]) -> R {
    datetime___add___492(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___add___492__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "datetime.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___sub___501(mut self_: Val, mut other: Val) -> R {
    let mut days1 = Val::Unbound;
    let mut days2 = Val::Unbound;
    let mut secs1 = Val::Unbound;
    let mut secs2 = Val::Unbound;
    let mut base = Val::Unbound;
    let mut myoff = Val::Unbound;
    let mut otoff = Val::Unbound;
    if !p::isinstance(&other, &__g(23)?)? {
        if p::isinstance(&other, &__g(14)?)? {
            return Ok(p::add(&self_, &p::neg(&other)?)?);
        }
        return Ok(Val::NotImplemented);
    }
    days1 = p::call_method(&self_, S::toordinal, Args::default())?;
    days2 = p::call_method(&other, S::toordinal, Args::default())?;
    secs1 = p::add(
        &p::add(&p::attr(&self_, S::_second)?, &p::mul(&p::attr(&self_, S::_minute)?, 60i64)?)?,
        &p::mul(&p::attr(&self_, S::_hour)?, 3600i64)?,
    )?;
    secs2 = p::add(
        &p::add(&p::attr(&other, S::_second)?, &p::mul(&p::attr(&other, S::_minute)?, 60i64)?)?,
        &p::mul(&p::attr(&other, S::_hour)?, 3600i64)?,
    )?;
    base = p::call(
        &__g(14)?,
        Args::from([
            p::sub(&days1, &days2)?,
            p::sub(&secs1, &secs2)?,
            p::sub(&p::attr(&self_, S::_microsecond)?, &p::attr(&other, S::_microsecond)?)?,
        ]),
    )?;
    if p::same(&p::attr(&self_, S::_tzinfo)?, &p::attr(&other, S::_tzinfo)?) {
        return Ok(base.clone());
    }
    myoff = p::call_method(&self_, S::utcoffset, Args::default())?;
    otoff = p::call_method(&other, S::utcoffset, Args::default())?;
    if p::eq(&myoff, &otoff)? {
        return Ok(base.clone());
    }
    if (myoff.is_none() || otoff.is_none()) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(144)]))?);
            return Err(e);
        }
    }
    return Ok(p::sub(&p::add(&base, &otoff)?, &myoff)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___sub___501__v(a: &mut [Val]) -> R {
    datetime___sub___501(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___sub___501__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "datetime.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn datetime___hash___502(mut self_: Val) -> R {
    let mut t = Val::Unbound;
    let mut tzoff = Val::Unbound;
    let mut days = Val::Unbound;
    let mut seconds = Val::Unbound;
    if p::eq(&p::attr(&self_, S::_hashcode)?, (-1i64))? {
        if p::truthy(&p::attr(&self_, S::fold)?)? {
            t = p::call_method(&self_, S::replace, Args::default().with(S::fold, Val::Int(0i64)))?;
        } else {
            t = self_.clone();
        }
        tzoff = p::call_method(&t, S::utcoffset, Args::default())?;
        if tzoff.is_none() {
            let t503_ = Val::Int(p::hash_of(&p::at(&p::call_method(&t, S::_getstate, Args::default())?, 0i64)?)?);
            p::set_attr(&self_, S::_hashcode, t503_)?;
        } else {
            days = _ymd2ord(p::attr(&self_, S::year)?, p::attr(&self_, S::month)?, p::attr(&self_, S::day)?)?;
            seconds = p::add(
                &p::add(&p::mul(&p::attr(&self_, S::hour)?, 3600i64)?, &p::mul(&p::attr(&self_, S::minute)?, 60i64)?)?,
                &p::attr(&self_, S::second)?,
            )?;
            let t504_ = Val::Int(p::hash_of(&p::sub(
                &p::call(&__g(14)?, Args::from([days.clone(), seconds.clone(), p::attr(&self_, S::microsecond)?]))?,
                &tzoff,
            )?)?);
            p::set_attr(&self_, S::_hashcode, t504_)?;
        }
    }
    return Ok(p::attr(&self_, S::_hashcode)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___hash___502__v(a: &mut [Val]) -> R {
    datetime___hash___502(std::mem::take(&mut a[0]))
}
static datetime___hash___502__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "datetime.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn datetime__getstate_505(mut self_: Val, mut protocol: Val) -> R {
    let mut yhi = Val::Unbound;
    let mut ylo = Val::Unbound;
    let mut us2 = Val::Unbound;
    let mut us3 = Val::Unbound;
    let mut us1 = Val::Unbound;
    let mut m = Val::Unbound;
    let mut basestate = Val::Unbound;
    let t506_ = p::call(&__k(4), Args::from([p::attr(&self_, S::_year)?, Val::Int(256i64)]))?;
    let [t507_, t508_] = p::unpack::<2>(&t506_)?;
    yhi = t507_;
    ylo = t508_;
    let t509_ = p::call(&__k(4), Args::from([p::attr(&self_, S::_microsecond)?, Val::Int(256i64)]))?;
    let [t510_, t511_] = p::unpack::<2>(&t509_)?;
    us2 = t510_;
    us3 = t511_;
    let t512_ = p::call(&__k(4), Args::from([us2.clone(), Val::Int(256i64)]))?;
    let [t513_, t514_] = p::unpack::<2>(&t512_)?;
    us1 = t513_;
    us2 = t514_;
    m = p::attr(&self_, S::_month)?;
    if (p::truthy(&p::attr(&self_, S::_fold)?)? && p::gt(&protocol, 3i64)?) {
        p::augment(p::Op::Add, Val::Int(128i64), &mut m)?;
    }
    basestate = p::construct(
        T::Bytes,
        Args::from([Val::list(vec![
            yhi.clone(),
            ylo.clone(),
            m.clone(),
            p::attr(&self_, S::_day)?,
            p::attr(&self_, S::_hour)?,
            p::attr(&self_, S::_minute)?,
            p::attr(&self_, S::_second)?,
            us1.clone(),
            us2.clone(),
            us3.clone(),
        ])]),
    )?;
    if p::attr(&self_, S::_tzinfo)?.is_none() {
        return Ok(Val::tuple([basestate.clone()]));
    } else {
        return Ok(Val::tuple([basestate.clone(), p::attr(&self_, S::_tzinfo)?]));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime__getstate_505__v(a: &mut [Val]) -> R {
    datetime__getstate_505(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime__getstate_505__D: p::FnDef = p::FnDef {
    name: "_getstate",
    qualname: "datetime._getstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::protocol, p::Kind::Normal)],
};
pub fn datetime___setstate_515(mut self_: Val, mut string: Val, mut tzinfo: Val) -> R {
    let mut yhi = Val::Unbound;
    let mut ylo = Val::Unbound;
    let mut m = Val::Unbound;
    let mut us1 = Val::Unbound;
    let mut us2 = Val::Unbound;
    let mut us3 = Val::Unbound;
    if (!tzinfo.is_none() && !p::isinstance(&tzinfo, &__g(20)?)?) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(124)]))?);
            return Err(e);
        }
    }
    let t516_ = string.clone();
    let [t517_, t518_, t519_, t520_, t521_, t522_, t523_, t524_, t525_, t526_] = p::unpack::<10>(&t516_)?;
    yhi = t517_;
    ylo = t518_;
    m = t519_;
    p::set_attr(&self_, S::_day, t520_)?;
    p::set_attr(&self_, S::_hour, t521_)?;
    p::set_attr(&self_, S::_minute, t522_)?;
    p::set_attr(&self_, S::_second, t523_)?;
    us1 = t524_;
    us2 = t525_;
    us3 = t526_;
    if p::gt(&m, 127i64)? {
        let t527_ = Val::Int(1i64);
        p::set_attr(&self_, S::_fold, t527_)?;
        let t528_ = p::sub(&m, 128i64)?;
        p::set_attr(&self_, S::_month, t528_)?;
    } else {
        let t529_ = Val::Int(0i64);
        p::set_attr(&self_, S::_fold, t529_)?;
        let t530_ = m.clone();
        p::set_attr(&self_, S::_month, t530_)?;
    }
    let t531_ = p::add(&p::mul(&yhi, 256i64)?, &ylo)?;
    p::set_attr(&self_, S::_year, t531_)?;
    let t532_ = p::bitor(&p::shl(&p::bitor(&p::shl(&us1, 8i64)?, &us2)?, 8i64)?, &us3)?;
    p::set_attr(&self_, S::_microsecond, t532_)?;
    let t533_ = tzinfo.clone();
    p::set_attr(&self_, S::_tzinfo, t533_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___setstate_515__v(a: &mut [Val]) -> R {
    datetime___setstate_515(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static datetime___setstate_515__D: p::FnDef = p::FnDef {
    name: "__setstate",
    qualname: "datetime.__setstate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal), (S::tzinfo, p::Kind::Normal)],
};
pub fn datetime___reduce_ex___534(mut self_: Val, mut protocol: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::__class__)?,
        p::call_method(&self_, S::_getstate, Args::from([protocol.clone()]))?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___reduce_ex___534__v(a: &mut [Val]) -> R {
    datetime___reduce_ex___534(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static datetime___reduce_ex___534__D: p::FnDef = p::FnDef {
    name: "__reduce_ex__",
    qualname: "datetime.__reduce_ex__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::protocol, p::Kind::Normal)],
};
pub fn datetime___reduce___535(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::__reduce_ex__, Args::from([Val::Int(2i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn datetime___reduce___535__v(a: &mut [Val]) -> R {
    datetime___reduce___535(std::mem::take(&mut a[0]))
}
static datetime___reduce___535__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "datetime.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _isoweek1monday(mut year: Val) -> R {
    let mut THURSDAY = Val::Unbound;
    let mut firstday = Val::Unbound;
    let mut firstweekday = Val::Unbound;
    let mut week1monday = Val::Unbound;
    THURSDAY = Val::Int(3i64);
    firstday = _ymd2ord(year.clone(), Val::Int(1i64), Val::Int(1i64))?;
    firstweekday = p::modulo(&p::add(&firstday, 6i64)?, 7i64)?;
    week1monday = p::sub(&firstday, &firstweekday)?;
    if p::gt(&firstweekday, &THURSDAY)? {
        p::augment(p::Op::Add, Val::Int(7i64), &mut week1monday)?;
    }
    return Ok(week1monday.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _isoweek1monday__v(a: &mut [Val]) -> R {
    _isoweek1monday(std::mem::take(&mut a[0]))
}
static _isoweek1monday__D: p::FnDef = p::FnDef {
    name: "_isoweek1monday",
    qualname: "_isoweek1monday",
    module: __NAME,
    params: &[(S::year, p::Kind::Normal)],
};
pub fn _isoweek1monday__f() -> Val {
    p::cached(&__G, 53, || p::Func::plain(&_isoweek1monday__D, _isoweek1monday__v, vec![]))
}
pub fn timezone___new___539(mut cls: Val, mut offset: Val, mut name: Val) -> R {
    if !p::isinstance(&offset, &__g(14)?)? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(146)]))?);
            return Err(e);
        }
    }
    if p::same(&name, &p::attr(&cls, S::_Omitted)?) {
        if !p::truthy(&offset)? {
            return Ok(p::attr(&cls, S::utc)?);
        }
        name = Val::None;
    } else {
        if !p::is_a(&name, T::Str) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(147)]))?);
                return Err(e);
            }
        }
    }
    if !({
        let t540_ = p::attr(&cls, S::_minoffset)?;
        let t541_ = offset.clone();
        if !p::le(&t540_, &t541_)? { false } else { p::le(&t541_, &p::attr(&cls, S::_maxoffset)?)? }
    }) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(148)]))?);
            return Err(e);
        }
    }
    return Ok(p::call_method(&cls, S::_create, Args::from([offset.clone(), name.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___new___539__v(a: &mut [Val]) -> R {
    timezone___new___539(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static timezone___new___539__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "timezone.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::offset, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn timezone__create_542(mut cls: Val, mut offset: Val, mut name: Val) -> R {
    let mut self_ = Val::Unbound;
    self_ = p::call_method(&__g(17)?, S::__new__, Args::from([cls.clone()]))?;
    let t543_ = offset.clone();
    p::set_attr(&self_, S::_offset, t543_)?;
    let t544_ = name.clone();
    p::set_attr(&self_, S::_name, t544_)?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone__create_542__v(a: &mut [Val]) -> R {
    timezone__create_542(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static timezone__create_542__D: p::FnDef = p::FnDef {
    name: "_create",
    qualname: "timezone._create",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::offset, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn timezone___getinitargs___545(mut self_: Val) -> R {
    if p::attr(&self_, S::_name)?.is_none() {
        return Ok(Val::tuple([p::attr(&self_, S::_offset)?]));
    }
    return Ok(Val::tuple([p::attr(&self_, S::_offset)?, p::attr(&self_, S::_name)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___getinitargs___545__v(a: &mut [Val]) -> R {
    timezone___getinitargs___545(std::mem::take(&mut a[0]))
}
static timezone___getinitargs___545__D: p::FnDef = p::FnDef {
    name: "__getinitargs__",
    qualname: "timezone.__getinitargs__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timezone___eq___546(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(24)?)? {
        return Ok(p::eq_v(&p::attr(&self_, S::_offset)?, &p::attr(&other, S::_offset)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___eq___546__v(a: &mut [Val]) -> R {
    timezone___eq___546(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timezone___eq___546__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "timezone.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn timezone___hash___547(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&p::attr(&self_, S::_offset)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___hash___547__v(a: &mut [Val]) -> R {
    timezone___hash___547(std::mem::take(&mut a[0]))
}
static timezone___hash___547__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "timezone.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timezone___repr___548(mut self_: Val) -> R {
    if p::same(&self_, &p::attr(&self_, S::utc)?) {
        return Ok(__k(149));
    }
    if p::attr(&self_, S::_name)?.is_none() {
        return Ok(p::modulo(
            &__k(150),
            &Val::tuple([
                _get_class_module(self_.clone())?,
                p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
                p::attr(&self_, S::_offset)?,
            ]),
        )?);
    }
    return Ok(p::modulo(
        &__k(151),
        &Val::tuple([
            _get_class_module(self_.clone())?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__qualname__)?,
            p::attr(&self_, S::_offset)?,
            p::attr(&self_, S::_name)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___repr___548__v(a: &mut [Val]) -> R {
    timezone___repr___548(std::mem::take(&mut a[0]))
}
static timezone___repr___548__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "timezone.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn timezone___str___549(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::tzname, Args::from([Val::None]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone___str___549__v(a: &mut [Val]) -> R {
    timezone___str___549(std::mem::take(&mut a[0]))
}
static timezone___str___549__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "timezone.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn timezone_utcoffset_550(mut self_: Val, mut dt: Val) -> R {
    if (p::isinstance(&dt, &__g(23)?)? || dt.is_none()) {
        return Ok(p::attr(&self_, S::_offset)?);
    }
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([__k(152)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone_utcoffset_550__v(a: &mut [Val]) -> R {
    timezone_utcoffset_550(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timezone_utcoffset_550__D: p::FnDef = p::FnDef {
    name: "utcoffset",
    qualname: "timezone.utcoffset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn timezone_tzname_551(mut self_: Val, mut dt: Val) -> R {
    if (p::isinstance(&dt, &__g(23)?)? || dt.is_none()) {
        if p::attr(&self_, S::_name)?.is_none() {
            return Ok(p::call_method(&self_, S::_name_from_offset, Args::from([p::attr(&self_, S::_offset)?]))?);
        }
        return Ok(p::attr(&self_, S::_name)?);
    }
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([__k(153)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone_tzname_551__v(a: &mut [Val]) -> R {
    timezone_tzname_551(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timezone_tzname_551__D: p::FnDef = p::FnDef {
    name: "tzname",
    qualname: "timezone.tzname",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn timezone_dst_552(mut self_: Val, mut dt: Val) -> R {
    if (p::isinstance(&dt, &__g(23)?)? || dt.is_none()) {
        return Ok(Val::None);
    }
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([__k(154)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone_dst_552__v(a: &mut [Val]) -> R {
    timezone_dst_552(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timezone_dst_552__D: p::FnDef = p::FnDef {
    name: "dst",
    qualname: "timezone.dst",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn timezone_fromutc_553(mut self_: Val, mut dt: Val) -> R {
    if p::isinstance(&dt, &__g(23)?)? {
        if !p::same(&p::attr(&dt, S::tzinfo)?, &self_) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(155)]))?);
                return Err(e);
            }
        }
        return Ok(p::add(&dt, &p::attr(&self_, S::_offset)?)?);
    }
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([__k(156)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone_fromutc_553__v(a: &mut [Val]) -> R {
    timezone_fromutc_553(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static timezone_fromutc_553__D: p::FnDef = p::FnDef {
    name: "fromutc",
    qualname: "timezone.fromutc",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::dt, p::Kind::Normal)],
};
pub fn timezone__name_from_offset_554(mut delta: Val) -> R {
    let mut sign = Val::Unbound;
    let mut hours = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut minutes = Val::Unbound;
    let mut seconds = Val::Unbound;
    let mut microseconds = Val::Unbound;
    if !p::truthy(&delta)? {
        return Ok(__k(157));
    }
    if p::lt(&delta, &p::call(&__g(14)?, Args::from([Val::Int(0i64)]))?)? {
        sign = __k(37);
        delta = p::neg(&delta)?;
    } else {
        sign = __k(38);
    }
    let t555_ = p::call(
        &__k(4),
        Args::from([delta.clone(), p::call(&__g(14)?, Args::default().with(S::hours, Val::Int(1i64)))?]),
    )?;
    let [t556_, t557_] = p::unpack::<2>(&t555_)?;
    hours = t556_;
    rest = t557_;
    let t558_ = p::call(
        &__k(4),
        Args::from([rest.clone(), p::call(&__g(14)?, Args::default().with(S::minutes, Val::Int(1i64)))?]),
    )?;
    let [t559_, t560_] = p::unpack::<2>(&t558_)?;
    minutes = t559_;
    rest = t560_;
    seconds = p::attr(&rest, S::seconds)?;
    microseconds = p::attr(&rest, S::microseconds)?;
    if p::truthy(&microseconds)? {
        return Ok({
            let mut s561_ = String::new();
            s561_.push_str("UTC");
            p::piece(&mut s561_, &sign, ' ', "")?;
            p::piece(&mut s561_, &hours, ' ', "02d")?;
            s561_.push_str(":");
            p::piece(&mut s561_, &minutes, ' ', "02d")?;
            s561_.push_str(":");
            p::piece(&mut s561_, &seconds, ' ', "02d")?;
            s561_.push_str(".");
            p::piece(&mut s561_, &microseconds, ' ', "06d")?;
            Val::str(s561_)
        });
    }
    if p::truthy(&seconds)? {
        return Ok({
            let mut s562_ = String::new();
            s562_.push_str("UTC");
            p::piece(&mut s562_, &sign, ' ', "")?;
            p::piece(&mut s562_, &hours, ' ', "02d")?;
            s562_.push_str(":");
            p::piece(&mut s562_, &minutes, ' ', "02d")?;
            s562_.push_str(":");
            p::piece(&mut s562_, &seconds, ' ', "02d")?;
            Val::str(s562_)
        });
    }
    return Ok({
        let mut s563_ = String::new();
        s563_.push_str("UTC");
        p::piece(&mut s563_, &sign, ' ', "")?;
        p::piece(&mut s563_, &hours, ' ', "02d")?;
        s563_.push_str(":");
        p::piece(&mut s563_, &minutes, ' ', "02d")?;
        Val::str(s563_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn timezone__name_from_offset_554__v(a: &mut [Val]) -> R {
    timezone__name_from_offset_554(std::mem::take(&mut a[0]))
}
static timezone__name_from_offset_554__D: p::FnDef = p::FnDef {
    name: "_name_from_offset",
    qualname: "timezone._name_from_offset",
    module: __NAME,
    params: &[(S::delta, p::Kind::Normal)],
};
