//! `csv`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "csv";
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
        ]),
    );
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(S::_name, __k(23));
        ns.set(S::_valid, Val::Bool(false));
        ns.set(S::delimiter, Val::None);
        ns.set(S::quotechar, Val::None);
        ns.set(S::escapechar, Val::None);
        ns.set(S::doublequote, Val::None);
        ns.set(S::skipinitialspace, Val::None);
        ns.set(S::lineterminator, Val::None);
        ns.set(S::quoting, Val::None);
        ns.set(S::__init__, p::Func::plain(&Dialect___init___1__D, Dialect___init___1__v, vec![]));
        ns.set(S::_validate, p::Func::plain(&Dialect__validate_3__D, Dialect__validate_3__v, vec![]));
        let made = p::build_class("Dialect", "Dialect", __NAME, vec![], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::delimiter, __k(26));
        ns.set(S::quotechar, __k(27));
        ns.set(S::doublequote, Val::Bool(true));
        ns.set(S::skipinitialspace, Val::Bool(false));
        ns.set(S::lineterminator, __k(28));
        ns.set(S::quoting, __k(29));
        let made = p::build_class("excel", "excel", __NAME, vec![__g(1)?], ns)?;
        made
    });
    p::call(&__k(30), Args::from([__k(9), __g(2)?]))?;
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::delimiter, __k(31));
        let made = p::build_class("excel_tab", "excel_tab", __NAME, vec![__g(2)?], ns)?;
        made
    });
    p::call(&__k(30), Args::from([__k(32), __g(3)?]))?;
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(S::delimiter, __k(26));
        ns.set(S::quotechar, __k(27));
        ns.set(S::doublequote, Val::Bool(true));
        ns.set(S::skipinitialspace, Val::Bool(false));
        ns.set(S::lineterminator, __k(33));
        ns.set(S::quoting, __k(34));
        let made = p::build_class("unix_dialect", "unix_dialect", __NAME, vec![__g(1)?], ns)?;
        made
    });
    p::call(&__k(30), Args::from([__k(35), __g(4)?]))?;
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &DictReader___init___7__D,
                DictReader___init___7__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None, __k(9), Val::Unbound, Val::Unbound],
            ),
        );
        ns.set(S::__iter__, p::Func::plain(&DictReader___iter___15__D, DictReader___iter___15__v, vec![]));
        ns.set(
            S::fieldnames,
            p::functools::property(Args::from([p::Func::plain(
                &DictReader_fieldnames_16__D,
                DictReader_fieldnames_16__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fieldnames,
            p::call1(
                &p::attr(&p::bound_in(&ns, S::fieldnames)?, S::setter)?,
                p::Func::plain(&DictReader_fieldnames_22__D, DictReader_fieldnames_22__v, vec![]),
            )?,
        );
        ns.set(S::__next__, p::Func::plain(&DictReader___next___24__D, DictReader___next___24__v, vec![]));
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(40)]))?);
        let made = p::build_class("DictReader", "DictReader", __NAME, vec![], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &DictWriter___init___32__D,
                DictWriter___init___32__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, __k(23), __k(44), __k(9), Val::Unbound, Val::Unbound],
            ),
        );
        ns.set(S::writeheader, p::Func::plain(&DictWriter_writeheader_38__D, DictWriter_writeheader_38__v, vec![]));
        ns.set(
            S::_dict_to_list,
            p::Func::plain(&DictWriter__dict_to_list_39__D, DictWriter__dict_to_list_39__v, vec![]),
        );
        ns.set(S::writerow, p::Func::plain(&DictWriter_writerow_47__D, DictWriter_writerow_47__v, vec![]));
        ns.set(S::writerows, p::Func::plain(&DictWriter_writerows_48__D, DictWriter_writerows_48__v, vec![]));
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(40)]))?);
        let made = p::build_class("DictWriter", "DictWriter", __NAME, vec![], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Sniffer___init___49__D, Sniffer___init___49__v, vec![]));
        ns.set(
            S::sniff,
            p::Func::plain(&Sniffer_sniff_51__D, Sniffer_sniff_51__v, vec![Val::Unbound, Val::Unbound, Val::None]),
        );
        ns.set(
            S::_guess_quote_and_delimiter,
            p::Func::plain(&Sniffer__guess_quote_and_delimiter_65__D, Sniffer__guess_quote_and_delimiter_65__v, vec![]),
        );
        ns.set(
            S::_guess_delimiter,
            p::Func::plain(&Sniffer__guess_delimiter_85__D, Sniffer__guess_delimiter_85__v, vec![]),
        );
        ns.set(S::has_header, p::Func::plain(&Sniffer_has_header_125__D, Sniffer_has_header_125__v, vec![]));
        let made = p::build_class("Sniffer", "Sniffer", __NAME, vec![], ns)?;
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
pub fn g__Dialect() -> R {
    __g(1)
}
pub fn g__excel() -> R {
    __g(2)
}
pub fn g__excel_tab() -> R {
    __g(3)
}
pub fn g__unix_dialect() -> R {
    __g(4)
}
pub fn g__DictReader() -> R {
    __g(5)
}
pub fn g__DictWriter() -> R {
    __g(6)
}
pub fn g__Sniffer() -> R {
    __g(7)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "types" => p::weak::types::module(),
        "Error" => __k(25),
        "__version__" => __k(67),
        "writer" => __k(43),
        "reader" => __k(37),
        "register_dialect" => __k(30),
        "unregister_dialect" => __k(68),
        "get_dialect" => __k(69),
        "list_dialects" => __k(70),
        "field_size_limit" => __k(71),
        "QUOTE_MINIMAL" => __k(29),
        "QUOTE_ALL" => __k(34),
        "QUOTE_NONNUMERIC" => __k(72),
        "QUOTE_NONE" => __k(73),
        "QUOTE_STRINGS" => __k(74),
        "QUOTE_NOTNULL" => __k(75),
        "__doc__" => __k(76),
        "_Dialect" => __k(24),
        "StringIO" => __k(77),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(8); static __K: p::Globals = p::Globals::new(78); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("QUOTE_MINIMAL"),
    || Val::str("QUOTE_ALL"),
    || Val::str("QUOTE_NONNUMERIC"),
    || Val::str("QUOTE_NONE"),
    || Val::str("QUOTE_STRINGS"),
    || Val::str("QUOTE_NOTNULL"),
    || Val::str("Error"),
    || Val::str("Dialect"),
    || Val::str("__doc__"),
    || Val::str("excel"),
    || Val::str("excel_tab"),
    || Val::str("field_size_limit"),
    || Val::str("reader"),
    || Val::str("writer"),
    || Val::str("register_dialect"),
    || Val::str("get_dialect"),
    || Val::str("list_dialects"),
    || Val::str("Sniffer"),
    || Val::str("unregister_dialect"),
    || Val::str("__version__"),
    || Val::str("DictReader"),
    || Val::str("DictWriter"),
    || Val::str("unix_dialect"),
    || Val::str(""),
    || p::stub("_csv.Dialect"),
    || p::stub("_csv.Error"),
    || Val::str(","),
    || Val::str("\""),
    || Val::str("\r\n"),
    || p::stub("_csv.QUOTE_MINIMAL"),
    || p::stub("_csv.register_dialect"),
    || Val::str("\t"),
    || Val::str("excel-tab"),
    || Val::str("\n"),
    || p::stub("_csv.QUOTE_ALL"),
    || Val::str("unix"),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || p::stub("_csv.reader"),
    || p::tval(T::Property),
    || p::builtins::function(S::zip).unwrap_or_default(),
    || p::native_attr(&p::weak::types::module(), S::GenericAlias),
    || Val::tuple([Val::str("raise"), Val::str("ignore")]),
    || Val::str("extrasaction (%s) must be 'raise' or 'ignore'"),
    || p::stub("_csv.writer"),
    || Val::str("raise"),
    || Val::str("dict contains fields not in fieldnames: "),
    || p::builtins::function(S::map).unwrap_or_default(),
    || Val::str(";"),
    || Val::str(" "),
    || Val::str(":"),
    || Val::str("\r"),
    || Val::str("Could not determine delimiter"),
    || Val::str("sniffed"),
    || Val::str("(?:(?P=quote){2}|(?!(?P=quote)).)*+"),
    || {
        Val::tuple([
            Val::str("(?P<delim>[^\\w\\n\"\\'])(?P<space> ?)(?P<quote>[\"\\'])%s(?P=quote)(?P=delim)"),
            Val::str("(?:^|\\n)(?P<quote>[\"\\'])%s(?P=quote)(?P<delim>[^\\w\\n\"\\'])(?P<space> ?)"),
            Val::str("(?P<delim>[^\\w\\n\"\\'])(?P<space> ?)(?P<quote>[\"\\'])%s(?P=quote)(?:$|\\n)"),
            Val::str("(?:^|\\n)(?P<quote>[\"\\'])%s(?P=quote)(?:$|\\n)"),
        ])
    },
    || p::native_attr(&p::re::module(), S::DOTALL),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || Val::tuple([Val::str(""), Val::Bool(false), Val::None, Val::Int(0i64)]),
    || Val::str("quote"),
    || Val::str("delim"),
    || Val::str("space"),
    || Val::str(" *+"),
    || {
        Val::str(
            "(?:(?<=%(delim)s)|^)%(space)s%(quote)s((?:%(quote)s%(quote)s|[^%(quote)s]++)*+)%(quote)s(?:%(delim)s|$)",
        )
    },
    || p::builtins::function(S::filter).unwrap_or_default(),
    || Val::str("%c "),
    || Val::tuple([Val::str(""), Val::Int(0i64)]),
    || p::tval(T::Complex),
    || p::stub("_csv.__version__"),
    || p::stub("_csv.unregister_dialect"),
    || p::stub("_csv.get_dialect"),
    || p::stub("_csv.list_dialects"),
    || p::stub("_csv.field_size_limit"),
    || p::stub("_csv.QUOTE_NONNUMERIC"),
    || p::stub("_csv.QUOTE_NONE"),
    || p::stub("_csv.QUOTE_STRINGS"),
    || p::stub("_csv.QUOTE_NOTNULL"),
    || p::stub("_csv.__doc__"),
    || p::native_attr(&p::io::module(), S::StringIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] =
    &["__all__", "Dialect", "excel", "excel_tab", "unix_dialect", "DictReader", "DictWriter", "Sniffer"];
pub fn Dialect___init___1(mut self_: Val) -> R {
    if p::ne(&p::attr(&self_, S::__class__)?, &__g(1)?)? {
        let t2_ = Val::Bool(true);
        p::set_attr(&self_, S::_valid, t2_)?;
    }
    p::call_method(&self_, S::_validate, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Dialect___init___1__v(a: &mut [Val]) -> R {
    Dialect___init___1(std::mem::take(&mut a[0]))
}
static Dialect___init___1__D: p::FnDef =
    p::FnDef { name: "__init__", qualname: "Dialect.__init__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Dialect__validate_3(mut self_: Val) -> R {
    let mut e = Val::Unbound;
    let r5_: R<()> = 'try4_: {
        p::t!('try4_, p::call(&__k(24), Args::from([self_.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if e6_.is(T::TypeError) {
                e = e6_.val();
                {
                    let e = p::raised(p::call(&__k(25), Args::from([Val::Str(p::str(&e)?)]))?).during(&e6_);
                    return Err(e);
                }
            } else {
                return Err(e6_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Dialect__validate_3__v(a: &mut [Val]) -> R {
    Dialect__validate_3(std::mem::take(&mut a[0]))
}
static Dialect__validate_3__D: p::FnDef = p::FnDef {
    name: "_validate",
    qualname: "Dialect._validate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DictReader___init___7(
    mut self_: Val,
    mut f: Val,
    mut fieldnames: Val,
    mut restkey: Val,
    mut restval: Val,
    mut dialect: Val,
    mut args: Val,
    mut kwds: Val,
) -> R {
    if (!fieldnames.is_none() && p::same(&p::call(&__k(36), Args::from([fieldnames.clone()]))?, &fieldnames)) {
        fieldnames = Val::list(p::to_vec(&fieldnames)?);
    }
    let t8_ = fieldnames.clone();
    p::set_attr(&self_, S::_fieldnames, t8_)?;
    let t9_ = restkey.clone();
    p::set_attr(&self_, S::restkey, t9_)?;
    let t10_ = restval.clone();
    p::set_attr(&self_, S::restval, t10_)?;
    let t11_ = p::call(&__k(37), {
        let mut a12_ = Args::default();
        a12_.push(f.clone());
        a12_.push(dialect.clone());
        a12_.extend(&args)?;
        a12_.extend_kw(&kwds)?;
        a12_
    })?;
    p::set_attr(&self_, S::reader, t11_)?;
    let t13_ = dialect.clone();
    p::set_attr(&self_, S::dialect, t13_)?;
    let t14_ = Val::Int(0i64);
    p::set_attr(&self_, S::line_num, t14_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictReader___init___7__v(a: &mut [Val]) -> R {
    DictReader___init___7(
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
static DictReader___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "DictReader.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::f, p::Kind::Normal),
        (S::fieldnames, p::Kind::Normal),
        (S::restkey, p::Kind::Normal),
        (S::restval, p::Kind::Normal),
        (S::dialect, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::kwds, p::Kind::Keywords),
    ],
};
pub fn DictReader___iter___15(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictReader___iter___15__v(a: &mut [Val]) -> R {
    DictReader___iter___15(std::mem::take(&mut a[0]))
}
static DictReader___iter___15__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "DictReader.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DictReader_fieldnames_16(mut self_: Val) -> R {
    if p::attr(&self_, S::_fieldnames)?.is_none() {
        let r18_: R<()> = 'try17_: {
            let t20_ = p::t!('try17_, p::builtins::next(&p::t!('try17_, p::attr(&self_, S::reader))));
            p::t!('try17_, p::set_attr(&self_, S::_fieldnames, t20_));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r18_ {
            Ok(()) => {}
            Err(e19_) => {
                if e19_.is(T::StopIteration) {
                } else {
                    return Err(e19_);
                }
            }
        }
    }
    let t21_ = p::attr(&p::attr(&self_, S::reader)?, S::line_num)?;
    p::set_attr(&self_, S::line_num, t21_)?;
    return Ok(p::attr(&self_, S::_fieldnames)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictReader_fieldnames_16__v(a: &mut [Val]) -> R {
    DictReader_fieldnames_16(std::mem::take(&mut a[0]))
}
static DictReader_fieldnames_16__D: p::FnDef = p::FnDef {
    name: "fieldnames",
    qualname: "DictReader.fieldnames",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DictReader_fieldnames_22(mut self_: Val, mut value: Val) -> R {
    let t23_ = value.clone();
    p::set_attr(&self_, S::_fieldnames, t23_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictReader_fieldnames_22__v(a: &mut [Val]) -> R {
    DictReader_fieldnames_22(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static DictReader_fieldnames_22__D: p::FnDef = p::FnDef {
    name: "fieldnames",
    qualname: "DictReader.fieldnames",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn DictReader___next___24(mut self_: Val) -> R {
    let mut row = Val::Unbound;
    let mut d = Val::Unbound;
    let mut lf = Val::Unbound;
    let mut lr = Val::Unbound;
    let mut key = Val::Unbound;
    if p::eq(&p::attr(&self_, S::line_num)?, 0i64)? {
        p::attr(&self_, S::fieldnames)?;
    }
    row = p::builtins::next(&p::attr(&self_, S::reader)?)?;
    let t25_ = p::attr(&p::attr(&self_, S::reader)?, S::line_num)?;
    p::set_attr(&self_, S::line_num, t25_)?;
    'l26_: while p::eq(&row, &Val::list(vec![]))? {
        row = p::builtins::next(&p::attr(&self_, S::reader)?)?;
    }
    d = p::construct(
        T::Dict,
        Args::from([p::call(&__k(39), Args::from([p::attr(&self_, S::fieldnames)?, row.clone()]))?]),
    )?;
    lf = Val::Int(p::len(&p::attr(&self_, S::fieldnames)?)?);
    lr = Val::Int(p::len(&row)?);
    if p::lt(&lf, &lr)? {
        let t27_ = p::slice(&row, &lf, &Val::None, &Val::None)?;
        p::setitem(&d, &p::attr(&self_, S::restkey)?, t27_)?;
    } else {
        if p::gt(&lf, &lr)? {
            let mut it28_ = p::iter(&p::slice(&p::attr(&self_, S::fieldnames)?, &lr, &Val::None, &Val::None)?)?;
            'l30_: while let Some(t29_) = it28_.next()? {
                key = t29_;
                let t31_ = p::attr(&self_, S::restval)?;
                p::setitem(&d, &key, t31_)?;
            }
        }
    }
    return Ok(d.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictReader___next___24__v(a: &mut [Val]) -> R {
    DictReader___next___24(std::mem::take(&mut a[0]))
}
static DictReader___next___24__D: p::FnDef = p::FnDef {
    name: "__next__",
    qualname: "DictReader.__next__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DictWriter___init___32(
    mut self_: Val,
    mut f: Val,
    mut fieldnames: Val,
    mut restval: Val,
    mut extrasaction: Val,
    mut dialect: Val,
    mut args: Val,
    mut kwds: Val,
) -> R {
    if (!fieldnames.is_none() && p::same(&p::call(&__k(36), Args::from([fieldnames.clone()]))?, &fieldnames)) {
        fieldnames = Val::list(p::to_vec(&fieldnames)?);
    }
    let t33_ = fieldnames.clone();
    p::set_attr(&self_, S::fieldnames, t33_)?;
    let t34_ = restval.clone();
    p::set_attr(&self_, S::restval, t34_)?;
    extrasaction = p::call_method(&extrasaction, S::lower, Args::default())?;
    if !p::contains(&__k(41), &extrasaction)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(42), &extrasaction)?]))?);
            return Err(e);
        }
    }
    let t35_ = extrasaction.clone();
    p::set_attr(&self_, S::extrasaction, t35_)?;
    let t36_ = p::call(&__k(43), {
        let mut a37_ = Args::default();
        a37_.push(f.clone());
        a37_.push(dialect.clone());
        a37_.extend(&args)?;
        a37_.extend_kw(&kwds)?;
        a37_
    })?;
    p::set_attr(&self_, S::writer, t36_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictWriter___init___32__v(a: &mut [Val]) -> R {
    DictWriter___init___32(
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
static DictWriter___init___32__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "DictWriter.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::f, p::Kind::Normal),
        (S::fieldnames, p::Kind::Normal),
        (S::restval, p::Kind::Normal),
        (S::extrasaction, p::Kind::Normal),
        (S::dialect, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::kwds, p::Kind::Keywords),
    ],
};
pub fn DictWriter_writeheader_38(mut self_: Val) -> R {
    let mut header = Val::Unbound;
    header = p::construct(
        T::Dict,
        Args::from([p::call(
            &__k(39),
            Args::from([p::attr(&self_, S::fieldnames)?, p::attr(&self_, S::fieldnames)?]),
        )?]),
    )?;
    return Ok(p::call_method(&self_, S::writerow, Args::from([header.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictWriter_writeheader_38__v(a: &mut [Val]) -> R {
    DictWriter_writeheader_38(std::mem::take(&mut a[0]))
}
static DictWriter_writeheader_38__D: p::FnDef = p::FnDef {
    name: "writeheader",
    qualname: "DictWriter.writeheader",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static DictWriter__dict_to_list_genexpr_43__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "DictWriter._dict_to_list.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn DictWriter__dict_to_list_39(mut self_: Val, mut rowdict: Val) -> R {
    let mut wrong_fields = Val::Unbound;
    if p::eq_str(&p::attr(&self_, S::extrasaction)?, "raise")? {
        wrong_fields = p::sub(&p::call_method(&rowdict, S::keys, Args::default())?, &p::attr(&self_, S::fieldnames)?)?;
        if p::truthy(&wrong_fields)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::add(
                        &__k(45),
                        &p::strs::join(", ", &{
                            let mut v40_: Vec<Val> = vec![];
                            let mut it41_ = p::iter(&wrong_fields)?;
                            while let Some(t42_) = it41_.next()? {
                                let mut x = Val::Unbound;
                                x = t42_;
                                v40_.push(Val::Str(p::repr(&x)?));
                            }
                            Val::list(v40_)
                        })?,
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    return Ok(p::call1(
        &{
            let rowdict = rowdict.clone();
            let self_ = self_.clone();
            p::Func::closure(
                &DictWriter__dict_to_list_genexpr_43__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut rowdict = rowdict.clone();
                    let mut self_ = self_.clone();
                    let mut arg0__ = std::mem::take(&mut a__[0]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut key = Val::Unbound;
                        let mut it44_ = p::iter(&arg0__)?;
                        'l46_: while let Some(t45_) = it44_.next()? {
                            key = t45_;
                            y__.give(p::call_method(
                                &rowdict,
                                S::get,
                                Args::from([key.clone(), p::attr(&self_, S::restval)?]),
                            )?)
                            .await?;
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        },
        p::builtins::iter_value(&p::attr(&self_, S::fieldnames)?)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictWriter__dict_to_list_39__v(a: &mut [Val]) -> R {
    DictWriter__dict_to_list_39(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static DictWriter__dict_to_list_39__D: p::FnDef = p::FnDef {
    name: "_dict_to_list",
    qualname: "DictWriter._dict_to_list",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::rowdict, p::Kind::Normal)],
};
pub fn DictWriter_writerow_47(mut self_: Val, mut rowdict: Val) -> R {
    return Ok(p::call_method(
        &p::attr(&self_, S::writer)?,
        S::writerow,
        Args::from([p::call_method(&self_, S::_dict_to_list, Args::from([rowdict.clone()]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictWriter_writerow_47__v(a: &mut [Val]) -> R {
    DictWriter_writerow_47(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static DictWriter_writerow_47__D: p::FnDef = p::FnDef {
    name: "writerow",
    qualname: "DictWriter.writerow",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::rowdict, p::Kind::Normal)],
};
pub fn DictWriter_writerows_48(mut self_: Val, mut rowdicts: Val) -> R {
    return Ok(p::call_method(
        &p::attr(&self_, S::writer)?,
        S::writerows,
        Args::from([p::call(&__k(46), Args::from([p::attr(&self_, S::_dict_to_list)?, rowdicts.clone()]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DictWriter_writerows_48__v(a: &mut [Val]) -> R {
    DictWriter_writerows_48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static DictWriter_writerows_48__D: p::FnDef = p::FnDef {
    name: "writerows",
    qualname: "DictWriter.writerows",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::rowdicts, p::Kind::Normal)],
};
pub fn Sniffer___init___49(mut self_: Val) -> R {
    let t50_ = Val::list(vec![__k(26), __k(31), __k(47), __k(48), __k(49)]);
    p::set_attr(&self_, S::preferred, t50_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Sniffer___init___49__v(a: &mut [Val]) -> R {
    Sniffer___init___49(std::mem::take(&mut a[0]))
}
static Sniffer___init___49__D: p::FnDef =
    p::FnDef { name: "__init__", qualname: "Sniffer.__init__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Sniffer_sniff_51(mut self_: Val, mut sample: Val, mut delimiters: Val) -> R {
    let mut quotechar = Val::Unbound;
    let mut doublequote = Val::Unbound;
    let mut delimiter = Val::Unbound;
    let mut skipinitialspace = Val::Unbound;
    let mut dialect = Val::Unbound;
    sample = p::call_method(
        &p::call_method(&sample, S::replace, Args::from([__k(28), __k(33)]))?,
        S::replace,
        Args::from([__k(50), __k(33)]),
    )?;
    let t52_ = p::call_method(&self_, S::_guess_quote_and_delimiter, Args::from([sample.clone(), delimiters.clone()]))?;
    let [t53_, t54_, t55_, t56_] = p::unpack::<4>(&t52_)?;
    quotechar = t53_;
    doublequote = t54_;
    delimiter = t55_;
    skipinitialspace = t56_;
    if !p::truthy(&delimiter)? {
        let t57_ = p::call_method(&self_, S::_guess_delimiter, Args::from([sample.clone(), delimiters.clone()]))?;
        let [t58_, t59_] = p::unpack::<2>(&t57_)?;
        delimiter = t58_;
        skipinitialspace = t59_;
    }
    if !p::truthy(&delimiter)? {
        {
            let e = p::raised(p::call(&__k(25), Args::from([__k(51)]))?);
            return Err(e);
        }
    }
    dialect = {
        let mut ns = p::Namespace::default();
        ns.set(S::_name, __k(52));
        ns.set(S::lineterminator, __k(28));
        ns.set(S::quoting, __k(29));
        let made = p::build_class("dialect", "Sniffer.sniff.<locals>.dialect", __NAME, vec![__g(1)?], ns)?;
        made
    };
    let t60_ = doublequote.clone();
    p::set_attr(&dialect, S::doublequote, t60_)?;
    let t61_ = delimiter.clone();
    p::set_attr(&dialect, S::delimiter, t61_)?;
    let t62_ = {
        let t63_ = quotechar.clone();
        if !p::truthy(&t63_)? { __k(27) } else { t63_ }
    };
    p::set_attr(&dialect, S::quotechar, t62_)?;
    let t64_ = skipinitialspace.clone();
    p::set_attr(&dialect, S::skipinitialspace, t64_)?;
    return Ok(dialect.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Sniffer_sniff_51__v(a: &mut [Val]) -> R {
    Sniffer_sniff_51(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Sniffer_sniff_51__D: p::FnDef = p::FnDef {
    name: "sniff",
    qualname: "Sniffer.sniff",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sample, p::Kind::Normal), (S::delimiters, p::Kind::Normal)],
};
pub fn Sniffer__guess_quote_and_delimiter_65(mut self_: Val, mut data: Val, mut delimiters: Val) -> R {
    let mut body = Val::Unbound;
    let mut matches = Val::Unbound;
    let mut restr = Val::Unbound;
    let mut regexp = Val::Unbound;
    let mut quotes = Val::Unbound;
    let mut delims = Val::Unbound;
    let mut spaces = Val::Unbound;
    let mut groupindex = Val::Unbound;
    let mut m = Val::Unbound;
    let mut n = Val::Unbound;
    let mut key = Val::Unbound;
    let mut quotechar = Val::Unbound;
    let mut delim = Val::Unbound;
    let mut skipinitialspace = Val::Unbound;
    let mut doublequote = Val::Unbound;
    let mut dq_regexp = Val::Unbound;
    let mut dquotechar = Val::Unbound;
    body = __k(53);
    matches = Val::list(vec![]);
    let mut it66_ = p::iter(&__k(54))?;
    'l68_: while let Some(t67_) = it66_.next()? {
        restr = t67_;
        regexp = p::re::compile(Args::from([p::modulo(&restr, &body)?, p::bitor(&__k(55), &__k(56))?]))?;
        matches = p::call_method(&regexp, S::findall, Args::from([data.clone()]))?;
        if p::truthy(&matches)? {
            break 'l68_;
        }
    }
    if !p::truthy(&matches)? {
        return Ok(__k(57));
    }
    quotes = Val::dict(Default::default());
    delims = Val::dict(Default::default());
    spaces = Val::Int(0i64);
    groupindex = p::attr(&(*p::bound(&regexp, "regexp")?), S::groupindex)?;
    let mut it69_ = p::iter(&matches)?;
    'l71_: while let Some(t70_) = it69_.next()? {
        m = t70_;
        n = p::sub(&p::getitem(&groupindex, &__k(58))?, 1i64)?;
        key = p::getitem(&m, &n)?;
        if p::truthy(&key)? {
            let t72_ = p::add(&p::call_method(&quotes, S::get, Args::from([key.clone(), Val::Int(0i64)]))?, 1i64)?;
            p::setitem(&quotes, &key, t72_)?;
        }
        let r74_: R<()> = 'try73_: {
            n = p::t!('try73_, p::sub(&p::t!('try73_, p::getitem(&groupindex, &__k(59))), 1i64));
            key = p::t!('try73_, p::getitem(&m, &n));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r74_ {
            Ok(()) => {}
            Err(e75_) => {
                if e75_.is(T::KeyError) {
                    continue 'l71_;
                } else {
                    return Err(e75_);
                }
            }
        }
        if (p::truthy(&key)? && (delimiters.is_none() || p::contains(&delimiters, &key)?)) {
            let t76_ = p::add(&p::call_method(&delims, S::get, Args::from([key.clone(), Val::Int(0i64)]))?, 1i64)?;
            p::setitem(&delims, &key, t76_)?;
        }
        let r78_: R<()> = 'try77_: {
            n = p::t!('try77_, p::sub(&p::t!('try77_, p::getitem(&groupindex, &__k(60))), 1i64));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r78_ {
            Ok(()) => {}
            Err(e79_) => {
                if e79_.is(T::KeyError) {
                    continue 'l71_;
                } else {
                    return Err(e79_);
                }
            }
        }
        if p::truthy(&p::getitem(&m, &n)?)? {
            p::augment(p::Op::Add, Val::Int(1i64), &mut spaces)?;
        }
    }
    quotechar = p::builtins::max(Args::from([quotes.clone()]).with(S::key, p::attr(&quotes, S::get)?))?;
    if p::truthy(&delims)? {
        delim = p::builtins::max(Args::from([delims.clone()]).with(S::key, p::attr(&delims, S::get)?))?;
        skipinitialspace = p::eq_v(&p::getitem(&delims, &delim)?, &spaces)?;
        if p::eq_str(&delim, "\n")? {
            delim = __k(23);
        }
    } else {
        delim = __k(23);
        skipinitialspace = Val::Int(0i64);
    }
    doublequote = Val::Bool(false);
    if p::truthy(&delim)? {
        dq_regexp = p::re::compile(Args::from([
            p::modulo(&__k(62), &{
                let mut d80_ = p::Dict::with_capacity(3);
                d80_.insert(__k(59), p::re::escape(Args::from([delim.clone()]))?)?;
                d80_.insert(__k(58), quotechar.clone())?;
                d80_.insert(__k(60), (if !p::eq_str(&delim, " ")? { __k(61) } else { __k(23) }))?;
                Val::dict(d80_)
            })?,
            __k(56),
        ]))?;
        dquotechar = p::mul(&quotechar, 2i64)?;
        doublequote = Val::Bool('any82_: {
            let mut it83_ = p::iter(&p::call_method(&dq_regexp, S::finditer, Args::from([data.clone()]))?)?;
            while let Some(t84_) = it83_.next()? {
                let mut m = Val::Unbound;
                m = t84_;
                if p::contains(&p::at(&m, 1i64)?, &dquotechar)? {
                    break 'any82_ true;
                }
            }
            false
        });
    }
    return Ok(Val::tuple([quotechar.clone(), doublequote.clone(), delim.clone(), skipinitialspace.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Sniffer__guess_quote_and_delimiter_65__v(a: &mut [Val]) -> R {
    Sniffer__guess_quote_and_delimiter_65(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static Sniffer__guess_quote_and_delimiter_65__D: p::FnDef = p::FnDef {
    name: "_guess_quote_and_delimiter",
    qualname: "Sniffer._guess_quote_and_delimiter",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal), (S::delimiters, p::Kind::Normal)],
};
pub fn Sniffer__guess_delimiter_lambda_104(mut x: Val) -> R {
    Ok(p::at(&x, 1i64)?)
}
fn Sniffer__guess_delimiter_lambda_104__v(a: &mut [Val]) -> R {
    Sniffer__guess_delimiter_lambda_104(std::mem::take(&mut a[0]))
}
static Sniffer__guess_delimiter_lambda_104__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "Sniffer._guess_delimiter.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::x, p::Kind::Normal)],
};
pub fn Sniffer__guess_delimiter_85(mut self_: Val, mut data: Val, mut delimiters: Val) -> R {
    let mut ascii = Val::Unbound;
    let mut chunkLength = Val::Unbound;
    let mut iteration = Val::Unbound;
    let mut charFrequency = Val::Unbound;
    let mut modes = Val::Unbound;
    let mut delims = Val::Unbound;
    let mut start = Val::Unbound;
    let mut end = Val::Unbound;
    let mut line = Val::Unbound;
    let mut char = Val::Unbound;
    let mut metaFrequency = Val::Unbound;
    let mut freq = Val::Unbound;
    let mut items = Val::Unbound;
    let mut modeList = Val::Unbound;
    let mut total = Val::Unbound;
    let mut consistency = Val::Unbound;
    let mut threshold = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    let mut delim = Val::Unbound;
    let mut skipinitialspace = Val::Unbound;
    let mut d = Val::Unbound;
    data = Val::list(p::to_vec(&p::call(
        &__k(63),
        Args::from([Val::None, p::call_method(&data, S::split, Args::from([__k(33)]))?]),
    )?)?);
    ascii = {
        let mut v86_: Vec<Val> = vec![];
        let mut it87_ = p::range_iter(&[Val::Int(127i64)])?;
        while let Some(t88_) = it87_.next()? {
            let mut c = Val::Unbound;
            c = t88_;
            v86_.push(p::builtins::chr(&c)?);
        }
        Val::list(v86_)
    };
    chunkLength = p::builtins::min2(Val::Int(10i64), Val::Int(p::len(&data)?))?;
    iteration = Val::Int(0i64);
    charFrequency = Val::dict(Default::default());
    modes = Val::dict(Default::default());
    delims = Val::dict(Default::default());
    let t89_ = Val::Int(0i64);
    let t90_ = chunkLength.clone();
    start = t89_;
    end = t90_;
    'l91_: while p::lt(&start, p::len(&data)?)? {
        p::augment(p::Op::Add, Val::Int(1i64), &mut iteration)?;
        let mut it92_ = p::iter(&p::slice(&data, &start, &end, &Val::None)?)?;
        'l94_: while let Some(t93_) = it92_.next()? {
            line = t93_;
            let mut it95_ = p::iter(&ascii)?;
            'l97_: while let Some(t96_) = it95_.next()? {
                char = t96_;
                metaFrequency =
                    p::call_method(&charFrequency, S::get, Args::from([char.clone(), Val::dict(Default::default())]))?;
                freq = p::call_method(&line, S::count, Args::from([char.clone()]))?;
                let t98_ =
                    p::add(&p::call_method(&metaFrequency, S::get, Args::from([freq.clone(), Val::Int(0i64)]))?, 1i64)?;
                p::setitem(&metaFrequency, &freq, t98_)?;
                let t99_ = metaFrequency.clone();
                p::setitem(&charFrequency, &char, t99_)?;
            }
        }
        let mut it100_ = p::iter(&p::call_method(&charFrequency, S::keys, Args::default())?)?;
        'l102_: while let Some(t101_) = it100_.next()? {
            char = t101_;
            items =
                Val::list(p::to_vec(&p::call_method(&p::getitem(&charFrequency, &char)?, S::items, Args::default())?)?);
            if (p::eq(p::len(&items)?, 1i64)? && p::eq(&p::at(&p::at(&items, 0i64)?, 0i64)?, 0i64)?) {
                continue 'l102_;
            }
            if p::gt(p::len(&items)?, 1i64)? {
                let t103_ = p::builtins::max(Args::from([items.clone()]).with(
                    S::key,
                    p::Func::plain(
                        &Sniffer__guess_delimiter_lambda_104__D,
                        Sniffer__guess_delimiter_lambda_104__v,
                        vec![],
                    ),
                ))?;
                p::setitem(&modes, &char, t103_)?;
                p::call_method(&items, S::remove, Args::from([p::getitem(&modes, &char)?]))?;
                let t105_ = Val::tuple([
                    p::at(&p::getitem(&modes, &char)?, 0i64)?,
                    p::sub(
                        &p::at(&p::getitem(&modes, &char)?, 1i64)?,
                        &p::builtins::sum(
                            p::owned({
                                let mut v106_: Vec<Val> = vec![];
                                let mut it107_ = p::iter(&items)?;
                                while let Some(t108_) = it107_.next()? {
                                    let mut item = Val::Unbound;
                                    item = t108_;
                                    v106_.push(p::at(&item, 1i64)?);
                                }
                                v106_
                            }),
                            Val::Int(0),
                        )?,
                    )?,
                ]);
                p::setitem(&modes, &char, t105_)?;
            } else {
                let t109_ = p::at(&items, 0i64)?;
                p::setitem(&modes, &char, t109_)?;
            }
        }
        modeList = p::call_method(&modes, S::items, Args::default())?;
        total = p::builtins::float(&p::builtins::min2(p::mul(&chunkLength, &iteration)?, Val::Int(p::len(&data)?))?)?;
        consistency = Val::Float(1.0f64);
        threshold = Val::Float(0.9f64);
        'l110_: while (p::eq(p::len(&delims)?, 0i64)? && p::ge(&consistency, &threshold)?) {
            let mut it111_ = p::iter(&modeList)?;
            'l113_: while let Some(t112_) = it111_.next()? {
                let [t114_, t115_] = p::unpack::<2>(&t112_)?;
                k = t114_;
                v = t115_;
                if (p::gt(&p::at(&v, 0i64)?, 0i64)? && p::gt(&p::at(&v, 1i64)?, 0i64)?) {
                    if (p::ge(&p::div(&p::at(&v, 1i64)?, &total)?, &consistency)?
                        && (delimiters.is_none() || p::contains(&delimiters, &k)?))
                    {
                        let t116_ = v.clone();
                        p::setitem(&delims, &k, t116_)?;
                    }
                }
            }
            p::augment(p::Op::Sub, Val::Float(0.01f64), &mut consistency)?;
        }
        if p::eq(p::len(&delims)?, 1i64)? {
            delim = p::at(&Val::list(p::to_vec(&p::call_method(&delims, S::keys, Args::default())?)?), 0i64)?;
            skipinitialspace = p::eq_v(
                &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([delim.clone()]))?,
                &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([p::modulo(&__k(64), &delim)?]))?,
            )?;
            return Ok(Val::tuple([delim.clone(), skipinitialspace.clone()]));
        }
        start = end.clone();
        p::augment(p::Op::Add, chunkLength.clone(), &mut end)?;
    }
    if !p::truthy(&delims)? {
        return Ok(__k(65));
    }
    if p::gt(p::len(&delims)?, 1i64)? {
        let mut it117_ = p::iter(&p::attr(&self_, S::preferred)?)?;
        'l119_: while let Some(t118_) = it117_.next()? {
            d = t118_;
            if p::contains(&p::call_method(&delims, S::keys, Args::default())?, &d)? {
                skipinitialspace = p::eq_v(
                    &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([d.clone()]))?,
                    &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([p::modulo(&__k(64), &d)?]))?,
                )?;
                return Ok(Val::tuple([d.clone(), skipinitialspace.clone()]));
            }
        }
    }
    items = {
        let mut v120_: Vec<Val> = vec![];
        let mut it121_ = p::iter(&p::call_method(&delims, S::items, Args::default())?)?;
        while let Some(t122_) = it121_.next()? {
            let mut k = Val::Unbound;
            let mut v = Val::Unbound;
            let [t123_, t124_] = p::unpack::<2>(&t122_)?;
            k = t123_;
            v = t124_;
            v120_.push(Val::tuple([v.clone(), k.clone()]));
        }
        Val::list(v120_)
    };
    p::call_method(&items, S::sort, Args::default())?;
    delim = p::at(&p::at(&items, (-1i64))?, 1i64)?;
    skipinitialspace = p::eq_v(
        &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([delim.clone()]))?,
        &p::call_method(&p::at(&data, 0i64)?, S::count, Args::from([p::modulo(&__k(64), &delim)?]))?,
    )?;
    return Ok(Val::tuple([delim.clone(), skipinitialspace.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Sniffer__guess_delimiter_85__v(a: &mut [Val]) -> R {
    Sniffer__guess_delimiter_85(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Sniffer__guess_delimiter_85__D: p::FnDef = p::FnDef {
    name: "_guess_delimiter",
    qualname: "Sniffer._guess_delimiter",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal), (S::delimiters, p::Kind::Normal)],
};
pub fn Sniffer_has_header_125(mut self_: Val, mut sample: Val) -> R {
    let mut rdr = Val::Unbound;
    let mut header = Val::Unbound;
    let mut columns = Val::Unbound;
    let mut columnTypes = Val::Unbound;
    let mut i = Val::Unbound;
    let mut checked = Val::Unbound;
    let mut row = Val::Unbound;
    let mut col = Val::Unbound;
    let mut thisType = Val::Unbound;
    let mut hasHeader = Val::Unbound;
    let mut colType = Val::Unbound;
    rdr = p::call(
        &__k(37),
        Args::from([
            p::io::StringIO(Args::from([sample.clone()]))?,
            p::call_method(&self_, S::sniff, Args::from([sample.clone()]))?,
        ]),
    )?;
    header = p::builtins::next(&rdr)?;
    columns = Val::Int(p::len(&header)?);
    columnTypes = Val::dict(Default::default());
    let mut it126_ = p::range_iter(&[columns.clone()])?;
    'l128_: while let Some(t127_) = it126_.next()? {
        i = t127_;
        let t129_ = Val::None;
        p::setitem(&columnTypes, &i, t129_)?;
    }
    checked = Val::Int(0i64);
    let mut it130_ = p::iter(&rdr)?;
    'l132_: while let Some(t131_) = it130_.next()? {
        row = t131_;
        if p::gt(&checked, 20i64)? {
            break 'l132_;
        }
        p::augment(p::Op::Add, Val::Int(1i64), &mut checked)?;
        if p::ne(p::len(&row)?, &columns)? {
            continue 'l132_;
        }
        let mut it133_ = p::iter(&Val::list(p::to_vec(&p::call_method(&columnTypes, S::keys, Args::default())?)?))?;
        'l135_: while let Some(t134_) = it133_.next()? {
            col = t134_;
            thisType = __k(66);
            let r137_: R<()> = 'try136_: {
                p::t!('try136_, p::call(&thisType, Args::from([p::t!('try136_, p::getitem(&row, &col))])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r137_ {
                Ok(()) => {}
                Err(e138_) => {
                    if (e138_.is(T::ValueError) || e138_.is(T::OverflowError)) {
                        thisType = Val::Int(p::len(&p::getitem(&row, &col)?)?);
                    } else {
                        return Err(e138_);
                    }
                }
            }
            if p::ne(&thisType, &p::getitem(&columnTypes, &col)?)? {
                if p::getitem(&columnTypes, &col)?.is_none() {
                    let t139_ = thisType.clone();
                    p::setitem(&columnTypes, &col, t139_)?;
                } else {
                    p::delitem(&columnTypes, &col.clone())?;
                }
            }
        }
    }
    hasHeader = Val::Int(0i64);
    let mut it140_ = p::iter(&p::call_method(&columnTypes, S::items, Args::default())?)?;
    'l142_: while let Some(t141_) = it140_.next()? {
        let [t143_, t144_] = p::unpack::<2>(&t141_)?;
        col = t143_;
        colType = t144_;
        if p::is_a(&colType, T::Int) {
            if p::ne(p::len(&p::getitem(&header, &col)?)?, &colType)? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut hasHeader)?;
            } else {
                p::augment(p::Op::Sub, Val::Int(1i64), &mut hasHeader)?;
            }
        } else {
            let r146_: R<()> = 'try145_: {
                p::t!('try145_, p::call(&colType, Args::from([p::t!('try145_, p::getitem(&header, &col))])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r146_ {
                Ok(()) => {
                    p::augment(p::Op::Sub, Val::Int(1i64), &mut hasHeader)?;
                }
                Err(e147_) => {
                    if (e147_.is(T::ValueError) || e147_.is(T::TypeError)) {
                        p::augment(p::Op::Add, Val::Int(1i64), &mut hasHeader)?;
                    } else {
                        return Err(e147_);
                    }
                }
            }
        }
    }
    return Ok(p::gt_v(&hasHeader, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Sniffer_has_header_125__v(a: &mut [Val]) -> R {
    Sniffer_has_header_125(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Sniffer_has_header_125__D: p::FnDef = p::FnDef {
    name: "has_header",
    qualname: "Sniffer.has_header",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sample, p::Kind::Normal)],
};
