//! `email.headerregistry`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.headerregistry";
fn __part0() -> R<()> {
    crate::email::__init()?;
    crate::email::utils::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::_header_value_parser::__init()?;
    __set(0, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Address___init___1__D,
                Address___init___1__v,
                vec![Val::Unbound, __k(6), __k(6), __k(6), Val::None],
            ),
        );
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &Address_display_name_8__D,
                Address_display_name_8__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::username,
            p::functools::property(Args::from([p::Func::plain(
                &Address_username_9__D,
                Address_username_9__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::domain,
            p::functools::property(Args::from([p::Func::plain(&Address_domain_10__D, Address_domain_10__v, vec![])]))?,
        );
        ns.set(
            S::addr_spec,
            p::functools::property(Args::from([p::Func::plain(
                &Address_addr_spec_11__D,
                Address_addr_spec_11__v,
                vec![],
            )]))?,
        );
        ns.set(S::__repr__, p::Func::plain(&Address___repr___12__D, Address___repr___12__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&Address___str___13__D, Address___str___13__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Address___eq___14__D, Address___eq___14__v, vec![]));
        let made = p::build_class("Address", "Address", __NAME, vec![], ns)?;
        made
    });
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&Group___init___17__D, Group___init___17__v, vec![Val::Unbound, Val::None, Val::None]),
        );
        ns.set(
            S::display_name,
            p::functools::property(Args::from([p::Func::plain(
                &Group_display_name_20__D,
                Group_display_name_20__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::addresses,
            p::functools::property(Args::from([p::Func::plain(
                &Group_addresses_21__D,
                Group_addresses_21__v,
                vec![],
            )]))?,
        );
        ns.set(S::__repr__, p::Func::plain(&Group___repr___22__D, Group___repr___22__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&Group___str___23__D, Group___str___23__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Group___eq___27__D, Group___eq___27__v, vec![]));
        let made = p::build_class("Group", "Group", __NAME, vec![], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::__new__, p::Func::plain(&BaseHeader___new___29__D, BaseHeader___new___29__v, vec![]));
        ns.set(S::init, p::Func::plain(&BaseHeader_init_33__D, BaseHeader_init_33__v, vec![]));
        ns.set(
            S::name,
            p::functools::property(Args::from([p::Func::plain(
                &BaseHeader_name_37__D,
                BaseHeader_name_37__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::defects,
            p::functools::property(Args::from([p::Func::plain(
                &BaseHeader_defects_38__D,
                BaseHeader_defects_38__v,
                vec![],
            )]))?,
        );
        ns.set(S::__reduce__, p::Func::plain(&BaseHeader___reduce___39__D, BaseHeader___reduce___39__v, vec![]));
        ns.set(
            S::_reconstruct,
            p::functools::classmethod(Args::from([p::Func::plain(
                &BaseHeader__reconstruct_40__D,
                BaseHeader__reconstruct_40__v,
                vec![],
            )]))?,
        );
        ns.set(S::fold, p::Func::plain(&BaseHeader_fold_41__D, BaseHeader_fold_41__v, vec![]));
        let made = p::build_class("BaseHeader", "BaseHeader", __NAME, vec![__k(16)], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::None);
        ns.set(
            S::value_parser,
            p::construct(T::StaticMethod, Args::from([crate::email::_header_value_parser::get_unstructured__f()]))?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &UnstructuredHeader_parse_42__D,
                UnstructuredHeader_parse_42__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("UnstructuredHeader", "UnstructuredHeader", __NAME, vec![], ns)?;
        made
    });
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        let made = p::build_class("UniqueUnstructuredHeader", "UniqueUnstructuredHeader", __NAME, vec![__g(3)?], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::None);
        ns.set(
            S::value_parser,
            p::construct(T::StaticMethod, Args::from([crate::email::_header_value_parser::get_unstructured__f()]))?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &DateHeader_parse_45__D,
                DateHeader_parse_45__v,
                vec![],
            )]))?,
        );
        ns.set(S::init, p::Func::plain(&DateHeader_init_58__D, DateHeader_init_58__v, vec![]));
        ns.set(
            S::datetime,
            p::functools::property(Args::from([p::Func::plain(
                &DateHeader_datetime_61__D,
                DateHeader_datetime_61__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("DateHeader", "DateHeader", __NAME, vec![], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        let made = p::build_class("UniqueDateHeader", "UniqueDateHeader", __NAME, vec![__g(5)?], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::None);
        ns.set(
            S::value_parser,
            p::functools::staticmethod(Args::from([p::Func::plain(
                &AddressHeader_value_parser_62__D,
                AddressHeader_value_parser_62__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &AddressHeader_parse_66__D,
                AddressHeader_parse_66__v,
                vec![],
            )]))?,
        );
        ns.set(S::init, p::Func::plain(&AddressHeader_init_87__D, AddressHeader_init_87__v, vec![]));
        ns.set(
            S::groups,
            p::functools::property(Args::from([p::Func::plain(
                &AddressHeader_groups_91__D,
                AddressHeader_groups_91__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::addresses,
            p::functools::property(Args::from([p::Func::plain(
                &AddressHeader_addresses_92__D,
                AddressHeader_addresses_92__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("AddressHeader", "AddressHeader", __NAME, vec![], ns)?;
        made
    });
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        let made = p::build_class("UniqueAddressHeader", "UniqueAddressHeader", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(9, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::address,
            p::functools::property(Args::from([p::Func::plain(
                &SingleAddressHeader_address_99__D,
                SingleAddressHeader_address_99__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("SingleAddressHeader", "SingleAddressHeader", __NAME, vec![__g(7)?], ns)?;
        made
    });
    __set(10, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        let made = p::build_class("UniqueSingleAddressHeader", "UniqueSingleAddressHeader", __NAME, vec![__g(9)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        ns.set(
            S::value_parser,
            p::construct(T::StaticMethod, Args::from([crate::email::_header_value_parser::parse_mime_version__f()]))?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &MIMEVersionHeader_parse_100__D,
                MIMEVersionHeader_parse_100__v,
                vec![],
            )]))?,
        );
        ns.set(S::init, p::Func::plain(&MIMEVersionHeader_init_107__D, MIMEVersionHeader_init_107__v, vec![]));
        ns.set(
            S::major,
            p::functools::property(Args::from([p::Func::plain(
                &MIMEVersionHeader_major_112__D,
                MIMEVersionHeader_major_112__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::minor,
            p::functools::property(Args::from([p::Func::plain(
                &MIMEVersionHeader_minor_113__D,
                MIMEVersionHeader_minor_113__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::version,
            p::functools::property(Args::from([p::Func::plain(
                &MIMEVersionHeader_version_114__D,
                MIMEVersionHeader_version_114__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("MIMEVersionHeader", "MIMEVersionHeader", __NAME, vec![], ns)?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &ParameterizedMIMEHeader_parse_115__D,
                ParameterizedMIMEHeader_parse_115__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::init,
            p::Func::plain(&ParameterizedMIMEHeader_init_125__D, ParameterizedMIMEHeader_init_125__v, vec![]),
        );
        ns.set(
            S::params,
            p::functools::property(Args::from([p::Func::plain(
                &ParameterizedMIMEHeader_params_128__D,
                ParameterizedMIMEHeader_params_128__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("ParameterizedMIMEHeader", "ParameterizedMIMEHeader", __NAME, vec![], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value_parser,
            p::construct(
                T::StaticMethod,
                Args::from([crate::email::_header_value_parser::parse_content_type_header__f()]),
            )?,
        );
        ns.set(S::init, p::Func::plain(&ContentTypeHeader_init_129__D, ContentTypeHeader_init_129__v, vec![]));
        ns.set(
            S::maintype,
            p::functools::property(Args::from([p::Func::plain(
                &ContentTypeHeader_maintype_133__D,
                ContentTypeHeader_maintype_133__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::subtype,
            p::functools::property(Args::from([p::Func::plain(
                &ContentTypeHeader_subtype_134__D,
                ContentTypeHeader_subtype_134__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::content_type,
            p::functools::property(Args::from([p::Func::plain(
                &ContentTypeHeader_content_type_135__D,
                ContentTypeHeader_content_type_135__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("ContentTypeHeader", "ContentTypeHeader", __NAME, vec![__g(12)?], ns)?;
        made
    });
    __set(14, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::value_parser,
            p::construct(
                T::StaticMethod,
                Args::from([crate::email::_header_value_parser::parse_content_disposition_header__f()]),
            )?,
        );
        ns.set(
            S::init,
            p::Func::plain(&ContentDispositionHeader_init_136__D, ContentDispositionHeader_init_136__v, vec![]),
        );
        ns.set(
            S::content_disposition,
            p::functools::property(Args::from([p::Func::plain(
                &ContentDispositionHeader_content_disposition_139__D,
                ContentDispositionHeader_content_disposition_139__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("ContentDispositionHeader", "ContentDispositionHeader", __NAME, vec![__g(12)?], ns)?;
        made
    });
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        ns.set(
            S::value_parser,
            p::construct(
                T::StaticMethod,
                Args::from([crate::email::_header_value_parser::parse_content_transfer_encoding_header__f()]),
            )?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &ContentTransferEncodingHeader_parse_140__D,
                ContentTransferEncodingHeader_parse_140__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::init,
            p::Func::plain(
                &ContentTransferEncodingHeader_init_143__D,
                ContentTransferEncodingHeader_init_143__v,
                vec![],
            ),
        );
        ns.set(
            S::cte,
            p::functools::property(Args::from([p::Func::plain(
                &ContentTransferEncodingHeader_cte_146__D,
                ContentTransferEncodingHeader_cte_146__v,
                vec![],
            )]))?,
        );
        let made =
            p::build_class("ContentTransferEncodingHeader", "ContentTransferEncodingHeader", __NAME, vec![], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::max_count, Val::Int(1i64));
        ns.set(
            S::value_parser,
            p::construct(T::StaticMethod, Args::from([crate::email::_header_value_parser::parse_message_id__f()]))?,
        );
        ns.set(
            S::parse,
            p::functools::classmethod(Args::from([p::Func::plain(
                &MessageIDHeader_parse_147__D,
                MessageIDHeader_parse_147__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("MessageIDHeader", "MessageIDHeader", __NAME, vec![], ns)?;
        made
    });
    __set(17, {
        let mut d150_ = p::Dict::with_capacity(20);
        d150_.insert(__k(37), __g(4)?)?;
        d150_.insert(__k(38), __g(6)?)?;
        d150_.insert(__k(39), __g(5)?)?;
        d150_.insert(__k(40), __g(6)?)?;
        d150_.insert(__k(41), __g(10)?)?;
        d150_.insert(__k(42), __g(9)?)?;
        d150_.insert(__k(43), __g(8)?)?;
        d150_.insert(__k(44), __g(7)?)?;
        d150_.insert(__k(45), __g(8)?)?;
        d150_.insert(__k(46), __g(7)?)?;
        d150_.insert(__k(47), __g(8)?)?;
        d150_.insert(__k(48), __g(7)?)?;
        d150_.insert(__k(49), __g(8)?)?;
        d150_.insert(__k(50), __g(7)?)?;
        d150_.insert(__k(51), __g(8)?)?;
        d150_.insert(__k(52), __g(11)?)?;
        d150_.insert(__k(53), __g(13)?)?;
        d150_.insert(__k(54), __g(14)?)?;
        d150_.insert(__k(55), __g(15)?)?;
        d150_.insert(__k(56), __g(16)?)?;
        Val::dict(d150_)
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &HeaderRegistry___init___151__D,
                HeaderRegistry___init___151__v,
                vec![Val::Unbound, __g(2)?, __g(3)?, Val::Bool(true)],
            ),
        );
        ns.set(
            S::map_to_type,
            p::Func::plain(&HeaderRegistry_map_to_type_155__D, HeaderRegistry_map_to_type_155__v, vec![]),
        );
        ns.set(
            S::__getitem__,
            p::Func::plain(&HeaderRegistry___getitem___157__D, HeaderRegistry___getitem___157__v, vec![]),
        );
        ns.set(S::__call__, p::Func::plain(&HeaderRegistry___call___158__D, HeaderRegistry___call___158__v, vec![]));
        let made = p::build_class("HeaderRegistry", "HeaderRegistry", __NAME, vec![], ns)?;
        made
    });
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
pub fn g__Address() -> R {
    __g(0)
}
pub fn g__Group() -> R {
    __g(1)
}
pub fn g__BaseHeader() -> R {
    __g(2)
}
pub fn g__UnstructuredHeader() -> R {
    __g(3)
}
pub fn g__UniqueUnstructuredHeader() -> R {
    __g(4)
}
pub fn g__DateHeader() -> R {
    __g(5)
}
pub fn g__UniqueDateHeader() -> R {
    __g(6)
}
pub fn g__AddressHeader() -> R {
    __g(7)
}
pub fn g__UniqueAddressHeader() -> R {
    __g(8)
}
pub fn g__SingleAddressHeader() -> R {
    __g(9)
}
pub fn g__UniqueSingleAddressHeader() -> R {
    __g(10)
}
pub fn g__MIMEVersionHeader() -> R {
    __g(11)
}
pub fn g__ParameterizedMIMEHeader() -> R {
    __g(12)
}
pub fn g__ContentTypeHeader() -> R {
    __g(13)
}
pub fn g__ContentDispositionHeader() -> R {
    __g(14)
}
pub fn g__ContentTransferEncodingHeader() -> R {
    __g(15)
}
pub fn g__MessageIDHeader() -> R {
    __g(16)
}
pub fn g___default_header_map() -> R {
    __g(17)
}
pub fn g__HeaderRegistry() -> R {
    __g(18)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "MappingProxyType" => __k(58),
        "utils" => crate::email::utils::module(),
        "errors" => crate::email::errors::module(),
        "parser" => crate::email::_header_value_parser::module(),
        "_reconstruct_header" => _reconstruct_header__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(20); static __K: p::Globals = p::Globals::new(59); }
static __CONSTS: &[fn() -> Val] = &[
    || p::builtins::function(S::filter).unwrap_or_default(),
    || Val::str("\r"),
    || Val::str("\n"),
    || Val::str("invalid arguments; address parts cannot contain CR or LF"),
    || Val::str("addrspec specified when username and/or domain also specified"),
    || Val::str("Invalid addr_spec; only '{}' could be parsed from '{}'"),
    || Val::str(""),
    || p::tval(T::Property),
    || Val::str("@"),
    || Val::str("<>"),
    || Val::str("{}(display_name={!r}, username={!r}, domain={!r})"),
    || Val::str("{} <{}>"),
    || Val::str("{}(display_name={!r}, addresses={!r}"),
    || Val::str(", "),
    || Val::str(" "),
    || Val::str("{}:{};"),
    || p::tval(T::Str),
    || Val::str("defects"),
    || Val::str("decoded"),
    || p::tval(T::ClassMethod),
    || Val::str("header-name"),
    || Val::str(":"),
    || Val::str("header-sep"),
    || Val::str("fws"),
    || Val::str("parse_tree"),
    || Val::str("datetime"),
    || Val::str("Invalid date value or format"),
    || Val::str("this should not happen"),
    || p::tval(T::StaticMethod),
    || Val::str("groups"),
    || Val::str("value of single address header {} is not a single address"),
    || Val::str("major"),
    || Val::str("minor"),
    || Val::str("{}.{}"),
    || Val::str("version"),
    || Val::str("params"),
    || Val::str("/"),
    || Val::str("subject"),
    || Val::str("date"),
    || Val::str("resent-date"),
    || Val::str("orig-date"),
    || Val::str("sender"),
    || Val::str("resent-sender"),
    || Val::str("to"),
    || Val::str("resent-to"),
    || Val::str("cc"),
    || Val::str("resent-cc"),
    || Val::str("bcc"),
    || Val::str("resent-bcc"),
    || Val::str("from"),
    || Val::str("resent-from"),
    || Val::str("reply-to"),
    || Val::str("mime-version"),
    || Val::str("content-type"),
    || Val::str("content-disposition"),
    || Val::str("content-transfer-encoding"),
    || Val::str("message-id"),
    || Val::str("_"),
    || p::native_attr(&p::weak::types::module(), S::MappingProxyType),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "Address",
    "Group",
    "BaseHeader",
    "UnstructuredHeader",
    "UniqueUnstructuredHeader",
    "DateHeader",
    "UniqueDateHeader",
    "AddressHeader",
    "UniqueAddressHeader",
    "SingleAddressHeader",
    "UniqueSingleAddressHeader",
    "MIMEVersionHeader",
    "ParameterizedMIMEHeader",
    "ContentTypeHeader",
    "ContentDispositionHeader",
    "ContentTransferEncodingHeader",
    "MessageIDHeader",
    "_default_header_map",
    "HeaderRegistry",
    "_reconstruct_header",
];
pub fn Address___init___1(
    mut self_: Val,
    mut display_name: Val,
    mut username: Val,
    mut domain: Val,
    mut addr_spec: Val,
) -> R {
    let mut inputs = Val::Unbound;
    let mut a_s = Val::Unbound;
    let mut rest = Val::Unbound;
    inputs = p::strs::join(
        "",
        &p::call(
            &__k(0),
            Args::from([
                Val::None,
                Val::tuple([display_name.clone(), username.clone(), domain.clone(), addr_spec.clone()]),
            ]),
        )?,
    )?;
    if (p::contains(&inputs, &__k(1))? || p::contains(&inputs, &__k(2))?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(3)]))?);
            return Err(e);
        }
    }
    if !addr_spec.is_none() {
        if (p::truthy(&username)? || p::truthy(&domain)?) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(4)]))?);
                return Err(e);
            }
        }
        let t2_ = crate::email::_header_value_parser::get_addr_spec(addr_spec.clone())?;
        let [t3_, t4_] = p::unpack::<2>(&t2_)?;
        a_s = t3_;
        rest = t4_;
        if p::truthy(&rest)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::call_method(&__k(5), S::format, Args::from([a_s.clone(), addr_spec.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if p::truthy(&p::attr(&a_s, S::all_defects)?)? {
            {
                let e = p::raised(p::at(&p::attr(&a_s, S::all_defects)?, 0i64)?);
                return Err(e);
            }
        }
        username = p::attr(&a_s, S::local_part)?;
        domain = p::attr(&a_s, S::domain)?;
    }
    let t5_ = display_name.clone();
    p::set_attr(&self_, S::_display_name, t5_)?;
    let t6_ = username.clone();
    p::set_attr(&self_, S::_username, t6_)?;
    let t7_ = domain.clone();
    p::set_attr(&self_, S::_domain, t7_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address___init___1__v(a: &mut [Val]) -> R {
    Address___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Address___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Address.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::display_name, p::Kind::Normal),
        (S::username, p::Kind::Normal),
        (S::domain, p::Kind::Normal),
        (S::addr_spec, p::Kind::Normal),
    ],
};
pub fn Address_display_name_8(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_display_name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_display_name_8__v(a: &mut [Val]) -> R {
    Address_display_name_8(std::mem::take(&mut a[0]))
}
static Address_display_name_8__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "Address.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Address_username_9(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_username)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_username_9__v(a: &mut [Val]) -> R {
    Address_username_9(std::mem::take(&mut a[0]))
}
static Address_username_9__D: p::FnDef =
    p::FnDef { name: "username", qualname: "Address.username", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Address_domain_10(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_domain)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_domain_10__v(a: &mut [Val]) -> R {
    Address_domain_10(std::mem::take(&mut a[0]))
}
static Address_domain_10__D: p::FnDef =
    p::FnDef { name: "domain", qualname: "Address.domain", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Address_addr_spec_11(mut self_: Val) -> R {
    let mut lp = Val::Unbound;
    lp = p::attr(&self_, S::username)?;
    if !p::truthy(&p::call_method(
        &crate::email::_header_value_parser::g__DOT_ATOM_ENDS()?,
        S::isdisjoint,
        Args::from([lp.clone()]),
    )?)? {
        lp = crate::email::_header_value_parser::quote_string(lp.clone())?;
    }
    if p::truthy(&p::attr(&self_, S::domain)?)? {
        return Ok(p::add(&p::add(&lp, &__k(8))?, &p::attr(&self_, S::domain)?)?);
    }
    if !p::truthy(&lp)? {
        return Ok(__k(9));
    }
    return Ok(lp.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address_addr_spec_11__v(a: &mut [Val]) -> R {
    Address_addr_spec_11(std::mem::take(&mut a[0]))
}
static Address_addr_spec_11__D: p::FnDef = p::FnDef {
    name: "addr_spec",
    qualname: "Address.addr_spec",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Address___repr___12(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(10),
        S::format,
        Args::from([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&self_, S::display_name)?,
            p::attr(&self_, S::username)?,
            p::attr(&self_, S::domain)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address___repr___12__v(a: &mut [Val]) -> R {
    Address___repr___12(std::mem::take(&mut a[0]))
}
static Address___repr___12__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Address.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Address___str___13(mut self_: Val) -> R {
    let mut disp = Val::Unbound;
    let mut addr_spec = Val::Unbound;
    disp = p::attr(&self_, S::display_name)?;
    if !p::truthy(&p::call_method(
        &crate::email::_header_value_parser::g__SPECIALS()?,
        S::isdisjoint,
        Args::from([disp.clone()]),
    )?)? {
        disp = crate::email::_header_value_parser::quote_string(disp.clone())?;
    }
    if p::truthy(&disp)? {
        addr_spec =
            (if p::eq_str(&p::attr(&self_, S::addr_spec)?, "<>")? { __k(6) } else { p::attr(&self_, S::addr_spec)? });
        return Ok(p::call_method(&__k(11), S::format, Args::from([disp.clone(), addr_spec.clone()]))?);
    }
    return Ok(p::attr(&self_, S::addr_spec)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address___str___13__v(a: &mut [Val]) -> R {
    Address___str___13(std::mem::take(&mut a[0]))
}
static Address___str___13__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Address.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Address___eq___14(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(0)?)? {
        return Ok(Val::NotImplemented);
    }
    return Ok({
        let t16_ = p::eq_v(&p::attr(&self_, S::display_name)?, &p::attr(&other, S::display_name)?)?;
        if p::truthy(&t16_)? {
            {
                let t15_ = p::eq_v(&p::attr(&self_, S::username)?, &p::attr(&other, S::username)?)?;
                if p::truthy(&t15_)? {
                    p::eq_v(&p::attr(&self_, S::domain)?, &p::attr(&other, S::domain)?)?
                } else {
                    t15_
                }
            }
        } else {
            t16_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Address___eq___14__v(a: &mut [Val]) -> R {
    Address___eq___14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Address___eq___14__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Address.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Group___init___17(mut self_: Val, mut display_name: Val, mut addresses: Val) -> R {
    let t18_ = display_name.clone();
    p::set_attr(&self_, S::_display_name, t18_)?;
    let t19_ = (if p::truthy(&addresses)? {
        p::construct(T::Tuple, Args::from([addresses.clone()]))?
    } else {
        Val::tuple([])
    });
    p::set_attr(&self_, S::_addresses, t19_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group___init___17__v(a: &mut [Val]) -> R {
    Group___init___17(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Group___init___17__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Group.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::display_name, p::Kind::Normal), (S::addresses, p::Kind::Normal)],
};
pub fn Group_display_name_20(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_display_name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group_display_name_20__v(a: &mut [Val]) -> R {
    Group_display_name_20(std::mem::take(&mut a[0]))
}
static Group_display_name_20__D: p::FnDef = p::FnDef {
    name: "display_name",
    qualname: "Group.display_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Group_addresses_21(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_addresses)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group_addresses_21__v(a: &mut [Val]) -> R {
    Group_addresses_21(std::mem::take(&mut a[0]))
}
static Group_addresses_21__D: p::FnDef =
    p::FnDef { name: "addresses", qualname: "Group.addresses", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Group___repr___22(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(12),
        S::format,
        Args::from([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&self_, S::display_name)?,
            p::attr(&self_, S::addresses)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group___repr___22__v(a: &mut [Val]) -> R {
    Group___repr___22(std::mem::take(&mut a[0]))
}
static Group___repr___22__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Group.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Group___str___23(mut self_: Val) -> R {
    let mut disp = Val::Unbound;
    let mut adrstr = Val::Unbound;
    if (p::attr(&self_, S::display_name)?.is_none() && p::eq(p::len(&p::attr(&self_, S::addresses)?)?, 1i64)?) {
        return Ok(Val::Str(p::str(&p::at(&p::attr(&self_, S::addresses)?, 0i64)?)?));
    }
    disp = p::attr(&self_, S::display_name)?;
    if (!disp.is_none()
        && !p::truthy(&p::call_method(
            &crate::email::_header_value_parser::g__SPECIALS()?,
            S::isdisjoint,
            Args::from([disp.clone()]),
        )?)?)
    {
        disp = crate::email::_header_value_parser::quote_string(disp.clone())?;
    }
    adrstr = p::call_method(
        &__k(13),
        S::join,
        Args::from([Val::list({
            let mut v24_: Vec<Val> = vec![];
            let mut it25_ = p::iter(&p::attr(&self_, S::addresses)?)?;
            while let Some(t26_) = it25_.next()? {
                let mut x = Val::Unbound;
                x = t26_;
                v24_.push(Val::Str(p::str(&x)?));
            }
            v24_
        })]),
    )?;
    adrstr = (if p::truthy(&adrstr)? { p::add(&__k(14), &adrstr)? } else { adrstr.clone() });
    return Ok(p::call_method(&__k(15), S::format, Args::from([disp.clone(), adrstr.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group___str___23__v(a: &mut [Val]) -> R {
    Group___str___23(std::mem::take(&mut a[0]))
}
static Group___str___23__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Group.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Group___eq___27(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(1)?)? {
        return Ok(Val::NotImplemented);
    }
    return Ok({
        let t28_ = p::eq_v(&p::attr(&self_, S::display_name)?, &p::attr(&other, S::display_name)?)?;
        if p::truthy(&t28_)? {
            p::eq_v(&p::attr(&self_, S::addresses)?, &p::attr(&other, S::addresses)?)?
        } else {
            t28_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Group___eq___27__v(a: &mut [Val]) -> R {
    Group___eq___27(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Group___eq___27__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Group.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn BaseHeader___new___29(mut cls: Val, mut name: Val, mut value: Val) -> R {
    let mut kwds = Val::Unbound;
    let mut self_ = Val::Unbound;
    kwds = {
        let mut d30_ = p::Dict::with_capacity(1);
        d30_.insert(__k(17), Val::list(vec![]))?;
        Val::dict(d30_)
    };
    p::call_method(&cls, S::parse, Args::from([value.clone(), kwds.clone()]))?;
    if p::truthy(&crate::email::utils::_has_surrogates(p::getitem(&kwds, &__k(18))?)?)? {
        let t31_ = crate::email::utils::_sanitize(p::getitem(&kwds, &__k(18))?)?;
        p::setitem(&kwds, &__k(18), t31_)?;
    }
    self_ = p::call_method(&__k(16), S::__new__, Args::from([cls.clone(), p::getitem(&kwds, &__k(18))?]))?;
    p::delitem(&kwds, &__k(18))?;
    p::call_method(&self_, S::init, {
        let mut a32_ = Args::default();
        a32_.push(name.clone());
        a32_.extend_kw(&kwds)?;
        a32_
    })?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader___new___29__v(a: &mut [Val]) -> R {
    BaseHeader___new___29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BaseHeader___new___29__D: p::FnDef = p::FnDef {
    name: "__new__",
    qualname: "BaseHeader.__new__",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn BaseHeader_init_33(mut self_: Val, mut name: Val, mut parse_tree: Val, mut defects: Val) -> R {
    let t34_ = name.clone();
    p::set_attr(&self_, S::_name, t34_)?;
    let t35_ = parse_tree.clone();
    p::set_attr(&self_, S::_parse_tree, t35_)?;
    let t36_ = defects.clone();
    p::set_attr(&self_, S::_defects, t36_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader_init_33__v(a: &mut [Val]) -> R {
    BaseHeader_init_33(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static BaseHeader_init_33__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "BaseHeader.init",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::parse_tree, p::Kind::KeywordOnly),
        (S::defects, p::Kind::KeywordOnly),
    ],
};
pub fn BaseHeader_name_37(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader_name_37__v(a: &mut [Val]) -> R {
    BaseHeader_name_37(std::mem::take(&mut a[0]))
}
static BaseHeader_name_37__D: p::FnDef =
    p::FnDef { name: "name", qualname: "BaseHeader.name", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn BaseHeader_defects_38(mut self_: Val) -> R {
    return Ok(p::construct(T::Tuple, Args::from([p::attr(&self_, S::_defects)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader_defects_38__v(a: &mut [Val]) -> R {
    BaseHeader_defects_38(std::mem::take(&mut a[0]))
}
static BaseHeader_defects_38__D: p::FnDef = p::FnDef {
    name: "defects",
    qualname: "BaseHeader.defects",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BaseHeader___reduce___39(mut self_: Val) -> R {
    return Ok(Val::tuple([
        _reconstruct_header__f(),
        Val::tuple([
            p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?,
            p::attr(&p::attr(&self_, S::__class__)?, S::__bases__)?,
            Val::Str(p::str(&self_)?),
        ]),
        p::call_method(&self_, S::__getstate__, Args::default())?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader___reduce___39__v(a: &mut [Val]) -> R {
    BaseHeader___reduce___39(std::mem::take(&mut a[0]))
}
static BaseHeader___reduce___39__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "BaseHeader.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BaseHeader__reconstruct_40(mut cls: Val, mut value: Val) -> R {
    return Ok(p::call_method(&__k(16), S::__new__, Args::from([cls.clone(), value.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader__reconstruct_40__v(a: &mut [Val]) -> R {
    BaseHeader__reconstruct_40(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BaseHeader__reconstruct_40__D: p::FnDef = p::FnDef {
    name: "_reconstruct",
    qualname: "BaseHeader._reconstruct",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn BaseHeader_fold_41(mut self_: Val, mut policy: Val) -> R {
    let mut header = Val::Unbound;
    header = p::call(
        &crate::email::_header_value_parser::g__Header()?,
        Args::from([Val::list(vec![p::call(
            &crate::email::_header_value_parser::g__HeaderLabel()?,
            Args::from([Val::list(vec![
                p::call(
                    &crate::email::_header_value_parser::g__ValueTerminal()?,
                    Args::from([p::attr(&self_, S::name)?, __k(20)]),
                )?,
                p::call(&crate::email::_header_value_parser::g__ValueTerminal()?, Args::from([__k(21), __k(22)]))?,
            ])]),
        )?])]),
    )?;
    if p::truthy(&p::attr(&self_, S::_parse_tree)?)? {
        p::call_method(
            &header,
            S::append,
            Args::from([p::call(
                &crate::email::_header_value_parser::g__CFWSList()?,
                Args::from([Val::list(vec![p::call(
                    &crate::email::_header_value_parser::g__WhiteSpaceTerminal()?,
                    Args::from([__k(14), __k(23)]),
                )?])]),
            )?]),
        )?;
    }
    p::call_method(&header, S::append, Args::from([p::attr(&self_, S::_parse_tree)?]))?;
    return Ok(p::call_method(&header, S::fold, Args::default().with(S::policy, policy.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BaseHeader_fold_41__v(a: &mut [Val]) -> R {
    BaseHeader_fold_41(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BaseHeader_fold_41__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "BaseHeader.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::policy, p::Kind::KeywordOnly)],
};
pub fn _reconstruct_header(mut cls_name: Val, mut bases: Val, mut value: Val) -> R {
    return Ok(p::call_method(
        &p::construct(T::Type, Args::from([cls_name.clone(), bases.clone(), Val::dict(Default::default())]))?,
        S::_reconstruct,
        Args::from([value.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _reconstruct_header__v(a: &mut [Val]) -> R {
    _reconstruct_header(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _reconstruct_header__D: p::FnDef = p::FnDef {
    name: "_reconstruct_header",
    qualname: "_reconstruct_header",
    module: __NAME,
    params: &[(S::cls_name, p::Kind::Normal), (S::bases, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn _reconstruct_header__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&_reconstruct_header__D, _reconstruct_header__v, vec![]))
}
pub fn UnstructuredHeader_parse_42(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let t43_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
    p::setitem(&kwds, &__k(24), t43_)?;
    let t44_ = Val::Str(p::str(&p::getitem(&kwds, &__k(24))?)?);
    p::setitem(&kwds, &__k(18), t44_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UnstructuredHeader_parse_42__v(a: &mut [Val]) -> R {
    UnstructuredHeader_parse_42(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static UnstructuredHeader_parse_42__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "UnstructuredHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn DateHeader_parse_45(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    if !p::truthy(&value)? {
        p::call_method(
            &p::getitem(&kwds, &__k(17))?,
            S::append,
            Args::from([p::call(&crate::email::errors::g__HeaderMissingRequiredValue()?, Args::default())?]),
        )?;
        let t46_ = Val::None;
        p::setitem(&kwds, &__k(25), t46_)?;
        let t47_ = __k(6);
        p::setitem(&kwds, &__k(18), t47_)?;
        let t48_ = p::call(&crate::email::_header_value_parser::g__TokenList()?, Args::default())?;
        p::setitem(&kwds, &__k(24), t48_)?;
        return Ok(Val::None);
    }
    if p::is_a(&value, T::Str) {
        let t49_ = value.clone();
        p::setitem(&kwds, &__k(18), t49_)?;
        let r51_: R<()> = 'try50_: {
            value = p::t!('try50_, crate::email::utils::parsedate_to_datetime(value.clone()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r51_ {
            Ok(()) => {}
            Err(e52_) => {
                if e52_.is(T::ValueError) {
                    p::call_method(
                        &p::getitem(&kwds, &__k(17))?,
                        S::append,
                        Args::from([p::call(&crate::email::errors::g__InvalidDateDefect()?, Args::from([__k(26)]))?]),
                    )?;
                    let t53_ = Val::None;
                    p::setitem(&kwds, &__k(25), t53_)?;
                    let t54_ = p::call(&crate::email::_header_value_parser::g__TokenList()?, Args::default())?;
                    p::setitem(&kwds, &__k(24), t54_)?;
                    return Ok(Val::None);
                } else {
                    return Err(e52_);
                }
            }
        }
    }
    let t55_ = value.clone();
    p::setitem(&kwds, &__k(25), t55_)?;
    let t56_ = crate::email::utils::format_datetime(p::getitem(&kwds, &__k(25))?, Val::Bool(false))?;
    p::setitem(&kwds, &__k(18), t56_)?;
    let t57_ = p::call_method(&cls, S::value_parser, Args::from([p::getitem(&kwds, &__k(18))?]))?;
    p::setitem(&kwds, &__k(24), t57_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DateHeader_parse_45__v(a: &mut [Val]) -> R {
    DateHeader_parse_45(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static DateHeader_parse_45__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "DateHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn DateHeader_init_58(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let t59_ = p::call_method(&kw, S::pop, Args::from([__k(25)]))?;
    p::set_attr(&self_, S::_datetime, t59_)?;
    p::super_call(&__g(5)?, &self_, S::init, {
        let mut a60_ = Args::default();
        a60_.extend(&args)?;
        a60_.extend_kw(&kw)?;
        a60_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DateHeader_init_58__v(a: &mut [Val]) -> R {
    DateHeader_init_58(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static DateHeader_init_58__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "DateHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn DateHeader_datetime_61(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_datetime)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DateHeader_datetime_61__v(a: &mut [Val]) -> R {
    DateHeader_datetime_61(std::mem::take(&mut a[0]))
}
static DateHeader_datetime_61__D: p::FnDef = p::FnDef {
    name: "datetime",
    qualname: "DateHeader.datetime",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddressHeader_value_parser_62(mut value: Val) -> R {
    let mut address_list = Val::Unbound;
    let t63_ = crate::email::_header_value_parser::get_address_list(value.clone())?;
    let [t64_, t65_] = p::unpack::<2>(&t63_)?;
    address_list = t64_;
    value = t65_;
    if !!p::truthy(&value)? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(27)])).unwrap_or_else(|e| e.val())));
    }
    return Ok(address_list.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressHeader_value_parser_62__v(a: &mut [Val]) -> R {
    AddressHeader_value_parser_62(std::mem::take(&mut a[0]))
}
static AddressHeader_value_parser_62__D: p::FnDef = p::FnDef {
    name: "value_parser",
    qualname: "AddressHeader.value_parser",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal)],
};
pub fn AddressHeader_parse_66(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let mut address_list = Val::Unbound;
    let mut groups = Val::Unbound;
    let mut addr = Val::Unbound;
    let mut defects = Val::Unbound;
    if p::is_a(&value, T::Str) {
        let t67_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
        p::setitem(&kwds, &__k(24), t67_.clone())?;
        address_list = t67_;
        groups = Val::list(vec![]);
        let mut it68_ = p::iter(&p::attr(&address_list, S::addresses)?)?;
        'l70_: while let Some(t69_) = it68_.next()? {
            addr = t69_;
            p::call_method(
                &groups,
                S::append,
                Args::from([p::call(
                    &__g(1)?,
                    Args::from([p::attr(&addr, S::display_name)?, {
                        let mut v71_: Vec<Val> = vec![];
                        let mut it72_ = p::iter(&p::attr(&addr, S::all_mailboxes)?)?;
                        while let Some(t73_) = it72_.next()? {
                            let mut mb = Val::Unbound;
                            mb = t73_;
                            v71_.push(p::call(
                                &__g(0)?,
                                Args::from([
                                    {
                                        let t74_ = p::attr(&mb, S::display_name)?;
                                        if !p::truthy(&t74_)? { __k(6) } else { t74_ }
                                    },
                                    {
                                        let t75_ = p::attr(&mb, S::local_part)?;
                                        if !p::truthy(&t75_)? { __k(6) } else { t75_ }
                                    },
                                    {
                                        let t76_ = p::attr(&mb, S::domain)?;
                                        if !p::truthy(&t76_)? { __k(6) } else { t76_ }
                                    },
                                ]),
                            )?);
                        }
                        Val::list(v71_)
                    }]),
                )?]),
            )?;
        }
        defects = Val::list(p::to_vec(&p::attr(&address_list, S::all_defects)?)?);
    } else {
        if !p::has_attr(&value, S::__iter__)? {
            value = Val::list(vec![value.clone()]);
        }
        groups = {
            let mut v77_: Vec<Val> = vec![];
            let mut it78_ = p::iter(&value)?;
            while let Some(t79_) = it78_.next()? {
                let mut item = Val::Unbound;
                item = t79_;
                v77_.push(
                    (if !p::has_attr(&item, S::addresses)? {
                        p::call(&__g(1)?, Args::from([Val::None, Val::list(vec![item.clone()])]))?
                    } else {
                        item.clone()
                    }),
                );
            }
            Val::list(v77_)
        };
        defects = Val::list(vec![]);
    }
    let t80_ = groups.clone();
    p::setitem(&kwds, &__k(29), t80_)?;
    let t81_ = defects.clone();
    p::setitem(&kwds, &__k(17), t81_)?;
    let t82_ = p::strs::join(", ", &{
        let mut v83_: Vec<Val> = vec![];
        let mut it84_ = p::iter(&groups)?;
        while let Some(t85_) = it84_.next()? {
            let mut item = Val::Unbound;
            item = t85_;
            v83_.push(Val::Str(p::str(&item)?));
        }
        Val::list(v83_)
    })?;
    p::setitem(&kwds, &__k(18), t82_)?;
    if !p::contains(&kwds, &__k(24))? {
        let t86_ = p::call_method(&cls, S::value_parser, Args::from([p::getitem(&kwds, &__k(18))?]))?;
        p::setitem(&kwds, &__k(24), t86_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressHeader_parse_66__v(a: &mut [Val]) -> R {
    AddressHeader_parse_66(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static AddressHeader_parse_66__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "AddressHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn AddressHeader_init_87(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let t88_ = p::construct(T::Tuple, Args::from([p::call_method(&kw, S::pop, Args::from([__k(29)]))?]))?;
    p::set_attr(&self_, S::_groups, t88_)?;
    let t89_ = Val::None;
    p::set_attr(&self_, S::_addresses, t89_)?;
    p::super_call(&__g(7)?, &self_, S::init, {
        let mut a90_ = Args::default();
        a90_.extend(&args)?;
        a90_.extend_kw(&kw)?;
        a90_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressHeader_init_87__v(a: &mut [Val]) -> R {
    AddressHeader_init_87(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static AddressHeader_init_87__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "AddressHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn AddressHeader_groups_91(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_groups)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressHeader_groups_91__v(a: &mut [Val]) -> R {
    AddressHeader_groups_91(std::mem::take(&mut a[0]))
}
static AddressHeader_groups_91__D: p::FnDef = p::FnDef {
    name: "groups",
    qualname: "AddressHeader.groups",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn AddressHeader_addresses_92(mut self_: Val) -> R {
    if p::attr(&self_, S::_addresses)?.is_none() {
        let t93_ = Val::tuple({
            let mut v94_: Vec<Val> = vec![];
            let mut it95_ = p::iter(&p::attr(&self_, S::_groups)?)?;
            while let Some(t96_) = it95_.next()? {
                let mut group = Val::Unbound;
                group = t96_;
                let mut it97_ = p::iter(&p::attr(&group, S::addresses)?)?;
                while let Some(t98_) = it97_.next()? {
                    let mut address = Val::Unbound;
                    address = t98_;
                    v94_.push(address.clone());
                }
            }
            v94_
        });
        p::set_attr(&self_, S::_addresses, t93_)?;
    }
    return Ok(p::attr(&self_, S::_addresses)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn AddressHeader_addresses_92__v(a: &mut [Val]) -> R {
    AddressHeader_addresses_92(std::mem::take(&mut a[0]))
}
static AddressHeader_addresses_92__D: p::FnDef = p::FnDef {
    name: "addresses",
    qualname: "AddressHeader.addresses",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SingleAddressHeader_address_99(mut self_: Val) -> R {
    if p::ne(p::len(&p::attr(&self_, S::addresses)?)?, 1i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::call_method(&__k(30), S::format, Args::from([p::attr(&self_, S::name)?]))?]),
            )?);
            return Err(e);
        }
    }
    return Ok(p::at(&p::attr(&self_, S::addresses)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SingleAddressHeader_address_99__v(a: &mut [Val]) -> R {
    SingleAddressHeader_address_99(std::mem::take(&mut a[0]))
}
static SingleAddressHeader_address_99__D: p::FnDef = p::FnDef {
    name: "address",
    qualname: "SingleAddressHeader.address",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEVersionHeader_parse_100(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let mut parse_tree = Val::Unbound;
    let t101_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
    p::setitem(&kwds, &__k(24), t101_.clone())?;
    parse_tree = t101_;
    let t102_ = Val::Str(p::str(&parse_tree)?);
    p::setitem(&kwds, &__k(18), t102_)?;
    p::call_method(&p::getitem(&kwds, &__k(17))?, S::extend, Args::from([p::attr(&parse_tree, S::all_defects)?]))?;
    let t103_ = (if p::attr(&parse_tree, S::minor)?.is_none() { Val::None } else { p::attr(&parse_tree, S::major)? });
    p::setitem(&kwds, &__k(31), t103_)?;
    let t104_ = p::attr(&parse_tree, S::minor)?;
    p::setitem(&kwds, &__k(32), t104_)?;
    if !p::attr(&parse_tree, S::minor)?.is_none() {
        let t105_ = p::call_method(
            &__k(33),
            S::format,
            Args::from([p::getitem(&kwds, &__k(31))?, p::getitem(&kwds, &__k(32))?]),
        )?;
        p::setitem(&kwds, &__k(34), t105_)?;
    } else {
        let t106_ = Val::None;
        p::setitem(&kwds, &__k(34), t106_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEVersionHeader_parse_100__v(a: &mut [Val]) -> R {
    MIMEVersionHeader_parse_100(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEVersionHeader_parse_100__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "MIMEVersionHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn MIMEVersionHeader_init_107(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let t108_ = p::call_method(&kw, S::pop, Args::from([__k(34)]))?;
    p::set_attr(&self_, S::_version, t108_)?;
    let t109_ = p::call_method(&kw, S::pop, Args::from([__k(31)]))?;
    p::set_attr(&self_, S::_major, t109_)?;
    let t110_ = p::call_method(&kw, S::pop, Args::from([__k(32)]))?;
    p::set_attr(&self_, S::_minor, t110_)?;
    p::super_call(&__g(11)?, &self_, S::init, {
        let mut a111_ = Args::default();
        a111_.extend(&args)?;
        a111_.extend_kw(&kw)?;
        a111_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEVersionHeader_init_107__v(a: &mut [Val]) -> R {
    MIMEVersionHeader_init_107(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MIMEVersionHeader_init_107__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "MIMEVersionHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn MIMEVersionHeader_major_112(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_major)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEVersionHeader_major_112__v(a: &mut [Val]) -> R {
    MIMEVersionHeader_major_112(std::mem::take(&mut a[0]))
}
static MIMEVersionHeader_major_112__D: p::FnDef = p::FnDef {
    name: "major",
    qualname: "MIMEVersionHeader.major",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEVersionHeader_minor_113(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_minor)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEVersionHeader_minor_113__v(a: &mut [Val]) -> R {
    MIMEVersionHeader_minor_113(std::mem::take(&mut a[0]))
}
static MIMEVersionHeader_minor_113__D: p::FnDef = p::FnDef {
    name: "minor",
    qualname: "MIMEVersionHeader.minor",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MIMEVersionHeader_version_114(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_version)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MIMEVersionHeader_version_114__v(a: &mut [Val]) -> R {
    MIMEVersionHeader_version_114(std::mem::take(&mut a[0]))
}
static MIMEVersionHeader_version_114__D: p::FnDef = p::FnDef {
    name: "version",
    qualname: "MIMEVersionHeader.version",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ParameterizedMIMEHeader_parse_115(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let mut parse_tree = Val::Unbound;
    let t116_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
    p::setitem(&kwds, &__k(24), t116_.clone())?;
    parse_tree = t116_;
    let t117_ = Val::Str(p::str(&parse_tree)?);
    p::setitem(&kwds, &__k(18), t117_)?;
    p::call_method(&p::getitem(&kwds, &__k(17))?, S::extend, Args::from([p::attr(&parse_tree, S::all_defects)?]))?;
    if p::attr(&parse_tree, S::params)?.is_none() {
        let t118_ = Val::dict(Default::default());
        p::setitem(&kwds, &__k(35), t118_)?;
    } else {
        let t119_ = {
            let mut d120_ = p::Dict::new();
            let mut it121_ = p::iter(&p::attr(&parse_tree, S::params)?)?;
            while let Some(t122_) = it121_.next()? {
                let mut name = Val::Unbound;
                let mut value = Val::Unbound;
                let [t123_, t124_] = p::unpack::<2>(&t122_)?;
                name = t123_;
                value = t124_;
                d120_.insert(
                    p::call_method(&crate::email::utils::_sanitize(name.clone())?, S::lower, Args::default())?,
                    crate::email::utils::_sanitize(value.clone())?,
                )?;
            }
            Val::dict(d120_)
        };
        p::setitem(&kwds, &__k(35), t119_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParameterizedMIMEHeader_parse_115__v(a: &mut [Val]) -> R {
    ParameterizedMIMEHeader_parse_115(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParameterizedMIMEHeader_parse_115__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "ParameterizedMIMEHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn ParameterizedMIMEHeader_init_125(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let t126_ = p::call_method(&kw, S::pop, Args::from([__k(35)]))?;
    p::set_attr(&self_, S::_params, t126_)?;
    p::super_call(&__g(12)?, &self_, S::init, {
        let mut a127_ = Args::default();
        a127_.extend(&args)?;
        a127_.extend_kw(&kw)?;
        a127_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParameterizedMIMEHeader_init_125__v(a: &mut [Val]) -> R {
    ParameterizedMIMEHeader_init_125(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParameterizedMIMEHeader_init_125__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "ParameterizedMIMEHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn ParameterizedMIMEHeader_params_128(mut self_: Val) -> R {
    return Ok(p::weak::types::MappingProxyType(Args::from([p::attr(&self_, S::_params)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParameterizedMIMEHeader_params_128__v(a: &mut [Val]) -> R {
    ParameterizedMIMEHeader_params_128(std::mem::take(&mut a[0]))
}
static ParameterizedMIMEHeader_params_128__D: p::FnDef = p::FnDef {
    name: "params",
    qualname: "ParameterizedMIMEHeader.params",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentTypeHeader_init_129(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::super_call(&__g(13)?, &self_, S::init, {
        let mut a130_ = Args::default();
        a130_.extend(&args)?;
        a130_.extend_kw(&kw)?;
        a130_
    })?;
    let t131_ = crate::email::utils::_sanitize(p::attr(&p::attr(&self_, S::_parse_tree)?, S::maintype)?)?;
    p::set_attr(&self_, S::_maintype, t131_)?;
    let t132_ = crate::email::utils::_sanitize(p::attr(&p::attr(&self_, S::_parse_tree)?, S::subtype)?)?;
    p::set_attr(&self_, S::_subtype, t132_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTypeHeader_init_129__v(a: &mut [Val]) -> R {
    ContentTypeHeader_init_129(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ContentTypeHeader_init_129__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "ContentTypeHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn ContentTypeHeader_maintype_133(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_maintype)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTypeHeader_maintype_133__v(a: &mut [Val]) -> R {
    ContentTypeHeader_maintype_133(std::mem::take(&mut a[0]))
}
static ContentTypeHeader_maintype_133__D: p::FnDef = p::FnDef {
    name: "maintype",
    qualname: "ContentTypeHeader.maintype",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentTypeHeader_subtype_134(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_subtype)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTypeHeader_subtype_134__v(a: &mut [Val]) -> R {
    ContentTypeHeader_subtype_134(std::mem::take(&mut a[0]))
}
static ContentTypeHeader_subtype_134__D: p::FnDef = p::FnDef {
    name: "subtype",
    qualname: "ContentTypeHeader.subtype",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentTypeHeader_content_type_135(mut self_: Val) -> R {
    return Ok(p::add(&p::add(&p::attr(&self_, S::maintype)?, &__k(36))?, &p::attr(&self_, S::subtype)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTypeHeader_content_type_135__v(a: &mut [Val]) -> R {
    ContentTypeHeader_content_type_135(std::mem::take(&mut a[0]))
}
static ContentTypeHeader_content_type_135__D: p::FnDef = p::FnDef {
    name: "content_type",
    qualname: "ContentTypeHeader.content_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentDispositionHeader_init_136(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let mut cd = Val::Unbound;
    p::super_call(&__g(14)?, &self_, S::init, {
        let mut a137_ = Args::default();
        a137_.extend(&args)?;
        a137_.extend_kw(&kw)?;
        a137_
    })?;
    cd = p::attr(&p::attr(&self_, S::_parse_tree)?, S::content_disposition)?;
    let t138_ = (if cd.is_none() { cd.clone() } else { crate::email::utils::_sanitize(cd.clone())? });
    p::set_attr(&self_, S::_content_disposition, t138_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentDispositionHeader_init_136__v(a: &mut [Val]) -> R {
    ContentDispositionHeader_init_136(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ContentDispositionHeader_init_136__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "ContentDispositionHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn ContentDispositionHeader_content_disposition_139(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_content_disposition)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentDispositionHeader_content_disposition_139__v(a: &mut [Val]) -> R {
    ContentDispositionHeader_content_disposition_139(std::mem::take(&mut a[0]))
}
static ContentDispositionHeader_content_disposition_139__D: p::FnDef = p::FnDef {
    name: "content_disposition",
    qualname: "ContentDispositionHeader.content_disposition",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentTransferEncodingHeader_parse_140(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let mut parse_tree = Val::Unbound;
    let t141_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
    p::setitem(&kwds, &__k(24), t141_.clone())?;
    parse_tree = t141_;
    let t142_ = Val::Str(p::str(&parse_tree)?);
    p::setitem(&kwds, &__k(18), t142_)?;
    p::call_method(&p::getitem(&kwds, &__k(17))?, S::extend, Args::from([p::attr(&parse_tree, S::all_defects)?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTransferEncodingHeader_parse_140__v(a: &mut [Val]) -> R {
    ContentTransferEncodingHeader_parse_140(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static ContentTransferEncodingHeader_parse_140__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "ContentTransferEncodingHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn ContentTransferEncodingHeader_init_143(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    p::super_call(&__g(15)?, &self_, S::init, {
        let mut a144_ = Args::default();
        a144_.extend(&args)?;
        a144_.extend_kw(&kw)?;
        a144_
    })?;
    let t145_ = crate::email::utils::_sanitize(p::attr(&p::attr(&self_, S::_parse_tree)?, S::cte)?)?;
    p::set_attr(&self_, S::_cte, t145_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTransferEncodingHeader_init_143__v(a: &mut [Val]) -> R {
    ContentTransferEncodingHeader_init_143(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static ContentTransferEncodingHeader_init_143__D: p::FnDef = p::FnDef {
    name: "init",
    qualname: "ContentTransferEncodingHeader.init",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn ContentTransferEncodingHeader_cte_146(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_cte)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentTransferEncodingHeader_cte_146__v(a: &mut [Val]) -> R {
    ContentTransferEncodingHeader_cte_146(std::mem::take(&mut a[0]))
}
static ContentTransferEncodingHeader_cte_146__D: p::FnDef = p::FnDef {
    name: "cte",
    qualname: "ContentTransferEncodingHeader.cte",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn MessageIDHeader_parse_147(mut cls: Val, mut value: Val, mut kwds: Val) -> R {
    let mut parse_tree = Val::Unbound;
    let t148_ = p::call_method(&cls, S::value_parser, Args::from([value.clone()]))?;
    p::setitem(&kwds, &__k(24), t148_.clone())?;
    parse_tree = t148_;
    let t149_ = Val::Str(p::str(&parse_tree)?);
    p::setitem(&kwds, &__k(18), t149_)?;
    p::call_method(&p::getitem(&kwds, &__k(17))?, S::extend, Args::from([p::attr(&parse_tree, S::all_defects)?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn MessageIDHeader_parse_147__v(a: &mut [Val]) -> R {
    MessageIDHeader_parse_147(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static MessageIDHeader_parse_147__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "MessageIDHeader.parse",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::value, p::Kind::Normal), (S::kwds, p::Kind::Normal)],
};
pub fn HeaderRegistry___init___151(
    mut self_: Val,
    mut base_class: Val,
    mut default_class: Val,
    mut use_default_map: Val,
) -> R {
    let t152_ = Val::dict(Default::default());
    p::set_attr(&self_, S::registry, t152_)?;
    let t153_ = base_class.clone();
    p::set_attr(&self_, S::base_class, t153_)?;
    let t154_ = default_class.clone();
    p::set_attr(&self_, S::default_class, t154_)?;
    if p::truthy(&use_default_map)? {
        p::call_method(&p::attr(&self_, S::registry)?, S::update, Args::from([__g(17)?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderRegistry___init___151__v(a: &mut [Val]) -> R {
    HeaderRegistry___init___151(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static HeaderRegistry___init___151__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "HeaderRegistry.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::base_class, p::Kind::Normal),
        (S::default_class, p::Kind::Normal),
        (S::use_default_map, p::Kind::Normal),
    ],
};
pub fn HeaderRegistry_map_to_type_155(mut self_: Val, mut name: Val, mut cls: Val) -> R {
    let t156_ = cls.clone();
    p::setitem(&p::attr(&self_, S::registry)?, &p::call_method(&name, S::lower, Args::default())?, t156_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderRegistry_map_to_type_155__v(a: &mut [Val]) -> R {
    HeaderRegistry_map_to_type_155(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HeaderRegistry_map_to_type_155__D: p::FnDef = p::FnDef {
    name: "map_to_type",
    qualname: "HeaderRegistry.map_to_type",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::cls, p::Kind::Normal)],
};
pub fn HeaderRegistry___getitem___157(mut self_: Val, mut name: Val) -> R {
    let mut cls = Val::Unbound;
    cls = p::call_method(
        &p::attr(&self_, S::registry)?,
        S::get,
        Args::from([p::call_method(&name, S::lower, Args::default())?, p::attr(&self_, S::default_class)?]),
    )?;
    return Ok(p::construct(
        T::Type,
        Args::from([
            p::add(&__k(57), &p::attr(&cls, S::__name__)?)?,
            Val::tuple([cls.clone(), p::attr(&self_, S::base_class)?]),
            Val::dict(Default::default()),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderRegistry___getitem___157__v(a: &mut [Val]) -> R {
    HeaderRegistry___getitem___157(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HeaderRegistry___getitem___157__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "HeaderRegistry.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn HeaderRegistry___call___158(mut self_: Val, mut name: Val, mut value: Val) -> R {
    return Ok(p::call(&p::getitem(&self_, &name)?, Args::from([name.clone(), value.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderRegistry___call___158__v(a: &mut [Val]) -> R {
    HeaderRegistry___call___158(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HeaderRegistry___call___158__D: p::FnDef = p::FnDef {
    name: "__call__",
    qualname: "HeaderRegistry.__call__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
