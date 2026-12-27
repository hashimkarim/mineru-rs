//! `checks.models`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.models";
fn __part0() -> R<()> {
    ::pystd::datetime::__init()?;
    ::pystd::pathlib::__init()?;
    __set(0, ::pystd::pathlib::g__Path()?);
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(S::TEXT, __k(10));
        ns.set(S::LIST, __k(11));
        ns.set(S::TABLE, __k(12));
        let made = p::build_class("Kind", "Kind", __NAME, vec![__k(8), __k(9)], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::A, Val::Int(1i64));
        ns.set(S::B, __k(13));
        let made = p::build_class("Plain", "Plain", __NAME, vec![__k(9)], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::ONE, Val::Int(1i64));
        ns.set(S::TWO, Val::Int(2i64));
        let made = p::build_class("Num", "Num", __NAME, vec![__k(14), __k(9)], ns)?;
        made
    });
    __set(
        4,
        Val::list(vec![
            Val::None,
            Val::Bool(true),
            Val::Bool(false),
            Val::Int(0i64),
            Val::Int(1i64),
            Val::Int((-3i64)),
            Val::Int(7i64),
            p::pow(2i64, 70i64)?,
            Val::Float(0.0f64),
            Val::Float(1.0f64),
            Val::Float(2.5f64),
            Val::Float((-1e+300f64)),
            p::builtins::float(&__k(15))?,
            p::builtins::float(&__k(16))?,
            __k(17),
            __k(18),
            __k(19),
            __k(20),
            __k(21),
            __k(22),
            __k(23),
            __k(24),
            __k(10),
            __k(25),
            __k(26),
            __k(27),
            __k(28),
            __k(15),
            __k(29),
            __k(30),
            __k(31),
            __k(32),
            Val::list(vec![]),
            Val::list(vec![Val::Int(1i64)]),
            Val::list(vec![__k(33), Val::Int(2i64)]),
            Val::list(vec![Val::Int(1i64), __k(34)]),
            __k(35),
            __k(36),
            __k(37),
            {
                let mut d8_ = p::Dict::with_capacity(1);
                d8_.insert(__k(18), Val::Int(1i64))?;
                Val::dict(d8_)
            },
            {
                let mut d9_ = p::Dict::with_capacity(1);
                d9_.insert(Val::Int(1i64), Val::Int(2i64))?;
                Val::dict(d9_)
            },
            Val::dict(Default::default()),
            p::set_of(vec![Val::Int(1i64), Val::Int(2i64)])?,
            p::construct(T::FrozenSet, Args::from([Val::list(vec![Val::Int(3i64)])]))?,
            p::construct(T::Range, Args::from([Val::Int(2i64)]))?,
            p::attr(&__g(1)?, S::TEXT)?,
            p::attr(&__g(2)?, S::A)?,
            p::attr(&__g(3)?, S::TWO)?,
            p::call(&::pystd::pathlib::g__Path()?, Args::from([__k(38)]))?,
            __k(39),
            p::pow(10i64, 400i64)?,
        ]),
    );
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::a, "int", || Ok(__k(14)));
        ns.set(
            S::a,
            pydantic::Field(
                Args::default()
                    .with(S::default, Val::Int(1i64))
                    .with(S::ge, Val::Int(0i64))
                    .with(S::le, Val::Int(10i64)),
            )?,
        );
        ns.annotate(S::b, "float", || Ok(__k(41)));
        ns.set(
            S::b,
            pydantic::Field(
                Args::default()
                    .with(S::default, Val::Int(1i64))
                    .with(S::gt, Val::Int(0i64))
                    .with(S::lt, Val::Float(1.5f64))
                    .with(S::allow_inf_nan, Val::Bool(false)),
            )?,
        );
        ns.annotate(S::c, "str", || Ok(__k(8)));
        ns.set(
            S::c,
            pydantic::Field(
                Args::default()
                    .with(S::default, __k(42))
                    .with(S::min_length, Val::Int(2i64))
                    .with(S::max_length, Val::Int(4i64))
                    .with(S::pattern, __k(43)),
            )?,
        );
        ns.annotate(S::d, "list[int]", || Ok(p::getitem(&__k(44), &__k(14))?));
        ns.set(
            S::d,
            pydantic::Field(
                Args::default()
                    .with(S::default_factory, __k(44))
                    .with(S::min_length, Val::Int(1i64))
                    .with(S::max_length, Val::Int(2i64)),
            )?,
        );
        ns.annotate(S::e, "int | None", || Ok(p::bitor(&__k(14), &Val::None)?));
        ns.set(
            S::e,
            pydantic::Field(
                Args::default()
                    .with(S::default, Val::None)
                    .with(S::gt, Val::Int(0i64))
                    .with(S::strict, Val::Bool(true)),
            )?,
        );
        let made = p::build_class("Bounds", "Bounds", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::model_config,
            pydantic::ConfigDict(
                Args::default()
                    .with(S::extra, __k(45))
                    .with(S::strict, Val::Bool(true))
                    .with(S::validate_assignment, Val::Bool(true)),
            )?,
        );
        let made = p::build_class("Strict", "Strict", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::r#type, "Literal['text']", || Ok(p::getitem(&__k(46), &__k(10))?));
        ns.annotate(S::content, "str", || Ok(__k(8)));
        ns.set(S::content, pydantic::Field(Args::default().with(S::min_length, Val::Int(1i64)))?);
        ns.annotate(S::styles, "list[Literal['bold', 'italic']]", || {
            Ok(p::getitem(&__k(44), &p::getitem(&__k(46), &__k(47))?)?)
        });
        ns.set(S::styles, pydantic::Field(Args::default().with(S::default_factory, __k(44)))?);
        ns.set(
            S::_order,
            p::call1(
                &pydantic::field_validator(Args::from([__k(49)]))?,
                p::functools::classmethod(Args::from([p::Func::plain(&Span__order_10__D, Span__order_10__v, vec![])]))?,
            )?,
        );
        let made = p::build_class("Span", "Span", __NAME, vec![__g(6)?], ns)?;
        made
    });
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::r#type, "Literal['link']", || Ok(p::getitem(&__k(46), &__k(51))?));
        ns.annotate(S::url, "str", || Ok(__k(8)));
        ns.set(S::url, pydantic::Field(Args::default().with(S::min_length, Val::Int(1i64)))?);
        ns.annotate(S::content, "list[Span]", || Ok(p::getitem(&__k(44), &__g(7)?)?));
        ns.set(S::content, pydantic::Field(Args::default().with(S::min_length, Val::Int(1i64)))?);
        ns.set(
            S::_url,
            p::call1(
                &pydantic::field_validator(Args::from([__k(55)]))?,
                p::functools::classmethod(Args::from([p::Func::plain(&Link__url_11__D, Link__url_11__v, vec![])]))?,
            )?,
        );
        let made = p::build_class("Link", "Link", __NAME, vec![__g(6)?], ns)?;
        made
    });
    __set(
        9,
        p::getitem(
            &__k(56),
            &Val::tuple([
                p::getitem(&__k(57), &Val::tuple([__g(7)?, __g(8)?]))?,
                pydantic::Field(Args::default().with(S::discriminator, __k(3)))?,
            ]),
        )?,
    );
    __set(10, p::call(&__k(58), Args::from([__g(9)?]))?);
    __set(11, p::call(&__k(58), Args::from([p::getitem(&__k(44), &__g(9)?)?]))?);
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::r#type, "Kind", || Ok(__g(1)?));
        ns.annotate(S::index, "int | None", || Ok(p::bitor(&__k(14), &Val::None)?));
        ns.set(S::index, pydantic::Field(Args::default().with(S::default, Val::None).with(S::ge, Val::Int(0i64)))?);
        ns.annotate(S::bbox, "tuple[float, float] | None", || {
            Ok(p::bitor(&p::getitem(&__k(59), &Val::tuple([__k(41), __k(41)]))?, &Val::None)?)
        });
        ns.set(S::bbox, Val::None);
        ns.set(
            S::_bbox,
            p::call1(
                &pydantic::field_validator(Args::from([__k(61)]).with(S::mode, __k(62)))?,
                p::functools::classmethod(Args::from([p::Func::plain(&Block__bbox_12__D, Block__bbox_12__v, vec![])]))?,
            )?,
        );
        let made = p::build_class("Block", "Block", __NAME, vec![__g(6)?], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::r#type, "Literal[Kind.TEXT]", || Ok(p::getitem(&__k(46), &p::attr(&__g(1)?, S::TEXT)?)?));
        ns.annotate(S::content, "list[Inline]", || Ok(p::getitem(&__k(44), &__g(9)?)?));
        ns.annotate(S::note, "str | None", || Ok(p::bitor(&__k(8), &Val::None)?));
        ns.set(S::note, pydantic::Field(Args::default().with(S::default, Val::None).with(S::repr, Val::Bool(false)))?);
        let made = p::build_class("Text", "Text", __NAME, vec![__g(12)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(
        14,
        p::getitem(
            &__k(56),
            &Val::tuple([
                p::getitem(&__k(57), &Val::tuple([__g(13)?, __k(63)]))?,
                pydantic::Field(Args::default().with(S::discriminator, __k(3)))?,
            ]),
        )?,
    );
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::_kinds, "ClassVar[tuple[str, ...]]", || {
            Ok(p::getitem(&__k(64), &p::getitem(&__k(59), &Val::tuple([__k(8), Val::Ellipsis]))?)?)
        });
        ns.set(S::_kinds, Val::tuple([p::attr(&__g(1)?, S::TEXT)?]));
        ns.annotate(S::r#type, "Literal[Kind.LIST, Kind.TABLE]", || {
            Ok(p::getitem(&__k(46), &Val::tuple([p::attr(&__g(1)?, S::LIST)?, p::attr(&__g(1)?, S::TABLE)?]))?)
        });
        ns.annotate(S::content, "list[Child]", || Ok(p::getitem(&__k(44), &__g(14)?)?));
        ns.annotate(S::sub, "Literal[Kind.TEXT, 'raw'] | None", || {
            Ok(p::bitor(&p::getitem(&__k(46), &Val::tuple([p::attr(&__g(1)?, S::TEXT)?, __k(65)]))?, &Val::None)?)
        });
        ns.set(S::sub, Val::None);
        ns.annotate(S::merge, "list[Literal[0, 1]] | None", || {
            Ok(p::bitor(&p::getitem(&__k(44), &p::getitem(&__k(46), &__k(66))?)?, &Val::None)?)
        });
        ns.set(S::merge, Val::None);
        ns.set(
            S::first,
            p::functools::property(Args::from([p::Func::plain(&Tree_first_16__D, Tree_first_16__v, vec![])]))?,
        );
        ns.set(
            S::_check,
            p::call1(
                &pydantic::model_validator(Args::default().with(S::mode, __k(69)))?,
                p::Func::plain(&Tree__check_17__D, Tree__check_17__v, vec![]),
            )?,
        );
        let made = p::build_class("Tree", "Tree", __NAME, vec![__g(12)?], ns)?;
        made
    });
    p::call_method(&__g(15)?, S::model_rebuild, Args::default())?;
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::model_config, pydantic::ConfigDict(Args::default().with(S::serialize_by_alias, Val::Bool(true)))?);
        ns.annotate(S::extensions, "dict[str, JsonValue]", || {
            Ok(p::getitem(&__k(70), &Val::tuple([__k(8), __k(71)]))?)
        });
        ns.set(S::extensions, pydantic::Field(Args::default().with(S::default_factory, __k(70)))?);
        ns.annotate(S::schema_version, "Literal['2.0']", || Ok(p::getitem(&__k(46), &__k(72))?));
        ns.set(S::schema_version, __k(72));
        ns.annotate(S::schema_id, "str", || Ok(__k(8)));
        ns.set(S::schema_id, pydantic::Field(Args::default().with(S::alias, __k(73)))?);
        ns.annotate(S::blocks, "list[Child]", || Ok(p::getitem(&__k(44), &__g(14)?)?));
        ns.set(S::blocks, pydantic::Field(Args::default().with(S::default_factory, __k(44)))?);
        ns.set(
            S::_serialize,
            p::call1(
                &pydantic::model_serializer(Args::default().with(S::mode, __k(75)))?,
                p::Func::plain(&Document__serialize_19__D, Document__serialize_19__v, vec![]),
            )?,
        );
        let made = p::build_class("Document", "Document", __NAME, vec![__g(6)?], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::schema_id, "Literal['special']", || Ok(p::getitem(&__k(46), &__k(76))?));
        ns.set(S::schema_id, pydantic::Field(Args::default().with(S::default, __k(76)).with(S::alias, __k(73)))?);
        ns.annotate(S::pages, "list[list[dict[str, Any]]]", || {
            Ok(p::getitem(&__k(44), &p::getitem(&__k(44), &p::getitem(&__k(70), &Val::tuple([__k(8), __k(77)]))?)?)?)
        });
        ns.set(S::pages, Val::list(vec![]));
        let made = p::build_class("Special", "Special", __NAME, vec![__g(16)?], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::left, "str", || Ok(__k(8)));
        ns.set(S::left, __k(78));
        ns.annotate(S::right, "str", || Ok(__k(8)));
        ns.set(
            S::right,
            pydantic::Field(Args::default().with(S::default, __k(78)).with(S::min_length, Val::Int(1i64)))?,
        );
        let made = p::build_class("Inner", "Inner", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        ns.set(S::__doc__, __k(79));
        ns.annotate(S::name, "str", || Ok(__k(8)));
        ns.annotate(S::count, "int", || Ok(__k(14)));
        ns.set(S::count, Val::Int(3i64));
        ns.annotate(S::ratio, "float | None", || Ok(p::bitor(&__k(41), &Val::None)?));
        ns.set(S::ratio, Val::None);
        ns.annotate(S::big, "float | int | None", || Ok(p::bitor(&p::bitor(&__k(41), &__k(14))?, &Val::None)?));
        ns.set(S::big, Val::None);
        ns.annotate(S::enabled, "Literal['auto'] | bool", || Ok(p::bitor(&p::getitem(&__k(46), &__k(80))?, &__k(81))?));
        ns.set(S::enabled, __k(80));
        ns.annotate(S::inner, "Inner", || Ok(__g(18)?));
        ns.set(S::inner, pydantic::Field(Args::default().with(S::default_factory, __g(18)?))?);
        ns.annotate(S::inners, "list[Inner]", || Ok(p::getitem(&__k(44), &__g(18)?)?));
        ns.set(S::inners, Val::list(vec![]));
        ns.annotate(S::table, "dict[str, int]", || Ok(p::getitem(&__k(70), &Val::tuple([__k(8), __k(14)]))?));
        ns.set(S::table, Val::dict(Default::default()));
        ns.annotate(S::kinds, "dict[Kind, Num]", || Ok(p::getitem(&__k(70), &Val::tuple([__g(1)?, __g(3)?]))?));
        ns.set(S::kinds, Val::dict(Default::default()));
        ns.annotate(S::path, "Optional[Path]", || Ok(p::getitem(&__k(82), &::pystd::pathlib::g__Path()?)?));
        ns.set(S::path, Val::None);
        ns.annotate(S::token, "SecretStr | None", || Ok(p::bitor(&__k(83), &Val::None)?));
        ns.set(S::token, pydantic::Field(Args::default().with(S::default, Val::None).with(S::repr, Val::Bool(false)))?);
        ns.annotate(S::hidden, "Any", || Ok(__k(77)));
        ns.set(
            S::hidden,
            pydantic::Field(
                Args::default()
                    .with(S::default, Val::None)
                    .with(S::exclude, Val::Bool(true))
                    .with(S::repr, Val::Bool(false)),
            )?,
        );
        ns.annotate(S::when, "datetime.datetime | None", || {
            Ok(p::bitor(&::pystd::datetime::g__datetime()?, &Val::None)?)
        });
        ns.set(S::when, Val::None);
        ns.annotate(S::names, "tuple[str, ...]", || Ok(p::getitem(&__k(59), &Val::tuple([__k(8), Val::Ellipsis]))?));
        ns.set(S::names, __k(35));
        ns.annotate(S::one, "Literal[1]", || Ok(p::at(&__k(46), 1i64)?));
        ns.set(S::one, Val::Int(1i64));
        ns.annotate(S::yes, "Literal[True]", || Ok(p::getitem(&__k(46), &Val::Bool(true))?));
        ns.set(S::yes, Val::Bool(true));
        ns.annotate(S::pair, "tuple[NonNegativeInt, PositiveInt]", || {
            Ok(p::getitem(&__k(59), &Val::tuple([__k(84), __k(85)]))?)
        });
        ns.set(S::pair, __k(66));
        ns.annotate(S::data, "bytes", || Ok(__k(86)));
        ns.set(S::data, __k(29));
        ns.annotate(S::kind, "Kind", || Ok(__g(1)?));
        ns.set(S::kind, p::attr(&__g(1)?, S::TEXT)?);
        ns.annotate(S::unique, "set[str]", || Ok(p::getitem(&__k(87), &__k(8))?));
        ns.set(S::unique, Val::set(Default::default()));
        let made = p::build_class("Loose", "Loose", __NAME, vec![__k(40)], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    __set(20, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::model_config,
            pydantic::ConfigDict(Args::default().with(S::extra, __k(88)).with(S::frozen, Val::Bool(true)))?,
        );
        ns.annotate(S::a, "int", || Ok(__k(14)));
        ns.set(S::a, Val::Int(1i64));
        let made = p::build_class("Allowed", "Allowed", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::model_config, {
            let mut d24_ = p::Dict::with_capacity(2);
            d24_.insert(__k(89), Val::Bool(true))?;
            d24_.insert(__k(90), Val::Bool(true))?;
            Val::dict(d24_)
        });
        ns.annotate(S::first, "int", || Ok(__k(14)));
        ns.set(S::first, pydantic::Field(Args::default().with(S::alias, __k(91)))?);
        ns.annotate(S::second, "str", || Ok(__k(8)));
        ns.set(
            S::second,
            pydantic::Field(
                Args::default()
                    .with(S::default, __k(92))
                    .with(S::validation_alias, __k(93))
                    .with(S::serialization_alias, __k(94)),
            )?,
        );
        let made = p::build_class("Named", "Named", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(22, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::x, "int", || Ok(__k(14)));
        ns.annotate(S::y, "int", || Ok(__k(14)));
        ns.set(S::y, Val::Int(0i64));
        ns.set(
            S::_old,
            p::call1(
                &pydantic::model_validator(Args::default().with(S::mode, __k(62)))?,
                p::functools::classmethod(Args::from([p::Func::plain(&Before__old_25__D, Before__old_25__v, vec![])]))?,
            )?,
        );
        ns.set(
            S::double,
            pydantic::computed_field(Args::from([p::functools::property(Args::from([p::Func::plain(
                &Before_double_27__D,
                Before_double_27__v,
                vec![],
            )]))?]))?,
        );
        let made = p::build_class("Before", "Before", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::a, "int", || Ok(__k(14)));
        ns.set(S::__init__, p::Func::plain(&Own___init___28__D, Own___init___28__v, vec![]));
        let made = p::build_class("Own", "Own", __NAME, vec![__k(40)], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::top, "Annotated[PositiveInt, Field(description='Top.')]", || {
            Ok(p::getitem(
                &__k(56),
                &Val::tuple([__k(85), pydantic::Field(Args::default().with(S::description, __k(99)))?]),
            )?)
        });
        ns.annotate(S::size, "Annotated[int, Field(ge=2)]", || {
            Ok(p::getitem(
                &__k(56),
                &Val::tuple([__k(14), pydantic::Field(Args::default().with(S::ge, Val::Int(2i64)))?]),
            )?)
        });
        ns.set(S::size, Val::Int(2i64));
        let made = p::build_class("Region", "Region", __NAME, vec![], ns)?;
        made
    });
    __set(24, pydantic::dataclasses::dataclass(Args::from([__g(24)?]))?);
    __set(25, {
        let mut ns = p::Namespace::default();
        ns.annotate(S::anchor, "tuple[int | None, int | None]", || {
            Ok(p::getitem(&__k(59), &Val::tuple([p::bitor(&__k(14), &Val::None)?, p::bitor(&__k(14), &Val::None)?]))?)
        });
        ns.annotate(S::data, "str | None", || Ok(p::bitor(&__k(8), &Val::None)?));
        ns.set(S::data, Val::None);
        let made = p::build_class("Image", "Image", __NAME, vec![], ns)?;
        made
    });
    __set(
        25,
        p::call1(
            &pydantic::dataclasses::dataclass(
                Args::default().with(S::frozen, Val::Bool(true)).with(S::slots, Val::Bool(true)),
            )?,
            __g(25)?,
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
pub fn g__Path() -> R {
    __g(0)
}
pub fn g__Kind() -> R {
    __g(1)
}
pub fn g__Plain() -> R {
    __g(2)
}
pub fn g__Num() -> R {
    __g(3)
}
pub fn g__VALUES() -> R {
    __g(4)
}
pub fn g__Bounds() -> R {
    __g(5)
}
pub fn g__Strict() -> R {
    __g(6)
}
pub fn g__Span() -> R {
    __g(7)
}
pub fn g__Link() -> R {
    __g(8)
}
pub fn g__Inline() -> R {
    __g(9)
}
pub fn g__INLINE() -> R {
    __g(10)
}
pub fn g__INLINES() -> R {
    __g(11)
}
pub fn g__Block() -> R {
    __g(12)
}
pub fn g__Text() -> R {
    __g(13)
}
pub fn g__Child() -> R {
    __g(14)
}
pub fn g__Tree() -> R {
    __g(15)
}
pub fn g__Document() -> R {
    __g(16)
}
pub fn g__Special() -> R {
    __g(17)
}
pub fn g__Inner() -> R {
    __g(18)
}
pub fn g__Loose() -> R {
    __g(19)
}
pub fn g__Allowed() -> R {
    __g(20)
}
pub fn g__Named() -> R {
    __g(21)
}
pub fn g__Before() -> R {
    __g(22)
}
pub fn g__Own() -> R {
    __g(23)
}
pub fn g__Region() -> R {
    __g(24)
}
pub fn g__Image() -> R {
    __g(25)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "annotations" => __k(250),
        "datetime" => ::pystd::datetime::module(),
        "json" => p::json::module(),
        "math" => p::math::module(),
        "deepcopy" => __k(251),
        "Enum" => __k(9),
        "Annotated" => __k(56),
        "Any" => __k(77),
        "ClassVar" => __k(64),
        "Literal" => __k(46),
        "Optional" => __k(82),
        "TypeAlias" => __k(252),
        "Union" => __k(57),
        "AnyHttpUrl" => __k(134),
        "AnyUrl" => __k(132),
        "BaseModel" => __k(40),
        "ConfigDict" => __k(253),
        "Field" => __k(254),
        "JsonValue" => __k(71),
        "NonNegativeInt" => __k(84),
        "PositiveInt" => __k(85),
        "SecretStr" => __k(83),
        "SerializationInfo" => __k(255),
        "SerializerFunctionWrapHandler" => __k(256),
        "TypeAdapter" => __k(58),
        "ValidationError" => __k(0),
        "computed_field" => __k(98),
        "field_validator" => __k(257),
        "model_serializer" => __k(258),
        "model_validator" => __k(259),
        "dataclass" => __k(100),
        "to_json" => __k(260),
        "to_jsonable_python" => __k(261),
        "attempt" => attempt__f(),
        "show" => show__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(29); static __K: p::Globals = p::Globals::new(262); }
static __CONSTS: &[fn() -> Val] = &[
    || p::native_attr(&pydantic::module(), S::ValidationError),
    || Val::str("invalid"),
    || Val::str("  "),
    || Val::str("type"),
    || Val::str("loc"),
    || Val::str("msg"),
    || Val::str("ctx"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::tval(T::Str),
    || p::native_attr(&p::enums::module(), S::Enum),
    || Val::str("text"),
    || Val::str("list"),
    || Val::str("table"),
    || Val::str("b"),
    || p::tval(T::Int),
    || Val::str("nan"),
    || Val::str("inf"),
    || Val::str(""),
    || Val::str("a"),
    || Val::str("12"),
    || Val::str(" 5 "),
    || Val::str("1.5"),
    || Val::str("1e3"),
    || Val::str("true"),
    || Val::str("no"),
    || Val::str("ünï"),
    || Val::str("1_000"),
    || Val::str("0x10"),
    || Val::str("+4"),
    || Val::bytes(b""),
    || Val::bytes(b"ab"),
    || Val::bytes(b"7"),
    || Val::bytes(b"\xff"),
    || Val::str("1"),
    || Val::str("x"),
    || Val::tuple([]),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64)]),
    || Val::tuple([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]),
    || Val::str("a/b"),
    || p::tval(T::Object),
    || p::native_attr(&pydantic::module(), S::BaseModel),
    || p::tval(T::Float),
    || Val::str("abc"),
    || Val::str("^[a-z]+$"),
    || p::tval(T::List),
    || Val::str("forbid"),
    || p::native_attr(&p::typing::module(), S::Literal),
    || Val::tuple([Val::str("bold"), Val::str("italic")]),
    || Val::str("too many styles"),
    || Val::str("styles"),
    || p::tval(T::ClassMethod),
    || Val::str("link"),
    || Val::str(" "),
    || Val::str("bad url"),
    || Val::str("no x"),
    || Val::str("url"),
    || p::native_attr(&p::typing::module(), S::Annotated),
    || p::native_attr(&p::typing::module(), S::Union),
    || p::native_attr(&pydantic::module(), S::TypeAdapter),
    || p::tval(T::Tuple),
    || Val::str("bbox must have two numbers"),
    || Val::str("bbox"),
    || Val::str("before"),
    || Val::str("Tree"),
    || p::native_attr(&p::typing::module(), S::ClassVar),
    || Val::str("raw"),
    || Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
    || p::tval(T::Property),
    || Val::str("index too large"),
    || Val::str("after"),
    || p::tval(T::Dict),
    || p::native_attr(&pydantic::module(), S::JsonValue),
    || Val::str("2.0"),
    || Val::str("schema"),
    || Val::tuple([Val::str("schema_id"), Val::str("schema_version"), Val::str("extensions")]),
    || Val::str("wrap"),
    || Val::str("special"),
    || p::native_attr(&p::typing::module(), S::Any),
    || Val::str("$"),
    || Val::str("Everything that is not strict."),
    || Val::str("auto"),
    || p::tval(T::Bool),
    || p::native_attr(&p::typing::module(), S::Optional),
    || p::native_attr(&pydantic::module(), S::SecretStr),
    || p::native_attr(&pydantic::module(), S::NonNegativeInt),
    || p::native_attr(&pydantic::module(), S::PositiveInt),
    || p::tval(T::Bytes),
    || p::tval(T::Set),
    || Val::str("allow"),
    || Val::str("hide_input_in_errors"),
    || Val::str("populate_by_name"),
    || Val::str("firstName"),
    || Val::str("s"),
    || Val::str("Second"),
    || Val::str("SECOND"),
    || Val::str("stack"),
    || Val::str("stack was removed"),
    || Val::str("xx"),
    || p::native_attr(&pydantic::module(), S::computed_field),
    || Val::str("Top."),
    || p::native_attr(&pydantic::dataclasses::module(), S::dataclass),
    || Val::str("  dump"),
    || Val::str("  json"),
    || Val::str("json"),
    || Val::str("  text"),
    || Val::str("  set"),
    || Val::str("int"),
    || Val::str("float"),
    || Val::str("str"),
    || Val::str("bool"),
    || Val::str("bytes"),
    || Val::str("list[int]"),
    || Val::str("dict"),
    || Val::str("tuple"),
    || Val::str("pair"),
    || Val::str("set"),
    || Val::str("opt"),
    || Val::str("float|int"),
    || Val::tuple([Val::str("auto"), Val::Int(1i64)]),
    || Val::str("kind"),
    || Val::str("plain"),
    || Val::str("num"),
    || Val::str("literal"),
    || Val::str("path"),
    || Val::str("any"),
    || Val::str("secret"),
    || Val::str("union"),
    || Val::str("pos"),
    || Val::str("str|int"),
    || Val::str("frozen"),
    || p::tval(T::FrozenSet),
    || Val::str("listany"),
    || p::native_attr(&pydantic::module(), S::AnyUrl),
    || Val::str("http"),
    || p::native_attr(&pydantic::module(), S::AnyHttpUrl),
    || Val::str("when"),
    || {
        Val::tuple([
            Val::str("int"),
            Val::str("float"),
            Val::str("str"),
            Val::str("bool"),
            Val::str("list[int]"),
            Val::str("tuple"),
            Val::str("opt"),
            Val::str("kind"),
            Val::str("literal"),
            Val::str("union"),
            Val::str("dict"),
            Val::str("json"),
            Val::str("float|int"),
        ])
    },
    || {
        Val::tuple([
            Val::str("1"),
            Val::str("1.0"),
            Val::str("1.5"),
            Val::str("\"1\""),
            Val::str("\"text\""),
            Val::str("null"),
            Val::str("true"),
            Val::str("[1, 2]"),
            Val::str("[\"1\"]"),
            Val::str("{\"a\": 1}"),
            Val::str("nan"),
            Val::str("[1"),
            Val::str(""),
            Val::str("{\"a\": 1, \"a\": 2}"),
            Val::str("1e400"),
            Val::str("12345678901234567890123"),
        ])
    },
    || Val::tuple([Val::str("url"), Val::str("http"), Val::str("when")]),
    || {
        Val::tuple([
            Val::str("2024-01-02"),
            Val::str("2024-01-02T03:04:05"),
            Val::str("2024-01-02T03:04:05Z"),
            Val::str("2024-01-02 03:04:05.25+02:00"),
            Val::Int(0i64),
            Val::Int(1700000000i64),
            Val::Float(1700000000.5f64),
            Val::str("x"),
            Val::str("2024-13-01"),
        ])
    },
    || {
        Val::tuple([
            Val::str("http://a.b"),
            Val::str("HTTPS://User:pw@Example.COM:443/a/../b?q=1 2#f"),
            Val::str("http://"),
            Val::str("ftp://x/y"),
            Val::str("a.b"),
            Val::str("mailto:x@y.z"),
            Val::str("http://[::1]:80/"),
            Val::str("https://bücher.de/ü"),
            Val::str("file:///etc/x"),
            Val::str("http://a b"),
        ])
    },
    || p::native_attr(&p::math::module(), S::inf),
    || Val::str("c"),
    || Val::str("abcde"),
    || Val::str("ab1"),
    || Val::str("d"),
    || Val::str("e"),
    || Val::str("4"),
    || Val::str("zz"),
    || Val::str("3"),
    || Val::str("0.5"),
    || Val::str("content"),
    || Val::str("hi"),
    || Val::str("italic"),
    || Val::str("bold"),
    || Val::str("HTTP://A"),
    || Val::str("other"),
    || Val::str("extra"),
    || Val::tuple([Val::str("bold")]),
    || Val::str("odd"),
    || Val::str("a b"),
    || Val::str("index"),
    || Val::str("sub"),
    || Val::str("merge"),
    || Val::str("note"),
    || Val::str("__all__"),
    || Val::str("changed"),
    || p::builtins::function(S::setattr).unwrap_or_default(),
    || Val::tuple([Val::str("index"), Val::Int(7i64)]),
    || Val::tuple([Val::str("index"), Val::Int((-1i64))]),
    || Val::tuple([Val::str("index"), Val::Int(200i64)]),
    || Val::tuple([Val::str("index"), Val::str("7")]),
    || Val::tuple([Val::str("type"), Val::str("list")]),
    || Val::tuple([Val::str("type"), Val::str("text")]),
    || Val::tuple([Val::str("nope"), Val::Int(1i64)]),
    || Val::tuple([Val::str("first"), Val::Int(1i64)]),
    || Val::tuple([Val::str("sub"), Val::str("raw")]),
    || Val::str("get"),
    || Val::str("class get"),
    || Val::str("schema_id"),
    || Val::str("extensions"),
    || Val::str("y"),
    || Val::tuple([Val::Int(1i64)]),
    || Val::str("schema_version"),
    || Val::str("blocks"),
    || Val::str("k"),
    || Val::str("exclude_defaults"),
    || Val::str("by_alias"),
    || Val::str("exclude"),
    || Val::str("include"),
    || Val::str("mode"),
    || Val::str("exclude_unset"),
    || Val::tuple([Val::str("bbox"), Val::str("kind"), Val::str("kinds")]),
    || Val::str("name"),
    || Val::str("n"),
    || Val::str("count"),
    || Val::str("ratio"),
    || Val::str("enabled"),
    || Val::str("big"),
    || Val::str("on"),
    || Val::str("maybe"),
    || Val::str("inner"),
    || Val::str("left"),
    || Val::str("("),
    || Val::str("inners"),
    || Val::str(")"),
    || Val::str("right"),
    || Val::str("kinds"),
    || Val::str("2"),
    || Val::str("none"),
    || Val::str("a//b"),
    || Val::str("token"),
    || Val::str("pw"),
    || Val::str("hidden"),
    || Val::str("2024-01-02"),
    || Val::str("names"),
    || Val::str("one"),
    || Val::str("yes"),
    || Val::str("data"),
    || Val::str("unique"),
    || Val::str("z"),
    || Val::str("2024-01-02T03:04:05Z"),
    || Val::bytes(b"x"),
    || Val::str("é\n\"</"),
    || Val::str("hash"),
    || Val::str("free"),
    || Val::str("first"),
    || Val::str("t"),
    || Val::str("second"),
    || Val::str("u"),
    || Val::str("own"),
    || Val::str("positional"),
    || {
        Val::str(
            "{\"name\": \"é\", \"names\": [\"a\"], \"table\": {\"a\": 1.0}, \"when\": \"2024-01-02T00:00:00\", \"path\": \"x\", \"data\": \"yz\", \"pair\": [1, 2]}",
        )
    },
    || Val::str("{\"type\": \"list\", \"content\": 5, \"index\": 1.0}"),
    || Val::str("{\"type\": "),
    || Val::str("[1]"),
    || Val::str("strict"),
    || Val::str("construct"),
    || {
        Val::tuple([
            Val::tuple([Val::Int(1i64), Val::Int(2i64)]),
            Val::tuple([Val::Int(0i64), Val::Int(1i64)]),
            Val::tuple([Val::str("3"), Val::Int(4i64)]),
        ])
    },
    || Val::str("region"),
    || Val::str("image"),
    || Val::tuple([Val::Int(1i64), Val::None]),
    || Val::str("image eq"),
    || Val::str("json value"),
    || Val::str("f"),
    || Val::str("i"),
    || Val::str("json text"),
    || p::native_attr(&p::math::module(), S::nan),
    || Val::str("é"),
    || Val::str("\u{7f}\u{1f}\u{2028}"),
    || p::stub("__future__.annotations"),
    || p::native_attr(&p::copy::module(), S::deepcopy),
    || p::native_attr(&p::typing::module(), S::TypeAlias),
    || p::native_attr(&pydantic::module(), S::ConfigDict),
    || p::native_attr(&pydantic::module(), S::Field),
    || p::native_attr(&pydantic::module(), S::SerializationInfo),
    || p::native_attr(&pydantic::module(), S::SerializerFunctionWrapHandler),
    || p::native_attr(&pydantic::module(), S::field_validator),
    || p::native_attr(&pydantic::module(), S::model_serializer),
    || p::native_attr(&pydantic::module(), S::model_validator),
    || p::native_attr(&pydantic::core::module(), S::to_json),
    || p::native_attr(&pydantic::core::module(), S::to_jsonable_python),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "Path", "Kind", "Plain", "Num", "VALUES", "Bounds", "Strict", "Span", "Link", "Inline", "INLINE", "INLINES",
    "Block", "Text", "Child", "Tree", "Document", "Special", "Inner", "Loose", "Allowed", "Named", "Before", "Own",
    "Region", "Image", "attempt", "show", "run",
];
pub fn attempt(mut label: Val, mut f: Val) -> R {
    let mut v = Val::Unbound;
    let mut e = Val::Unbound;
    let r2_: R<()> = 'try1_: {
        v = p::t!('try1_, p::call(&f, Args::default()));
        p::t!('try1_, p::builtins::print(Args::from([label.clone(), p::t!('try1_, p::attr(&Val::Class(p::class_of(&v)), S::__name__)), Val::Str(p::t!('try1_, p::repr(&v)))])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.matches(&__k(0))? {
                e = e3_.val();
                p::builtins::print(Args::from([label.clone(), __k(1), Val::Str(p::str(&e)?)]))?;
                p::builtins::print(Args::from([
                    __k(2),
                    p::call_method(&e, S::error_count, Args::default())?,
                    p::attr(&e, S::title)?,
                    {
                        let mut v4_: Vec<Val> = vec![];
                        let mut it5_ = p::iter(&p::call_method(&e, S::errors, Args::default())?)?;
                        while let Some(t6_) = it5_.next()? {
                            let mut x = Val::Unbound;
                            x = t6_;
                            v4_.push(Val::tuple([
                                p::getitem(&x, &__k(3))?,
                                p::getitem(&x, &__k(4))?,
                                p::getitem(&x, &__k(5))?,
                                {
                                    let t7_ = p::call_method(&x, S::get, Args::from([__k(6)]))?;
                                    if p::truthy(&t7_)? {
                                        p::builtins::sorted(Args::from([p::call(
                                            &__k(7),
                                            Args::from([
                                                __k(8),
                                                p::call_method(&p::getitem(&x, &__k(6))?, S::items, Args::default())?,
                                            ]),
                                        )?]))?
                                    } else {
                                        t7_
                                    }
                                },
                            ]));
                        }
                        Val::list(v4_)
                    },
                ]))?;
                e = Val::Unbound;
            } else if e3_.is(T::Exception) {
                e = e3_.val();
                p::builtins::print(Args::from([
                    label.clone(),
                    p::attr(&Val::Class(p::class_of(&e)), S::__name__)?,
                    e.clone(),
                ]))?;
                e = Val::Unbound;
            } else {
                return Err(e3_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn attempt__v(a: &mut [Val]) -> R {
    attempt(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static attempt__D: p::FnDef = p::FnDef {
    name: "attempt",
    qualname: "attempt",
    module: __NAME,
    params: &[(S::label, p::Kind::Normal), (S::f, p::Kind::Normal)],
};
pub fn attempt__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&attempt__D, attempt__v, vec![]))
}
pub fn Span__order_10(mut cls: Val, mut value: Val) -> R {
    if p::gt(p::len(&value)?, 2i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(48)]))?);
            return Err(e);
        }
    }
    return Ok(p::builtins::sorted(Args::from([p::construct(T::Set, Args::from([value.clone()]))?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Span__order_10__v(a: &mut [Val]) -> R {
    Span__order_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Span__order_10__D: p::FnDef = p::FnDef {
    name: "_order",
    qualname: "Span._order",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Link__url_11(mut cls: Val, mut value: Val) -> R {
    if p::contains(&value, &__k(52))? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(53)]))?);
            return Err(e);
        }
    }
    if !!p::eq_str(&value, "x")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(54)])).unwrap_or_else(|e| e.val())));
    }
    return Ok(p::call_method(&value, S::lower, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Link__url_11__v(a: &mut [Val]) -> R {
    Link__url_11(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Link__url_11__D: p::FnDef = p::FnDef {
    name: "_url",
    qualname: "Link._url",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Block__bbox_12(mut cls: Val, mut value: Val) -> R {
    if value.is_none() {
        return Ok(Val::None);
    }
    if (!(p::is_a(&value, T::List) || p::is_a(&value, T::Tuple)) || p::ne(p::len(&value)?, 2i64)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(60)]))?);
            return Err(e);
        }
    }
    return Ok(Val::tuple({
        let mut v13_: Vec<Val> = vec![];
        let mut it14_ = p::iter(&value)?;
        while let Some(t15_) = it14_.next()? {
            let mut v = Val::Unbound;
            v = t15_;
            v13_.push(p::builtins::float(&v)?);
        }
        v13_
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Block__bbox_12__v(a: &mut [Val]) -> R {
    Block__bbox_12(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Block__bbox_12__D: p::FnDef = p::FnDef {
    name: "_bbox",
    qualname: "Block._bbox",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Tree_first_16(mut self_: Val) -> R {
    return Ok(p::at(&p::attr(&self_, S::content)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tree_first_16__v(a: &mut [Val]) -> R {
    Tree_first_16(std::mem::take(&mut a[0]))
}
static Tree_first_16__D: p::FnDef =
    p::FnDef { name: "first", qualname: "Tree.first", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Tree__check_17(mut self_: Val) -> R {
    if p::eq(p::len(&p::attr(&self_, S::content)?)?, 0i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([{
                    let mut s18_ = String::new();
                    p::piece(&mut s18_, &p::attr(&self_, S::r#type)?, ' ', "")?;
                    s18_.push_str(" must not be empty");
                    Val::str(s18_)
                }]),
            )?);
            return Err(e);
        }
    }
    if (!p::attr(&self_, S::index)?.is_none() && p::gt(&p::attr(&self_, S::index)?, 100i64)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(68)]))?);
            return Err(e);
        }
    }
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tree__check_17__v(a: &mut [Val]) -> R {
    Tree__check_17(std::mem::take(&mut a[0]))
}
static Tree__check_17__D: p::FnDef =
    p::FnDef { name: "_check", qualname: "Tree._check", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Document__serialize_19(mut self_: Val, mut handler: Val, mut info: Val) -> R {
    let mut payload = Val::Unbound;
    let mut use_alias = Val::Unbound;
    let mut name = Val::Unbound;
    let mut key = Val::Unbound;
    payload = p::call(&handler, Args::from([self_.clone()]))?;
    use_alias = Val::Bool(!p::same(&p::attr(&info, S::by_alias)?, &Val::Bool(false)));
    let mut it20_ = p::iter(&__k(74))?;
    'l22_: while let Some(t21_) = it20_.next()? {
        name = t21_;
        if (p::truthy(&p::attr(&info, S::exclude)?)? && p::contains(&p::attr(&info, S::exclude)?, &name)?) {
            continue 'l22_;
        }
        if (!p::attr(&info, S::include)?.is_none() && !p::contains(&p::attr(&info, S::include)?, &name)?) {
            continue 'l22_;
        }
        key = (if (p::eq_str(&name, "schema_id")? && p::truthy(&use_alias)?) { __k(73) } else { name.clone() });
        if !p::contains(&payload, &key)? {
            let t23_ =
                p::copy::deepcopy(Args::from([p::builtins::getattr(Args::from([self_.clone(), name.clone()]))?]))?;
            p::setitem(&payload, &key, t23_)?;
        }
    }
    return Ok(payload.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Document__serialize_19__v(a: &mut [Val]) -> R {
    Document__serialize_19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Document__serialize_19__D: p::FnDef = p::FnDef {
    name: "_serialize",
    qualname: "Document._serialize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::handler, p::Kind::Normal), (S::info, p::Kind::Normal)],
};
pub fn Before__old_25(mut cls: Val, mut value: Val) -> R {
    if (p::is_a(&value, T::Dict) && p::contains(&value, &__k(95))?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(96)]))?);
            return Err(e);
        }
    }
    if (p::is_a(&value, T::Dict) && p::contains(&value, &__k(97))?) {
        return Ok({
            let mut d26_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d26_, &value)?;
            d26_.insert(__k(34), p::getitem(&value, &__k(97))?)?;
            Val::dict(d26_)
        });
    }
    return Ok(value.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Before__old_25__v(a: &mut [Val]) -> R {
    Before__old_25(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Before__old_25__D: p::FnDef = p::FnDef {
    name: "_old",
    qualname: "Before._old",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Before_double_27(mut self_: Val) -> R {
    return Ok(p::mul(&p::attr(&self_, S::x)?, 2i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Before_double_27__v(a: &mut [Val]) -> R {
    Before_double_27(std::mem::take(&mut a[0]))
}
static Before_double_27__D: p::FnDef =
    p::FnDef { name: "double", qualname: "Before.double", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Own___init___28(mut self_: Val, mut value: Val, mut rest: Val) -> R {
    p::super_call(&__g(23)?, &self_, S::__init__, {
        let mut a29_ = Args::default();
        a29_ = a29_.with(S::a, value.clone());
        a29_.extend_kw(&rest)?;
        a29_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Own___init___28__v(a: &mut [Val]) -> R {
    Own___init___28(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Own___init___28__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Own.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::value, p::Kind::Normal), (S::rest, p::Kind::Keywords)],
};
pub fn show(mut v: Val) -> R {
    p::builtins::print(Args::from([__k(101), p::call_method(&v, S::model_dump, Args::default())?]))?;
    p::builtins::print(Args::from([
        __k(102),
        p::call_method(&v, S::model_dump, Args::default().with(S::mode, __k(103)))?,
    ]))?;
    p::builtins::print(Args::from([__k(104), p::call_method(&v, S::model_dump_json, Args::default())?]))?;
    p::builtins::print(Args::from([__k(105), p::builtins::sorted(Args::from([p::attr(&v, S::model_fields_set)?]))?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn show__v(a: &mut [Val]) -> R {
    show(std::mem::take(&mut a[0]))
}
static show__D: p::FnDef =
    p::FnDef { name: "show", qualname: "show", module: __NAME, params: &[(S::v, p::Kind::Normal)] };
pub fn show__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&show__D, show__v, vec![]))
}
static run_lambda_40__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_42__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_47__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_52__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_57__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_59__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_77__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_103__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_105__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_125__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_assign_132__D: p::FnDef = p::FnDef {
    name: "assign",
    qualname: "run.<locals>.assign",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
static run_lambda_139__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_140__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_141() -> R {
    Ok(p::attr(&__g(15)?, S::index)?)
}
fn run_lambda_141__v(a: &mut [Val]) -> R {
    run_lambda_141()
}
static run_lambda_141__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_159__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_161__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_214__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_223() -> R {
    Ok(Val::Int(p::hash_of(&p::call(&__g(18)?, Args::default())?)?))
}
fn run_lambda_223__v(a: &mut [Val]) -> R {
    run_lambda_223()
}
static run_lambda_223__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_226__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_235__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_245__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_246() -> R {
    Ok(p::call(&__g(23)?, Args::from([Val::Int(4i64)]))?)
}
fn run_lambda_246__v(a: &mut [Val]) -> R {
    run_lambda_246()
}
static run_lambda_246__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_247() -> R {
    Ok(p::call(&__g(23)?, Args::from([__k(220)]))?)
}
fn run_lambda_247__v(a: &mut [Val]) -> R {
    run_lambda_247()
}
static run_lambda_247__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_248() -> R {
    Ok(p::call(&__g(18)?, Args::from([__k(18)]))?)
}
fn run_lambda_248__v(a: &mut [Val]) -> R {
    run_lambda_248()
}
static run_lambda_248__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_249() -> R {
    Ok(p::call_method(&__g(19)?, S::model_validate_json, Args::from([__k(232)]))?)
}
fn run_lambda_249__v(a: &mut [Val]) -> R {
    run_lambda_249()
}
static run_lambda_249__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_250__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_251() -> R {
    Ok(p::call_method(&__g(15)?, S::model_validate_json, Args::from([__k(233)]))?)
}
fn run_lambda_251__v(a: &mut [Val]) -> R {
    run_lambda_251()
}
static run_lambda_251__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_252() -> R {
    Ok(p::call_method(&__g(15)?, S::model_validate_json, Args::from([__k(234)]))?)
}
fn run_lambda_252__v(a: &mut [Val]) -> R {
    run_lambda_252()
}
static run_lambda_252__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_253() -> R {
    Ok(p::call_method(&__g(15)?, S::model_validate_json, Args::from([__k(235)]))?)
}
fn run_lambda_253__v(a: &mut [Val]) -> R {
    run_lambda_253()
}
static run_lambda_253__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_254() -> R {
    Ok(p::call_method(
        &__g(18)?,
        S::model_validate,
        Args::from([{
            let mut d255_ = p::Dict::with_capacity(1);
            d255_.insert(__k(202), Val::Int(5i64))?;
            Val::dict(d255_)
        }])
        .with(S::strict, Val::Bool(true)),
    )?)
}
fn run_lambda_254__v(a: &mut [Val]) -> R {
    run_lambda_254()
}
static run_lambda_254__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_256() -> R {
    Ok(p::call_method(
        &__g(18)?,
        S::model_construct,
        Args::default().with(S::left, Val::Int(5i64)).with(S::other, Val::Int(2i64)),
    )?)
}
fn run_lambda_256__v(a: &mut [Val]) -> R {
    run_lambda_256()
}
static run_lambda_256__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_261__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_263() -> R {
    Ok(p::call(&__g(24)?, Args::default().with(S::top, Val::Int(2i64)))?)
}
fn run_lambda_263__v(a: &mut [Val]) -> R {
    run_lambda_263()
}
static run_lambda_263__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_264() -> R {
    Ok(p::call(&__g(24)?, Args::default())?)
}
fn run_lambda_264__v(a: &mut [Val]) -> R {
    run_lambda_264()
}
static run_lambda_264__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_265() -> R {
    Ok(p::call(&__g(25)?, Args::from([__k(241)]))?)
}
fn run_lambda_265__v(a: &mut [Val]) -> R {
    run_lambda_265()
}
static run_lambda_265__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_266() -> R {
    Ok(p::call(
        &__g(25)?,
        Args::default().with(S::anchor, Val::list(vec![Val::Int(1i64), __k(208)])).with(S::data, __k(34)),
    )?)
}
fn run_lambda_266__v(a: &mut [Val]) -> R {
    run_lambda_266()
}
static run_lambda_266__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_267() -> R {
    Ok(p::call(&__g(25)?, Args::from([__k(182)]))?)
}
fn run_lambda_267__v(a: &mut [Val]) -> R {
    run_lambda_267()
}
static run_lambda_267__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_268() -> R {
    Ok(p::eq_v(&p::call(&__g(25)?, Args::from([__k(241)]))?, &p::call(&__g(25)?, Args::from([__k(241)]))?)?)
}
fn run_lambda_268__v(a: &mut [Val]) -> R {
    run_lambda_268()
}
static run_lambda_268__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_269() -> R {
    Ok(pydantic::core::to_jsonable_python(Args::from([{
        let mut d270_ = p::Dict::with_capacity(6);
        d270_.insert(
            __k(18),
            Val::list(vec![
                p::call(&__g(18)?, Args::default())?,
                p::attr(&__g(1)?, S::TEXT)?,
                p::call(&::pystd::pathlib::g__Path()?, Args::from([__k(34)]))?,
                __k(36),
                p::set_of(vec![Val::Int(3i64)])?,
            ]),
        )?;
        d270_.insert(Val::Int(1i64), __k(222))?;
        d270_.insert(
            __k(227),
            p::call(
                &::pystd::datetime::g__datetime()?,
                Args::from([Val::Int(2024i64), Val::Int(1i64), Val::Int(2i64)]),
            )?,
        )?;
        d270_.insert(__k(244), Val::Float(1.0f64))?;
        d270_.insert(__k(194), Val::None)?;
        d270_.insert(__k(245), __k(141))?;
        Val::dict(d270_)
    }]))?)
}
fn run_lambda_269__v(a: &mut [Val]) -> R {
    run_lambda_269()
}
static run_lambda_269__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_271() -> R {
    Ok(pydantic::core::to_json(Args::from([{
        let mut d272_ = p::Dict::with_capacity(2);
        d272_.insert(
            __k(18),
            Val::list(vec![
                p::call(&__g(18)?, Args::default())?,
                p::attr(&__g(1)?, S::TEXT)?,
                Val::Float(1e+22f64),
                Val::Float(1e-07f64),
                Val::Float(0.1f64),
                Val::Float(1.0f64),
                __k(247),
                p::pow(2i64, 70i64)?,
            ]),
        )?;
        d272_.insert(__k(248), __k(249))?;
        Val::dict(d272_)
    }]))?)
}
fn run_lambda_271__v(a: &mut [Val]) -> R {
    run_lambda_271()
}
static run_lambda_271__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_273() -> R {
    Ok(pydantic::core::to_json(
        Args::from([Val::list(vec![Val::Int(1i64), Val::dict(Default::default()), Val::list(vec![]), {
            let mut d274_ = p::Dict::with_capacity(1);
            d274_.insert(__k(18), Val::list(vec![]))?;
            Val::dict(d274_)
        }])])
        .with(S::indent, Val::Int(2i64)),
    )?)
}
fn run_lambda_273__v(a: &mut [Val]) -> R {
    run_lambda_273()
}
static run_lambda_273__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_275() -> R {
    Ok(pydantic::core::to_json(Args::from([p::construct(T::Object, Args::default())?]))?)
}
fn run_lambda_275__v(a: &mut [Val]) -> R {
    run_lambda_275()
}
static run_lambda_275__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run() -> R {
    let mut adapters = Val::Unbound;
    let mut name = Val::Unbound;
    let t = p::Cell::empty();
    let a = p::Cell::empty();
    let v = p::Cell::empty();
    let s = p::Cell::empty();
    let kw = p::Cell::empty();
    let mut good = Val::Unbound;
    let mut link = Val::Unbound;
    let mut text = Val::Unbound;
    let mut tree = Val::Unbound;
    let mut c = Val::Unbound;
    let mut d = Val::Unbound;
    let mut e = Val::Unbound;
    let mut assign = Val::Unbound;
    let n = p::Cell::empty();
    let mut doc = Val::Unbound;
    let mut m = Val::Unbound;
    let mut big = Val::Unbound;
    adapters = {
        let mut d30_ = p::Dict::with_capacity(29);
        d30_.insert(__k(106), __k(14))?;
        d30_.insert(__k(107), __k(41))?;
        d30_.insert(__k(108), __k(8))?;
        d30_.insert(__k(109), __k(81))?;
        d30_.insert(__k(110), __k(86))?;
        d30_.insert(__k(111), p::getitem(&__k(44), &__k(14))?)?;
        d30_.insert(__k(112), p::getitem(&__k(70), &Val::tuple([__k(8), __k(14)]))?)?;
        d30_.insert(__k(113), p::getitem(&__k(59), &Val::tuple([__k(14), Val::Ellipsis]))?)?;
        d30_.insert(__k(114), p::getitem(&__k(59), &Val::tuple([__k(14), __k(8)]))?)?;
        d30_.insert(__k(115), p::getitem(&__k(87), &__k(14))?)?;
        d30_.insert(__k(116), p::bitor(&__k(14), &Val::None)?)?;
        d30_.insert(__k(117), p::bitor(&p::bitor(&__k(41), &__k(14))?, &Val::None)?)?;
        d30_.insert(__k(80), p::bitor(&p::getitem(&__k(46), &__k(118))?, &__k(81))?)?;
        d30_.insert(__k(119), __g(1)?)?;
        d30_.insert(__k(120), __g(2)?)?;
        d30_.insert(__k(121), __g(3)?)?;
        d30_.insert(
            __k(122),
            p::getitem(&__k(46), &Val::tuple([p::attr(&__g(1)?, S::TEXT)?, __k(65), Val::Int(2i64), Val::None]))?,
        )?;
        d30_.insert(__k(103), __k(71))?;
        d30_.insert(__k(123), ::pystd::pathlib::g__Path()?)?;
        d30_.insert(__k(124), __k(77))?;
        d30_.insert(__k(125), __k(83))?;
        d30_.insert(__k(126), p::bitor(&p::bitor(&__k(14), &__k(8))?, &p::getitem(&__k(44), &__k(14))?)?)?;
        d30_.insert(__k(127), __k(85))?;
        d30_.insert(__k(128), p::bitor(&__k(8), &__k(14))?)?;
        d30_.insert(__k(129), p::getitem(&__k(130), &__k(8))?)?;
        d30_.insert(__k(131), __k(44))?;
        d30_.insert(__k(55), __k(132))?;
        d30_.insert(__k(133), __k(134))?;
        d30_.insert(__k(135), ::pystd::datetime::g__datetime()?)?;
        Val::dict(d30_)
    };
    let mut it31_ = p::iter(&p::call_method(&adapters, S::items, Args::default())?)?;
    'l33_: while let Some(t32_) = it31_.next()? {
        let [t34_, t35_] = p::unpack::<2>(&t32_)?;
        name = t34_;
        t.set(t35_);
        a.set(p::call(&__k(58), Args::from([t.get("t")?]))?);
        let mut it36_ = p::iter(&__g(4)?)?;
        'l38_: while let Some(t37_) = it36_.next()? {
            v.set(t37_);
            attempt(
                {
                    let mut s39_ = String::new();
                    p::piece(&mut s39_, &name, ' ', "")?;
                    s39_.push_str(" ");
                    p::piece(&mut s39_, &v.get("v")?, 'r', ".40")?;
                    Val::str(s39_)
                },
                {
                    let a = a.clone();
                    let v = v.clone();
                    p::Func::closure(
                        &run_lambda_40__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            let mut v = v.clone();
                            Ok(p::call_method(&a.get("a")?, S::validate_python, Args::from([v.get("v")?]))?)
                        },
                        vec![],
                    )
                },
            )?;
            if p::contains(&__k(136), &name)? {
                attempt(
                    {
                        let mut s41_ = String::new();
                        p::piece(&mut s41_, &name, ' ', "")?;
                        s41_.push_str(" strict ");
                        p::piece(&mut s41_, &v.get("v")?, 'r', ".40")?;
                        Val::str(s41_)
                    },
                    {
                        let a = a.clone();
                        let v = v.clone();
                        p::Func::closure(
                            &run_lambda_42__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut a = a.clone();
                                let mut v = v.clone();
                                Ok(p::call_method(
                                    &a.get("a")?,
                                    S::validate_python,
                                    Args::from([v.get("v")?]).with(S::strict, Val::Bool(true)),
                                )?)
                            },
                            vec![],
                        )
                    },
                )?;
            }
        }
        let mut it43_ = p::iter(&__k(137))?;
        'l45_: while let Some(t44_) = it43_.next()? {
            s.set(t44_);
            if p::contains(&__k(138), &name)? {
                continue 'l45_;
            }
            attempt(
                {
                    let mut s46_ = String::new();
                    p::piece(&mut s46_, &name, ' ', "")?;
                    s46_.push_str(" json ");
                    p::piece(&mut s46_, &s.get("s")?, ' ', "")?;
                    Val::str(s46_)
                },
                {
                    let a = a.clone();
                    let s = s.clone();
                    p::Func::closure(
                        &run_lambda_47__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut a = a.clone();
                            let mut s = s.clone();
                            Ok(p::call_method(&a.get("a")?, S::validate_json, Args::from([s.get("s")?]))?)
                        },
                        vec![],
                    )
                },
            )?;
        }
    }
    let mut it48_ = p::iter(&__k(139))?;
    'l50_: while let Some(t49_) = it48_.next()? {
        s.set(t49_);
        attempt(
            {
                let mut s51_ = String::new();
                s51_.push_str("when ");
                p::piece(&mut s51_, &s.get("s")?, ' ', "")?;
                Val::str(s51_)
            },
            {
                let s = s.clone();
                p::Func::closure(
                    &run_lambda_52__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut s = s.clone();
                        Ok(p::call_method(
                            &p::call(&__k(58), Args::from([::pystd::datetime::g__datetime()?]))?,
                            S::validate_python,
                            Args::from([s.get("s")?]),
                        )?)
                    },
                    vec![],
                )
            },
        )?;
    }
    let mut it53_ = p::iter(&__k(140))?;
    'l55_: while let Some(t54_) = it53_.next()? {
        s.set(t54_);
        attempt(
            {
                let mut s56_ = String::new();
                s56_.push_str("any url ");
                p::piece(&mut s56_, &s.get("s")?, ' ', "")?;
                Val::str(s56_)
            },
            {
                let s = s.clone();
                p::Func::closure(
                    &run_lambda_57__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut s = s.clone();
                        Ok(Val::Str(p::str(&p::call_method(
                            &p::call(&__k(58), Args::from([__k(132)]))?,
                            S::validate_python,
                            Args::from([s.get("s")?]),
                        )?)?))
                    },
                    vec![],
                )
            },
        )?;
        attempt(
            {
                let mut s58_ = String::new();
                s58_.push_str("http url ");
                p::piece(&mut s58_, &s.get("s")?, ' ', "")?;
                Val::str(s58_)
            },
            {
                let s = s.clone();
                p::Func::closure(
                    &run_lambda_59__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut s = s.clone();
                        Ok(Val::Str(p::str(&p::call(&__k(134), Args::from([s.get("s")?]))?)?))
                    },
                    vec![],
                )
            },
        )?;
    }
    let mut it60_ = p::iter(&Val::tuple([
        Val::dict(Default::default()),
        {
            let mut d62_ = p::Dict::with_capacity(1);
            d62_.insert(__k(18), Val::Int(11i64))?;
            Val::dict(d62_)
        },
        {
            let mut d63_ = p::Dict::with_capacity(2);
            d63_.insert(__k(18), Val::Int((-1i64)))?;
            d63_.insert(__k(13), Val::Int(0i64))?;
            Val::dict(d63_)
        },
        {
            let mut d64_ = p::Dict::with_capacity(1);
            d64_.insert(__k(13), __k(141))?;
            Val::dict(d64_)
        },
        {
            let mut d65_ = p::Dict::with_capacity(1);
            d65_.insert(__k(13), Val::Float(1.5f64))?;
            Val::dict(d65_)
        },
        {
            let mut d66_ = p::Dict::with_capacity(1);
            d66_.insert(__k(142), __k(18))?;
            Val::dict(d66_)
        },
        {
            let mut d67_ = p::Dict::with_capacity(1);
            d67_.insert(__k(142), __k(143))?;
            Val::dict(d67_)
        },
        {
            let mut d68_ = p::Dict::with_capacity(1);
            d68_.insert(__k(142), __k(144))?;
            Val::dict(d68_)
        },
        {
            let mut d69_ = p::Dict::with_capacity(1);
            d69_.insert(__k(145), Val::list(vec![]))?;
            Val::dict(d69_)
        },
        {
            let mut d70_ = p::Dict::with_capacity(1);
            d70_.insert(__k(145), Val::list(vec![Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]))?;
            Val::dict(d70_)
        },
        {
            let mut d71_ = p::Dict::with_capacity(1);
            d71_.insert(__k(146), __k(147))?;
            Val::dict(d71_)
        },
        {
            let mut d72_ = p::Dict::with_capacity(1);
            d72_.insert(__k(146), Val::Int(0i64))?;
            Val::dict(d72_)
        },
        {
            let mut d73_ = p::Dict::with_capacity(2);
            d73_.insert(__k(146), Val::Int(5i64))?;
            d73_.insert(__k(148), Val::Int(1i64))?;
            Val::dict(d73_)
        },
        {
            let mut d74_ = p::Dict::with_capacity(2);
            d74_.insert(__k(18), __k(149))?;
            d74_.insert(__k(13), __k(150))?;
            Val::dict(d74_)
        },
    ]))?;
    'l75_: while let Some(t61_) = it60_.next()? {
        kw.set(t61_);
        attempt(
            {
                let mut s76_ = String::new();
                s76_.push_str("bounds ");
                p::piece(&mut s76_, &kw.get("kw")?, ' ', "")?;
                Val::str(s76_)
            },
            {
                let kw = kw.clone();
                p::Func::closure(
                    &run_lambda_77__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut kw = kw.clone();
                        Ok(p::call(&__g(5)?, {
                            let mut a78_ = Args::default();
                            a78_.extend_kw(&kw.get("kw")?)?;
                            a78_
                        })?)
                    },
                    vec![],
                )
            },
        )?;
    }
    good = {
        let mut d79_ = p::Dict::with_capacity(3);
        d79_.insert(__k(3), __k(10))?;
        d79_.insert(__k(151), __k(152))?;
        d79_.insert(__k(49), Val::list(vec![__k(153), __k(154)]))?;
        Val::dict(d79_)
    };
    link = {
        let mut d80_ = p::Dict::with_capacity(3);
        d80_.insert(__k(3), __k(51))?;
        d80_.insert(__k(55), __k(155))?;
        d80_.insert(__k(151), Val::list(vec![good.clone()]))?;
        Val::dict(d80_)
    };
    let mut it81_ = p::iter(&Val::tuple([
        good.clone(),
        link.clone(),
        Val::dict(Default::default()),
        Val::list(vec![]),
        Val::None,
        {
            let mut d83_ = p::Dict::with_capacity(1);
            d83_.insert(__k(3), __k(156))?;
            Val::dict(d83_)
        },
        {
            let mut d84_ = p::Dict::with_capacity(2);
            d84_.insert(__k(3), p::attr(&__g(1)?, S::TEXT)?)?;
            d84_.insert(__k(151), __k(34))?;
            Val::dict(d84_)
        },
        {
            let mut d85_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d85_, &good)?;
            d85_.insert(__k(151), __k(17))?;
            Val::dict(d85_)
        },
        {
            let mut d86_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d86_, &good)?;
            d86_.insert(__k(157), Val::Int(1i64))?;
            Val::dict(d86_)
        },
        {
            let mut d87_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d87_, &good)?;
            d87_.insert(__k(49), __k(158))?;
            Val::dict(d87_)
        },
        {
            let mut d88_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d88_, &good)?;
            d88_.insert(__k(49), Val::list(vec![__k(159), Val::Int(1i64)]))?;
            Val::dict(d88_)
        },
        {
            let mut d89_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d89_, &good)?;
            d89_.insert(__k(49), p::mul(&Val::list(vec![__k(154)]), 3i64)?)?;
            Val::dict(d89_)
        },
        {
            let mut d90_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d90_, &link)?;
            d90_.insert(__k(151), Val::list(vec![]))?;
            Val::dict(d90_)
        },
        {
            let mut d91_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d91_, &link)?;
            d91_.insert(__k(55), __k(160))?;
            Val::dict(d91_)
        },
        {
            let mut d92_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d92_, &link)?;
            d92_.insert(__k(55), __k(34))?;
            Val::dict(d92_)
        },
        {
            let mut d93_ = p::Dict::with_capacity(1);
            d93_.insert(__k(151), __k(18))?;
            Val::dict(d93_)
        },
        {
            let mut d94_ = p::Dict::with_capacity(1);
            d94_.insert(__k(3), __k(10))?;
            Val::dict(d94_)
        },
        p::call(&__g(7)?, {
            let mut a95_ = Args::default();
            a95_.extend_kw(&good)?;
            a95_
        })?,
        p::call(&__g(8)?, {
            let mut a96_ = Args::default();
            a96_.extend_kw(&link)?;
            a96_
        })?,
        {
            let mut d97_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d97_, &link)?;
            d97_.insert(
                __k(151),
                Val::list(vec![
                    p::call(&__g(7)?, {
                        let mut a98_ = Args::default();
                        a98_.extend_kw(&good)?;
                        a98_
                    })?,
                    {
                        let mut d99_ = p::Dict::with_capacity(1);
                        d99_.insert(__k(3), __k(10))?;
                        Val::dict(d99_)
                    },
                ]),
            )?;
            Val::dict(d97_)
        },
        {
            let mut d100_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d100_, &good)?;
            d100_.insert(__k(151), Val::Int(5i64))?;
            Val::dict(d100_)
        },
    ]))?;
    'l101_: while let Some(t82_) = it81_.next()? {
        v.set(t82_);
        attempt(
            {
                let mut s102_ = String::new();
                s102_.push_str("inline ");
                p::piece(&mut s102_, &v.get("v")?, 'r', ".60")?;
                Val::str(s102_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_103__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(&__g(10)?, S::validate_python, Args::from([v.get("v")?]))?)
                    },
                    vec![],
                )
            },
        )?;
        attempt(
            {
                let mut s104_ = String::new();
                s104_.push_str("inlines ");
                p::piece(&mut s104_, &v.get("v")?, 'r', ".60")?;
                Val::str(s104_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_105__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(&__g(11)?, S::validate_python, Args::from([Val::list(vec![v.get("v")?])]))?)
                    },
                    vec![],
                )
            },
        )?;
    }
    text = {
        let mut d106_ = p::Dict::with_capacity(3);
        d106_.insert(__k(3), __k(10))?;
        d106_.insert(__k(151), Val::list(vec![good.clone(), link.clone()]))?;
        d106_.insert(__k(61), Val::list(vec![Val::Int(0i64), Val::Int(1i64)]))?;
        Val::dict(d106_)
    };
    tree = {
        let mut d107_ = p::Dict::with_capacity(3);
        d107_.insert(__k(3), __k(11))?;
        d107_.insert(__k(161), Val::Int(4i64))?;
        d107_.insert(
            __k(151),
            Val::list(vec![text.clone(), {
                let mut d108_ = p::Dict::with_capacity(4);
                d108_.insert(__k(3), __k(12))?;
                d108_.insert(__k(151), Val::list(vec![text.clone()]))?;
                d108_.insert(__k(162), __k(65))?;
                d108_.insert(__k(163), Val::list(vec![Val::Int(0i64), Val::Int(1i64)]))?;
                Val::dict(d108_)
            }]),
        )?;
        Val::dict(d107_)
    };
    let mut it109_ = p::iter(&Val::tuple([
        text.clone(),
        tree.clone(),
        {
            let mut d111_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d111_, &tree)?;
            d111_.insert(__k(151), Val::list(vec![]))?;
            Val::dict(d111_)
        },
        {
            let mut d112_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d112_, &tree)?;
            d112_.insert(__k(161), Val::Int(101i64))?;
            Val::dict(d112_)
        },
        {
            let mut d113_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d113_, &tree)?;
            d113_.insert(__k(161), Val::Int((-1i64)))?;
            Val::dict(d113_)
        },
        {
            let mut d114_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d114_, &tree)?;
            d114_.insert(__k(162), __k(11))?;
            Val::dict(d114_)
        },
        {
            let mut d115_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d115_, &tree)?;
            d115_.insert(__k(162), p::attr(&__g(1)?, S::TEXT)?)?;
            Val::dict(d115_)
        },
        {
            let mut d116_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d116_, &tree)?;
            d116_.insert(__k(163), Val::list(vec![Val::Bool(true), Val::Int(2i64)]))?;
            Val::dict(d116_)
        },
        {
            let mut d117_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d117_, &text)?;
            d117_.insert(__k(61), Val::list(vec![Val::Int(1i64)]))?;
            Val::dict(d117_)
        },
        {
            let mut d118_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d118_, &text)?;
            d118_.insert(__k(61), Val::Int(5i64))?;
            Val::dict(d118_)
        },
        {
            let mut d119_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d119_, &tree)?;
            d119_.insert(
                __k(151),
                Val::list(vec![{
                    let mut d120_ = p::Dict::with_capacity(2);
                    d120_.insert(__k(3), __k(11))?;
                    d120_.insert(__k(151), Val::list(vec![]))?;
                    Val::dict(d120_)
                }]),
            )?;
            Val::dict(d119_)
        },
        {
            let mut d121_ = p::Dict::with_capacity(1);
            d121_.insert(__k(3), __k(12))?;
            Val::dict(d121_)
        },
        {
            let mut d122_ = p::Dict::with_capacity(2);
            p::builtins::dict_update(&mut d122_, &text)?;
            d122_.insert(__k(164), __k(125))?;
            Val::dict(d122_)
        },
    ]))?;
    'l123_: while let Some(t110_) = it109_.next()? {
        v.set(t110_);
        attempt(
            {
                let mut s124_ = String::new();
                s124_.push_str("child ");
                p::piece(&mut s124_, &v.get("v")?, 'r', ".60")?;
                Val::str(s124_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_125__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(
                            &p::call(&__k(58), Args::from([__g(14)?]))?,
                            S::validate_python,
                            Args::from([v.get("v")?]),
                        )?)
                    },
                    vec![],
                )
            },
        )?;
    }
    t.set(p::call_method(&__g(15)?, S::model_validate, Args::from([tree.clone()]))?);
    show(t.get("t")?)?;
    p::builtins::print(Args::from([
        Val::Bool(p::same(&p::attr(&t.get("t")?, S::r#type)?, &p::attr(&__g(1)?, S::LIST)?)),
        Val::Bool(p::same(&p::attr(&p::attr(&t.get("t")?, S::first)?, S::r#type)?, &p::attr(&__g(1)?, S::TEXT)?)),
        p::attr(&t.get("t")?, S::_kinds)?,
        p::attr(&p::at(&p::attr(&t.get("t")?, S::content)?, 1i64)?, S::sub)?,
        Val::Class(p::class_of(&p::attr(&p::at(&p::attr(&t.get("t")?, S::content)?, 1i64)?, S::r#type)?)),
    ]))?;
    p::builtins::print(Args::from([
        p::call_method(&t.get("t")?, S::model_dump, Args::default().with(S::exclude_defaults, Val::Bool(true)))?,
        p::call_method(&t.get("t")?, S::model_dump, Args::default().with(S::exclude_unset, Val::Bool(true)))?,
        p::call_method(
            &t.get("t")?,
            S::model_dump,
            Args::default().with(S::exclude_none, Val::Bool(true)).with(S::mode, __k(103)),
        )?,
    ]))?;
    p::builtins::print(Args::from([
        p::call_method(
            &t.get("t")?,
            S::model_dump,
            Args::default().with(S::include, p::set_of(vec![__k(3), __k(161)])?),
        )?,
        p::call_method(&t.get("t")?, S::model_dump, Args::default().with(S::exclude, p::set_of(vec![__k(151)])?))?,
        p::call_method(
            &t.get("t")?,
            S::model_dump,
            Args::default().with(S::exclude, {
                let mut d126_ = p::Dict::with_capacity(1);
                d126_.insert(__k(151), {
                    let mut d127_ = p::Dict::with_capacity(1);
                    d127_.insert(Val::Int(0i64), Val::Bool(true))?;
                    Val::dict(d127_)
                })?;
                Val::dict(d126_)
            }),
        )?,
        p::call_method(
            &t.get("t")?,
            S::model_dump,
            Args::default().with(S::include, {
                let mut d128_ = p::Dict::with_capacity(1);
                d128_.insert(__k(151), {
                    let mut d129_ = p::Dict::with_capacity(1);
                    d129_.insert(__k(165), p::set_of(vec![__k(3)])?)?;
                    Val::dict(d129_)
                })?;
                Val::dict(d128_)
            }),
        )?,
    ]))?;
    c = p::call_method(
        &t.get("t")?,
        S::model_copy,
        Args::default().with(S::update, {
            let mut d130_ = p::Dict::with_capacity(1);
            d130_.insert(__k(161), Val::Int(9i64))?;
            Val::dict(d130_)
        }),
    )?;
    d = p::call_method(&t.get("t")?, S::model_copy, Args::default().with(S::deep, Val::Bool(true)))?;
    p::builtins::print(Args::from([
        p::attr(&c, S::index)?,
        Val::Bool(p::same(&p::attr(&c, S::content)?, &p::attr(&t.get("t")?, S::content)?)),
        Val::Bool(p::same(&p::attr(&d, S::content)?, &p::attr(&t.get("t")?, S::content)?)),
        p::eq_v(&d, &t.get("t")?)?,
        p::eq_v(&c, &t.get("t")?)?,
        p::builtins::sorted(Args::from([p::attr(&c, S::model_fields_set)?]))?,
        Val::Bool(p::same(&p::attr(&c, S::model_fields_set)?, &p::attr(&t.get("t")?, S::model_fields_set)?)),
    ]))?;
    e = p::copy::deepcopy(Args::from([t.get("t")?]))?;
    let t131_ = __k(166);
    p::set_attr(&p::at(&p::attr(&e, S::content)?, 0i64)?, S::note, t131_)?;
    p::builtins::print(Args::from([
        p::eq_v(&e, &t.get("t")?)?,
        p::attr(&p::at(&p::attr(&t.get("t")?, S::content)?, 0i64)?, S::note)?,
        p::builtins::sorted(Args::from([p::attr(&p::at(&p::attr(&e, S::content)?, 0i64)?, S::model_fields_set)?]))?,
    ]))?;
    assign = {
        let tree = tree.clone();
        p::Func::closure(
            &run_assign_132__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut tree = tree.clone();
                let mut name = std::mem::take(&mut a__[0]);
                let mut value = std::mem::take(&mut a__[1]);
                let mut x = Val::Unbound;
                x = p::call_method(&__g(15)?, S::model_validate, Args::from([tree.clone()]))?;
                p::call(&__k(167), Args::from([x.clone(), name.clone(), value.clone()]))?;
                return Ok(x.clone());
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let mut it133_ = p::iter(&Val::tuple([
        __k(168),
        __k(169),
        __k(170),
        __k(171),
        __k(172),
        __k(173),
        Val::tuple([__k(151), Val::list(vec![])]),
        Val::tuple([__k(61), Val::list(vec![Val::Int(1i64), Val::Int(2i64)])]),
        __k(174),
        __k(175),
        __k(176),
    ]))?;
    'l135_: while let Some(t134_) = it133_.next()? {
        let [t136_, t137_] = p::unpack::<2>(&t134_)?;
        n.set(t136_);
        v.set(t137_);
        attempt(
            {
                let mut s138_ = String::new();
                s138_.push_str("assign ");
                p::piece(&mut s138_, &n.get("n")?, ' ', "")?;
                s138_.push_str(" ");
                p::piece(&mut s138_, &v.get("v")?, 'r', "")?;
                Val::str(s138_)
            },
            {
                let assign = assign.clone();
                let n = n.clone();
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_139__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut assign = assign.clone();
                        let mut n = n.clone();
                        let mut v = v.clone();
                        Ok(p::call(&assign, Args::from([n.get("n")?, v.get("v")?]))?)
                    },
                    vec![],
                )
            },
        )?;
    }
    attempt(__k(177), {
        let t = t.clone();
        p::Func::closure(
            &run_lambda_140__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut t = t.clone();
                Ok(p::attr(&t.get("t")?, S::nope)?)
            },
            vec![],
        )
    })?;
    attempt(__k(178), p::Func::plain(&run_lambda_141__D, run_lambda_141__v, vec![]))?;
    let mut it142_ = p::iter(&Val::tuple([
        {
            let mut d144_ = p::Dict::with_capacity(1);
            d144_.insert(__k(73), __k(18))?;
            Val::dict(d144_)
        },
        {
            let mut d145_ = p::Dict::with_capacity(1);
            d145_.insert(__k(179), __k(18))?;
            Val::dict(d145_)
        },
        {
            let mut d146_ = p::Dict::with_capacity(2);
            d146_.insert(__k(73), __k(18))?;
            d146_.insert(__k(180), {
                let mut d147_ = p::Dict::with_capacity(1);
                d147_.insert(
                    __k(34),
                    Val::list(vec![Val::Int(1i64), {
                        let mut d148_ = p::Dict::with_capacity(1);
                        d148_.insert(__k(181), Val::None)?;
                        Val::dict(d148_)
                    }]),
                )?;
                Val::dict(d147_)
            })?;
            Val::dict(d146_)
        },
        {
            let mut d149_ = p::Dict::with_capacity(2);
            d149_.insert(__k(73), __k(18))?;
            d149_.insert(__k(180), {
                let mut d150_ = p::Dict::with_capacity(1);
                d150_.insert(__k(34), {
                    let mut d151_ = p::Dict::with_capacity(1);
                    d151_.insert(Val::Int(1i64), Val::Int(2i64))?;
                    Val::dict(d151_)
                })?;
                Val::dict(d150_)
            })?;
            Val::dict(d149_)
        },
        {
            let mut d152_ = p::Dict::with_capacity(2);
            d152_.insert(__k(73), __k(18))?;
            d152_.insert(__k(180), {
                let mut d153_ = p::Dict::with_capacity(1);
                d153_.insert(__k(34), __k(182))?;
                Val::dict(d153_)
            })?;
            Val::dict(d152_)
        },
        {
            let mut d154_ = p::Dict::with_capacity(2);
            d154_.insert(__k(73), __k(18))?;
            d154_.insert(__k(183), __k(149))?;
            Val::dict(d154_)
        },
        {
            let mut d155_ = p::Dict::with_capacity(1);
            d155_.insert(__k(73), Val::Int(3i64))?;
            Val::dict(d155_)
        },
        Val::dict(Default::default()),
        {
            let mut d156_ = p::Dict::with_capacity(2);
            d156_.insert(__k(73), __k(18))?;
            d156_.insert(__k(184), Val::list(vec![tree.clone()]))?;
            Val::dict(d156_)
        },
    ]))?;
    'l157_: while let Some(t143_) = it142_.next()? {
        v.set(t143_);
        attempt(
            {
                let mut s158_ = String::new();
                s158_.push_str("document ");
                p::piece(&mut s158_, &v.get("v")?, 'r', ".60")?;
                Val::str(s158_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_159__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(&__g(16)?, S::model_validate, Args::from([v.get("v")?]))?)
                    },
                    vec![],
                )
            },
        )?;
        attempt(
            {
                let mut s160_ = String::new();
                s160_.push_str("special ");
                p::piece(&mut s160_, &v.get("v")?, 'r', ".60")?;
                Val::str(s160_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_161__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(&__g(17)?, S::model_validate, Args::from([v.get("v")?]))?)
                    },
                    vec![],
                )
            },
        )?;
    }
    doc = p::call_method(
        &__g(16)?,
        S::model_validate,
        Args::from([{
            let mut d162_ = p::Dict::with_capacity(3);
            d162_.insert(__k(73), __k(18))?;
            d162_.insert(__k(180), {
                let mut d163_ = p::Dict::with_capacity(1);
                d163_.insert(__k(185), Val::Int(1i64))?;
                Val::dict(d163_)
            })?;
            d162_.insert(__k(184), Val::list(vec![text.clone()]))?;
            Val::dict(d162_)
        }]),
    )?;
    show(doc.clone())?;
    let mut it164_ = p::iter(&Val::tuple([
        {
            let mut d166_ = p::Dict::with_capacity(1);
            d166_.insert(__k(186), Val::Bool(true))?;
            Val::dict(d166_)
        },
        {
            let mut d167_ = p::Dict::with_capacity(1);
            d167_.insert(__k(187), Val::Bool(false))?;
            Val::dict(d167_)
        },
        {
            let mut d168_ = p::Dict::with_capacity(1);
            d168_.insert(__k(187), Val::Bool(true))?;
            Val::dict(d168_)
        },
        {
            let mut d169_ = p::Dict::with_capacity(1);
            d169_.insert(__k(188), p::set_of(vec![__k(180)])?)?;
            Val::dict(d169_)
        },
        {
            let mut d170_ = p::Dict::with_capacity(1);
            d170_.insert(__k(189), p::set_of(vec![__k(184)])?)?;
            Val::dict(d170_)
        },
        {
            let mut d171_ = p::Dict::with_capacity(2);
            d171_.insert(__k(186), Val::Bool(true))?;
            d171_.insert(__k(190), __k(103))?;
            Val::dict(d171_)
        },
        {
            let mut d172_ = p::Dict::with_capacity(1);
            d172_.insert(__k(191), Val::Bool(true))?;
            Val::dict(d172_)
        },
    ]))?;
    'l173_: while let Some(t165_) = it164_.next()? {
        kw.set(t165_);
        p::builtins::print(Args::from([
            __k(2),
            kw.get("kw")?,
            p::call_method(&doc, S::model_dump, {
                let mut a174_ = Args::default();
                a174_.extend_kw(&kw.get("kw")?)?;
                a174_
            })?,
        ]))?;
        p::builtins::print(Args::from([
            __k(2),
            kw.get("kw")?,
            p::call_method(
                &p::call(
                    &__g(17)?,
                    Args::default().with(
                        S::pages,
                        Val::list(vec![Val::list(vec![{
                            let mut d175_ = p::Dict::with_capacity(1);
                            d175_.insert(__k(18), Val::Int(1i64))?;
                            Val::dict(d175_)
                        }])]),
                    ),
                )?,
                S::model_dump,
                {
                    let mut a176_ = Args::default();
                    a176_.extend_kw(&kw.get("kw")?)?;
                    a176_
                },
            )?,
        ]))?;
    }
    let mut it177_ = p::iter(&Val::tuple([__g(16)?, __g(17)?, __g(15)?, __g(5)?, __g(19)?, __g(21)?]))?;
    'l179_: while let Some(t178_) = it177_.next()? {
        m = t178_;
        p::builtins::print(Args::from([p::attr(&m, S::__name__)?, {
            let mut d180_ = p::Dict::new();
            let mut it181_ = p::iter(&p::call_method(&p::attr(&m, S::model_fields)?, S::items, Args::default())?)?;
            while let Some(t182_) = it181_.next()? {
                let mut k = Val::Unbound;
                let mut f = Val::Unbound;
                let [t183_, t184_] = p::unpack::<2>(&t182_)?;
                k = t183_;
                f = t184_;
                if !!p::contains(&__k(192), &k)? {
                    continue;
                }
                d180_.insert(
                    k.clone(),
                    Val::tuple([
                        (if p::is_a(&p::attr(&f, S::annotation)?, T::Type) {
                            p::attr(&f, S::annotation)?
                        } else {
                            Val::Int(0i64)
                        }),
                        p::attr(&f, S::default)?,
                        p::attr(&f, S::alias)?,
                        p::call_method(&f, S::is_required, Args::default())?,
                        p::attr(&f, S::description)?,
                    ]),
                )?;
            }
            Val::dict(d180_)
        }]))?;
    }
    p::builtins::print(Args::from([
        p::attr(&p::getitem(&p::attr(&__g(17)?, S::model_fields)?, &__k(179))?, S::default)?,
        Val::Str(p::repr(&p::attr(&p::getitem(&p::attr(&__g(5)?, S::model_fields)?, &__k(18))?, S::default_factory)?)?),
    ]))?;
    let mut it185_ = p::iter(&Val::tuple([
        Val::dict(Default::default()),
        {
            let mut d187_ = p::Dict::with_capacity(1);
            d187_.insert(__k(193), __k(194))?;
            Val::dict(d187_)
        },
        {
            let mut d188_ = p::Dict::with_capacity(1);
            d188_.insert(__k(193), Val::Int(1i64))?;
            Val::dict(d188_)
        },
        {
            let mut d189_ = p::Dict::with_capacity(4);
            d189_.insert(__k(193), p::attr(&__g(1)?, S::TEXT)?)?;
            d189_.insert(__k(195), __k(147))?;
            d189_.insert(__k(196), __k(150))?;
            d189_.insert(__k(197), Val::Bool(true))?;
            Val::dict(d189_)
        },
        {
            let mut d190_ = p::Dict::with_capacity(3);
            d190_.insert(__k(193), __k(194))?;
            d190_.insert(__k(197), __k(80))?;
            d190_.insert(__k(198), Val::Int(3i64))?;
            Val::dict(d190_)
        },
        {
            let mut d191_ = p::Dict::with_capacity(3);
            d191_.insert(__k(193), __k(194))?;
            d191_.insert(__k(197), __k(199))?;
            d191_.insert(__k(198), Val::Float(3.0f64))?;
            Val::dict(d191_)
        },
        {
            let mut d192_ = p::Dict::with_capacity(2);
            d192_.insert(__k(193), __k(194))?;
            d192_.insert(__k(197), __k(200))?;
            Val::dict(d192_)
        },
        {
            let mut d193_ = p::Dict::with_capacity(3);
            d193_.insert(__k(193), __k(194))?;
            d193_.insert(__k(201), {
                let mut d194_ = p::Dict::with_capacity(1);
                d194_.insert(__k(202), __k(203))?;
                Val::dict(d194_)
            })?;
            d193_.insert(
                __k(204),
                Val::list(vec![
                    Val::dict(Default::default()),
                    p::call(&__g(18)?, Args::default().with(S::right, __k(205)))?,
                ]),
            )?;
            Val::dict(d193_)
        },
        {
            let mut d195_ = p::Dict::with_capacity(2);
            d195_.insert(__k(193), __k(194))?;
            d195_.insert(__k(201), {
                let mut d196_ = p::Dict::with_capacity(1);
                d196_.insert(__k(206), __k(17))?;
                Val::dict(d196_)
            })?;
            Val::dict(d195_)
        },
        {
            let mut d197_ = p::Dict::with_capacity(2);
            d197_.insert(__k(193), __k(194))?;
            d197_.insert(__k(201), Val::Int(5i64))?;
            Val::dict(d197_)
        },
        {
            let mut d198_ = p::Dict::with_capacity(2);
            d198_.insert(__k(193), __k(194))?;
            d198_.insert(__k(12), {
                let mut d199_ = p::Dict::with_capacity(2);
                d199_.insert(__k(18), __k(33))?;
                d199_.insert(__k(13), Val::Float(2.0f64))?;
                Val::dict(d199_)
            })?;
            Val::dict(d198_)
        },
        {
            let mut d200_ = p::Dict::with_capacity(2);
            d200_.insert(__k(193), __k(194))?;
            d200_.insert(__k(12), {
                let mut d201_ = p::Dict::with_capacity(2);
                d201_.insert(__k(18), __k(34))?;
                d201_.insert(Val::Int(1i64), Val::Int(2i64))?;
                Val::dict(d201_)
            })?;
            Val::dict(d200_)
        },
        {
            let mut d202_ = p::Dict::with_capacity(2);
            d202_.insert(__k(193), __k(194))?;
            d202_.insert(__k(207), {
                let mut d203_ = p::Dict::with_capacity(2);
                d203_.insert(__k(10), Val::Int(1i64))?;
                d203_.insert(__k(11), __k(208))?;
                Val::dict(d203_)
            })?;
            Val::dict(d202_)
        },
        {
            let mut d204_ = p::Dict::with_capacity(2);
            d204_.insert(__k(193), __k(194))?;
            d204_.insert(__k(207), {
                let mut d205_ = p::Dict::with_capacity(1);
                d205_.insert(__k(209), Val::Int(1i64))?;
                Val::dict(d205_)
            })?;
            Val::dict(d204_)
        },
        {
            let mut d206_ = p::Dict::with_capacity(5);
            d206_.insert(__k(193), __k(194))?;
            d206_.insert(__k(123), __k(210))?;
            d206_.insert(__k(211), __k(212))?;
            d206_.insert(__k(213), Val::Int(5i64))?;
            d206_.insert(__k(135), __k(214))?;
            Val::dict(d206_)
        },
        {
            let mut d207_ = p::Dict::with_capacity(4);
            d207_.insert(__k(193), __k(194))?;
            d207_.insert(__k(215), Val::list(vec![__k(18), __k(13)]))?;
            d207_.insert(__k(216), Val::Int(1i64))?;
            d207_.insert(__k(114), Val::list(vec![Val::Int(0i64), Val::Int(0i64)]))?;
            Val::dict(d207_)
        },
        {
            let mut d208_ = p::Dict::with_capacity(3);
            d208_.insert(__k(193), __k(194))?;
            d208_.insert(__k(216), Val::Int(2i64))?;
            d208_.insert(__k(217), Val::Bool(false))?;
            Val::dict(d208_)
        },
        {
            let mut d209_ = p::Dict::with_capacity(3);
            d209_.insert(__k(193), __k(194))?;
            d209_.insert(__k(216), Val::Bool(true))?;
            d209_.insert(__k(217), Val::Int(1i64))?;
            Val::dict(d209_)
        },
        {
            let mut d210_ = p::Dict::with_capacity(4);
            d210_.insert(__k(193), __k(194))?;
            d210_.insert(__k(218), __k(34))?;
            d210_.insert(__k(119), __k(12))?;
            d210_.insert(__k(219), Val::list(vec![__k(18), __k(18)]))?;
            Val::dict(d210_)
        },
        {
            let mut d211_ = p::Dict::with_capacity(3);
            d211_.insert(__k(193), __k(194))?;
            d211_.insert(__k(119), __k(148))?;
            d211_.insert(__k(196), __k(220))?;
            Val::dict(d211_)
        },
    ]))?;
    'l212_: while let Some(t186_) = it185_.next()? {
        kw.set(t186_);
        attempt(
            {
                let mut s213_ = String::new();
                s213_.push_str("loose ");
                p::piece(&mut s213_, &kw.get("kw")?, ' ', "")?;
                Val::str(s213_)
            },
            {
                let kw = kw.clone();
                p::Func::closure(
                    &run_lambda_214__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut kw = kw.clone();
                        Ok(p::call(&__g(19)?, {
                            let mut a215_ = Args::default();
                            a215_.extend_kw(&kw.get("kw")?)?;
                            a215_
                        })?)
                    },
                    vec![],
                )
            },
        )?;
    }
    big = p::call(
        &__g(19)?,
        Args::default()
            .with(S::name, __k(194))
            .with(S::ratio, Val::Float(1e+22f64))
            .with(S::big, Val::Int(5i64))
            .with(S::token, __k(212))
            .with(S::hidden, Val::Int(3i64))
            .with(S::when, __k(221))
            .with(S::path, __k(18))
            .with(S::data, __k(222))
            .with(S::unique, Val::list(vec![__k(18)]))
            .with(S::names, Val::list(vec![__k(34)]))
            .with(S::kinds, {
                let mut d216_ = p::Dict::with_capacity(1);
                d216_.insert(__k(10), Val::Int(1i64))?;
                Val::dict(d216_)
            })
            .with(
                S::inners,
                Val::list(vec![{
                    let mut d217_ = p::Dict::with_capacity(1);
                    d217_.insert(__k(202), __k(223))?;
                    Val::dict(d217_)
                }]),
            ),
    )?;
    show(big.clone())?;
    p::builtins::print(Args::from([
        big.clone(),
        Val::Str(p::str(&p::attr(&big, S::token)?)?),
        Val::Str(p::repr(&p::attr(&big, S::token)?)?),
        p::call_method(&p::attr(&big, S::token)?, S::get_secret_value, Args::default())?,
        Val::Int(p::len(&p::attr(&big, S::token)?)?),
        p::eq_v(&p::attr(&big, S::token)?, &p::call(&__k(83), Args::from([__k(212)]))?)?,
    ]))?;
    p::builtins::print(Args::from([p::call_method(
        &big,
        S::model_dump_json,
        Args::default().with(S::indent, Val::Int(2i64)).with(S::exclude, p::set_of(vec![__k(135)])?),
    )?]))?;
    p::builtins::print(Args::from([
        p::call_method(&big, S::model_dump_json, Args::default().with(S::exclude_defaults, Val::Bool(true)))?,
        p::call_method(
            &big,
            S::model_dump_json,
            Args::default().with(S::include, p::set_of(vec![__k(193), __k(196)])?),
        )?,
    ]))?;
    p::builtins::print(Args::from([
        {
            let mut v218_: Vec<Val> = vec![];
            let mut it219_ = p::iter(&big)?;
            while let Some(t220_) = it219_.next()? {
                let mut k = Val::Unbound;
                let mut v = Val::Unbound;
                let [t221_, t222_] = p::unpack::<2>(&t220_)?;
                k = t221_;
                v = t222_;
                v218_.push(k.clone());
            }
            Val::list(v218_)
        },
        p::construct(T::Dict, Args::from([p::call(&__g(18)?, Args::default())?]))?,
        p::eq_v(&p::call(&__g(18)?, Args::default())?, &p::call(&__g(18)?, Args::default())?)?,
        p::eq_v(&p::call(&__g(18)?, Args::default())?, &p::call(&__g(18)?, Args::default().with(S::left, __k(34)))?)?,
        p::ne_v(&p::call(&__g(18)?, Args::default())?, &p::call(&__g(18)?, Args::default())?)?,
        p::eq_v(&p::call(&__g(18)?, Args::default())?, 5i64)?,
    ]))?;
    attempt(__k(224), p::Func::plain(&run_lambda_223__D, run_lambda_223__v, vec![]))?;
    let t224_ = __k(225);
    p::set_attr(&big, S::count, t224_)?;
    let t225_ = Val::Int(5i64);
    p::set_attr(&p::attr(&big, S::inner)?, S::left, t225_)?;
    p::builtins::print(Args::from([
        p::attr(&big, S::count)?,
        p::attr(&big, S::inner)?,
        p::builtins::sorted(Args::from([p::attr(&p::attr(&big, S::inner)?, S::model_fields_set)?]))?,
    ]))?;
    a.set(p::call(
        &__g(20)?,
        Args::default().with(S::a, __k(208)).with(S::b, Val::list(vec![Val::Int(1i64)])).with(S::c, __k(34)),
    )?);
    p::builtins::print(Args::from([
        a.get("a")?,
        p::attr(&a.get("a")?, S::b)?,
        p::attr(&a.get("a")?, S::model_extra)?,
        p::call_method(&a.get("a")?, S::model_dump, Args::default())?,
        p::builtins::sorted(Args::from([p::attr(&a.get("a")?, S::model_fields_set)?]))?,
        p::eq_v(
            &a.get("a")?,
            &p::call(
                &__g(20)?,
                Args::default()
                    .with(S::a, Val::Int(2i64))
                    .with(S::b, Val::list(vec![Val::Int(1i64)]))
                    .with(S::c, __k(34)),
            )?,
        )?,
    ]))?;
    attempt(__k(129), {
        let a = a.clone();
        p::Func::closure(
            &run_lambda_226__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut a = a.clone();
                Ok(p::call(&__k(167), Args::from([a.get("a")?, __k(18), Val::Int(3i64)]))?)
            },
            vec![],
        )
    })?;
    p::builtins::print(Args::from([p::eq_v(
        p::hash_of(&p::call(&__g(20)?, Args::default().with(S::a, Val::Int(1i64)))?)?,
        p::hash_of(&p::call(&__g(20)?, Args::default().with(S::a, Val::Int(1i64)))?)?,
    )?]))?;
    let mut it227_ = p::iter(&Val::tuple([
        {
            let mut d229_ = p::Dict::with_capacity(1);
            d229_.insert(__k(91), Val::Int(1i64))?;
            Val::dict(d229_)
        },
        {
            let mut d230_ = p::Dict::with_capacity(2);
            d230_.insert(__k(226), Val::Int(2i64))?;
            d230_.insert(__k(93), __k(227))?;
            Val::dict(d230_)
        },
        {
            let mut d231_ = p::Dict::with_capacity(1);
            d231_.insert(__k(226), __k(34))?;
            Val::dict(d231_)
        },
        {
            let mut d232_ = p::Dict::with_capacity(2);
            d232_.insert(__k(91), Val::Int(1i64))?;
            d232_.insert(__k(228), __k(229))?;
            Val::dict(d232_)
        },
    ]))?;
    'l233_: while let Some(t228_) = it227_.next()? {
        kw.set(t228_);
        attempt(
            {
                let mut s234_ = String::new();
                s234_.push_str("named ");
                p::piece(&mut s234_, &kw.get("kw")?, ' ', "")?;
                Val::str(s234_)
            },
            {
                let kw = kw.clone();
                p::Func::closure(
                    &run_lambda_235__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut kw = kw.clone();
                        Ok(p::call(&__g(21)?, {
                            let mut a236_ = Args::default();
                            a236_.extend_kw(&kw.get("kw")?)?;
                            a236_
                        })?)
                    },
                    vec![],
                )
            },
        )?;
    }
    n.set(p::call(&__g(21)?, Args::default().with(S::firstName, Val::Int(1i64)))?);
    p::builtins::print(Args::from([
        p::call_method(&n.get("n")?, S::model_dump, Args::default())?,
        p::call_method(&n.get("n")?, S::model_dump, Args::default().with(S::by_alias, Val::Bool(true)))?,
        p::call_method(&n.get("n")?, S::model_dump_json, Args::default().with(S::by_alias, Val::Bool(true)))?,
    ]))?;
    let mut it237_ = p::iter(&Val::tuple([
        {
            let mut d239_ = p::Dict::with_capacity(1);
            d239_.insert(__k(34), Val::Int(1i64))?;
            Val::dict(d239_)
        },
        {
            let mut d240_ = p::Dict::with_capacity(1);
            d240_.insert(__k(97), Val::Int(2i64))?;
            Val::dict(d240_)
        },
        {
            let mut d241_ = p::Dict::with_capacity(1);
            d241_.insert(__k(95), Val::Int(1i64))?;
            Val::dict(d241_)
        },
        p::call(&__g(22)?, Args::default().with(S::x, Val::Int(5i64)))?,
        Val::Int(5i64),
        {
            let mut d242_ = p::Dict::with_capacity(2);
            d242_.insert(__k(34), Val::Int(1i64))?;
            d242_.insert(__k(181), Val::None)?;
            Val::dict(d242_)
        },
    ]))?;
    'l243_: while let Some(t238_) = it237_.next()? {
        v.set(t238_);
        attempt(
            {
                let mut s244_ = String::new();
                s244_.push_str("before ");
                p::piece(&mut s244_, &v.get("v")?, 'r', "")?;
                Val::str(s244_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_245__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call_method(&__g(22)?, S::model_validate, Args::from([v.get("v")?]))?)
                    },
                    vec![],
                )
            },
        )?;
    }
    show(p::call(&__g(22)?, Args::default().with(S::x, Val::Int(4i64)))?)?;
    attempt(__k(230), p::Func::plain(&run_lambda_246__D, run_lambda_246__v, vec![]))?;
    attempt(__k(230), p::Func::plain(&run_lambda_247__D, run_lambda_247__v, vec![]))?;
    attempt(__k(231), p::Func::plain(&run_lambda_248__D, run_lambda_248__v, vec![]))?;
    attempt(__k(103), p::Func::plain(&run_lambda_249__D, run_lambda_249__v, vec![]))?;
    attempt(__k(103), {
        let tree = tree.clone();
        p::Func::closure(
            &run_lambda_250__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut tree = tree.clone();
                Ok(p::call_method(
                    &__g(15)?,
                    S::model_validate_json,
                    Args::from([p::json::dumps(Args::from([tree.clone()]))?]),
                )?)
            },
            vec![],
        )
    })?;
    attempt(__k(103), p::Func::plain(&run_lambda_251__D, run_lambda_251__v, vec![]))?;
    attempt(__k(103), p::Func::plain(&run_lambda_252__D, run_lambda_252__v, vec![]))?;
    attempt(__k(103), p::Func::plain(&run_lambda_253__D, run_lambda_253__v, vec![]))?;
    attempt(__k(236), p::Func::plain(&run_lambda_254__D, run_lambda_254__v, vec![]))?;
    attempt(__k(237), p::Func::plain(&run_lambda_256__D, run_lambda_256__v, vec![]))?;
    let mut it257_ = p::iter(&__k(238))?;
    'l259_: while let Some(t258_) = it257_.next()? {
        v.set(t258_);
        attempt(
            {
                let mut s260_ = String::new();
                s260_.push_str("region ");
                p::piece(&mut s260_, &v.get("v")?, ' ', "")?;
                Val::str(s260_)
            },
            {
                let v = v.clone();
                p::Func::closure(
                    &run_lambda_261__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut v = v.clone();
                        Ok(p::call(&__g(24)?, {
                            let mut a262_ = Args::default();
                            a262_.extend(&v.get("v")?)?;
                            a262_
                        })?)
                    },
                    vec![],
                )
            },
        )?;
    }
    attempt(__k(239), p::Func::plain(&run_lambda_263__D, run_lambda_263__v, vec![]))?;
    attempt(__k(239), p::Func::plain(&run_lambda_264__D, run_lambda_264__v, vec![]))?;
    attempt(__k(240), p::Func::plain(&run_lambda_265__D, run_lambda_265__v, vec![]))?;
    attempt(__k(240), p::Func::plain(&run_lambda_266__D, run_lambda_266__v, vec![]))?;
    attempt(__k(240), p::Func::plain(&run_lambda_267__D, run_lambda_267__v, vec![]))?;
    attempt(__k(242), p::Func::plain(&run_lambda_268__D, run_lambda_268__v, vec![]))?;
    attempt(__k(243), p::Func::plain(&run_lambda_269__D, run_lambda_269__v, vec![]))?;
    attempt(__k(246), p::Func::plain(&run_lambda_271__D, run_lambda_271__v, vec![]))?;
    attempt(__k(246), p::Func::plain(&run_lambda_273__D, run_lambda_273__v, vec![]))?;
    attempt(__k(246), p::Func::plain(&run_lambda_275__D, run_lambda_275__v, vec![]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&run__D, run__v, vec![]))
}
