//! `ipaddress`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "ipaddress";
fn __part0() -> R<()> {
    __set(0, __k(0));
    __set(1, Val::Int(32i64));
    __set(2, Val::Int(128i64));
    __set(3, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("AddressValueError", "AddressValueError", __NAME, vec![__k(1)], ns)?;
        made
    });
    __set(4, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("NetmaskValueError", "NetmaskValueError", __NAME, vec![__k(1)], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(10));
        ns.set(
            S::exploded,
            p::functools::property(Args::from([p::Func::plain(
                &_IPAddressBase_exploded_50__D,
                _IPAddressBase_exploded_50__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::compressed,
            p::functools::property(Args::from([p::Func::plain(
                &_IPAddressBase_compressed_51__D,
                _IPAddressBase_compressed_51__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::reverse_pointer,
            p::functools::property(Args::from([p::Func::plain(
                &_IPAddressBase_reverse_pointer_52__D,
                _IPAddressBase_reverse_pointer_52__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::version,
            p::functools::property(Args::from([p::Func::plain(
                &_IPAddressBase_version_53__D,
                _IPAddressBase_version_53__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_check_int_address,
            p::Func::plain(&_IPAddressBase__check_int_address_54__D, _IPAddressBase__check_int_address_54__v, vec![]),
        );
        ns.set(
            S::_check_packed_address,
            p::Func::plain(
                &_IPAddressBase__check_packed_address_55__D,
                _IPAddressBase__check_packed_address_55__v,
                vec![],
            ),
        );
        ns.set(
            S::_ip_int_from_prefix,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__ip_int_from_prefix_56__D,
                _IPAddressBase__ip_int_from_prefix_56__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_prefix_from_ip_int,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__prefix_from_ip_int_57__D,
                _IPAddressBase__prefix_from_ip_int_57__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_report_invalid_netmask,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__report_invalid_netmask_58__D,
                _IPAddressBase__report_invalid_netmask_58__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_prefix_from_prefix_string,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__prefix_from_prefix_string_59__D,
                _IPAddressBase__prefix_from_prefix_string_59__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_prefix_from_ip_string,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__prefix_from_ip_string_65__D,
                _IPAddressBase__prefix_from_ip_string_65__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_split_addr_prefix,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_IPAddressBase__split_addr_prefix_75__D,
                _IPAddressBase__split_addr_prefix_75__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__reduce__,
            p::Func::plain(&_IPAddressBase___reduce___76__D, _IPAddressBase___reduce___76__v, vec![]),
        );
        let made = p::build_class("_IPAddressBase", "_IPAddressBase", __NAME, vec![], ns)?;
        made
    });
    __set(6, Val::None);
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(10));
        ns.set(S::__int__, p::Func::plain(&_BaseAddress___int___77__D, _BaseAddress___int___77__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&_BaseAddress___eq___78__D, _BaseAddress___eq___78__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&_BaseAddress___lt___83__D, _BaseAddress___lt___83__v, vec![]));
        ns.set(S::__add__, p::Func::plain(&_BaseAddress___add___84__D, _BaseAddress___add___84__v, vec![]));
        ns.set(S::__sub__, p::Func::plain(&_BaseAddress___sub___85__D, _BaseAddress___sub___85__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&_BaseAddress___repr___86__D, _BaseAddress___repr___86__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&_BaseAddress___str___87__D, _BaseAddress___str___87__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&_BaseAddress___hash___88__D, _BaseAddress___hash___88__v, vec![]));
        ns.set(
            S::_get_address_key,
            p::Func::plain(&_BaseAddress__get_address_key_89__D, _BaseAddress__get_address_key_89__v, vec![]),
        );
        ns.set(S::__reduce__, p::Func::plain(&_BaseAddress___reduce___90__D, _BaseAddress___reduce___90__v, vec![]));
        ns.set(S::__format__, p::Func::plain(&_BaseAddress___format___91__D, _BaseAddress___format___91__v, vec![]));
        let made = p::build_class("_BaseAddress", "_BaseAddress", __NAME, vec![__g(5)?], ns)?;
        made
    });
    __set(7, p::functools::total_ordering(Args::from([__g(7)?]))?);
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.set(S::__repr__, p::Func::plain(&_BaseNetwork___repr___97__D, _BaseNetwork___repr___97__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&_BaseNetwork___str___98__D, _BaseNetwork___str___98__v, vec![]));
        ns.set(S::hosts, p::Func::plain(&_BaseNetwork_hosts_99__D, _BaseNetwork_hosts_99__v, vec![]));
        ns.set(S::__iter__, p::Func::plain(&_BaseNetwork___iter___103__D, _BaseNetwork___iter___103__v, vec![]));
        ns.set(
            S::__getitem__,
            p::Func::plain(&_BaseNetwork___getitem___107__D, _BaseNetwork___getitem___107__v, vec![]),
        );
        ns.set(S::__lt__, p::Func::plain(&_BaseNetwork___lt___108__D, _BaseNetwork___lt___108__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&_BaseNetwork___eq___109__D, _BaseNetwork___eq___109__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&_BaseNetwork___hash___115__D, _BaseNetwork___hash___115__v, vec![]));
        ns.set(
            S::__contains__,
            p::Func::plain(&_BaseNetwork___contains___116__D, _BaseNetwork___contains___116__v, vec![]),
        );
        ns.set(S::overlaps, p::Func::plain(&_BaseNetwork_overlaps_117__D, _BaseNetwork_overlaps_117__v, vec![]));
        ns.set(
            S::broadcast_address,
            p::functools::cached_property(Args::from([p::Func::plain(
                &_BaseNetwork_broadcast_address_118__D,
                _BaseNetwork_broadcast_address_118__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::hostmask,
            p::functools::cached_property(Args::from([p::Func::plain(
                &_BaseNetwork_hostmask_119__D,
                _BaseNetwork_hostmask_119__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_with_prefixlen_120__D,
                _BaseNetwork_with_prefixlen_120__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_netmask,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_with_netmask_121__D,
                _BaseNetwork_with_netmask_121__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_hostmask,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_with_hostmask_122__D,
                _BaseNetwork_with_hostmask_122__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::num_addresses,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_num_addresses_123__D,
                _BaseNetwork_num_addresses_123__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_address_class,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork__address_class_124__D,
                _BaseNetwork__address_class_124__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_prefixlen_125__D,
                _BaseNetwork_prefixlen_125__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::address_exclude,
            p::Func::plain(&_BaseNetwork_address_exclude_126__D, _BaseNetwork_address_exclude_126__v, vec![]),
        );
        ns.set(
            S::compare_networks,
            p::Func::plain(&_BaseNetwork_compare_networks_137__D, _BaseNetwork_compare_networks_137__v, vec![]),
        );
        ns.set(
            S::_get_networks_key,
            p::Func::plain(&_BaseNetwork__get_networks_key_138__D, _BaseNetwork__get_networks_key_138__v, vec![]),
        );
        ns.set(
            S::subnets,
            p::Func::plain(
                &_BaseNetwork_subnets_139__D,
                _BaseNetwork_subnets_139__v,
                vec![Val::Unbound, Val::Int(1i64), Val::None],
            ),
        );
        ns.set(
            S::supernet,
            p::Func::plain(
                &_BaseNetwork_supernet_143__D,
                _BaseNetwork_supernet_143__v,
                vec![Val::Unbound, Val::Int(1i64), Val::None],
            ),
        );
        ns.set(
            S::is_multicast,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_multicast_144__D,
                _BaseNetwork_is_multicast_144__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_is_subnet_of,
            p::functools::staticmethod(Args::from([p::Func::plain(
                &_BaseNetwork__is_subnet_of_146__D,
                _BaseNetwork__is_subnet_of_146__v,
                vec![],
            )]))?,
        );
        ns.set(S::subnet_of, p::Func::plain(&_BaseNetwork_subnet_of_153__D, _BaseNetwork_subnet_of_153__v, vec![]));
        ns.set(
            S::supernet_of,
            p::Func::plain(&_BaseNetwork_supernet_of_154__D, _BaseNetwork_supernet_of_154__v, vec![]),
        );
        ns.set(
            S::is_reserved,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_reserved_155__D,
                _BaseNetwork_is_reserved_155__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_link_local,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_link_local_157__D,
                _BaseNetwork_is_link_local_157__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_private,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_private_159__D,
                _BaseNetwork_is_private_159__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_global,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_global_168__D,
                _BaseNetwork_is_global_168__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_unspecified,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_unspecified_169__D,
                _BaseNetwork_is_unspecified_169__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_loopback,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseNetwork_is_loopback_171__D,
                _BaseNetwork_is_loopback_171__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("_BaseNetwork", "_BaseNetwork", __NAME, vec![__g(5)?], ns)?;
        made
    });
    __set(8, p::functools::total_ordering(Args::from([__g(8)?]))?);
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(9, {
        let mut ns = p::Namespace::default();
        ns.set(S::_private_networks, Val::list(vec![]));
        let made = p::build_class("_BaseConstants", "_BaseConstants", __NAME, vec![], ns)?;
        made
    });
    let t173_ = __g(9)?;
    p::set_attr(&__g(8)?, S::_constants, t173_)?;
    __set(10, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(10));
        ns.set(S::_version, Val::Int(4i64));
        ns.set(S::_ALL_ONES, p::sub(&p::pow(2i64, &__g(1)?)?, 1i64)?);
        ns.set(S::_max_prefixlen, __g(1)?);
        ns.set(S::_netmask_cache, Val::dict(Default::default()));
        ns.set(
            S::_explode_shorthand_ip_string,
            p::Func::plain(
                &_BaseV4__explode_shorthand_ip_string_174__D,
                _BaseV4__explode_shorthand_ip_string_174__v,
                vec![],
            ),
        );
        ns.set(
            S::_make_netmask,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV4__make_netmask_175__D,
                _BaseV4__make_netmask_175__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_ip_int_from_string,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV4__ip_int_from_string_182__D,
                _BaseV4__ip_int_from_string_182__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_parse_octet,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV4__parse_octet_186__D,
                _BaseV4__parse_octet_186__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_string_from_ip_int,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV4__string_from_ip_int_187__D,
                _BaseV4__string_from_ip_int_187__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_reverse_pointer,
            p::Func::plain(&_BaseV4__reverse_pointer_188__D, _BaseV4__reverse_pointer_188__v, vec![]),
        );
        ns.set(
            S::max_prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseV4_max_prefixlen_189__D,
                _BaseV4_max_prefixlen_189__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::version,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseV4_version_190__D,
                _BaseV4_version_190__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("_BaseV4", "_BaseV4", __NAME, vec![], ns)?;
        made
    });
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(56));
        ns.set(S::__init__, p::Func::plain(&IPv4Address___init___191__D, IPv4Address___init___191__v, vec![]));
        ns.set(
            S::packed,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_packed_196__D,
                IPv4Address_packed_196__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_reserved,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_is_reserved_197__D,
                IPv4Address_is_reserved_197__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_private,
            p::functools::property(Args::from([p::call1(
                &p::functools::lru_cache(Args::default())?,
                p::Func::plain(&IPv4Address_is_private_198__D, IPv4Address_is_private_198__v, vec![]),
            )?]))?,
        );
        ns.set(
            S::is_global,
            p::functools::property(Args::from([p::call1(
                &p::functools::lru_cache(Args::default())?,
                p::Func::plain(&IPv4Address_is_global_207__D, IPv4Address_is_global_207__v, vec![]),
            )?]))?,
        );
        ns.set(
            S::is_multicast,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_is_multicast_208__D,
                IPv4Address_is_multicast_208__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_unspecified,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_is_unspecified_209__D,
                IPv4Address_is_unspecified_209__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_loopback,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_is_loopback_210__D,
                IPv4Address_is_loopback_210__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_link_local,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Address_is_link_local_211__D,
                IPv4Address_is_link_local_211__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("IPv4Address", "IPv4Address", __NAME, vec![__g(10)?, __g(7)?], ns)?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&IPv4Interface___init___212__D, IPv4Interface___init___212__v, vec![]));
        ns.set(
            S::hostmask,
            p::functools::cached_property(Args::from([p::Func::plain(
                &IPv4Interface_hostmask_219__D,
                IPv4Interface_hostmask_219__v,
                vec![],
            )]))?,
        );
        ns.set(S::__str__, p::Func::plain(&IPv4Interface___str___220__D, IPv4Interface___str___220__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&IPv4Interface___eq___221__D, IPv4Interface___eq___221__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&IPv4Interface___lt___225__D, IPv4Interface___lt___225__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&IPv4Interface___hash___231__D, IPv4Interface___hash___231__v, vec![]));
        ns.set(S::__reduce__, p::attr(&__g(5)?, S::__reduce__)?);
        ns.set(
            S::ip,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Interface_ip_232__D,
                IPv4Interface_ip_232__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Interface_with_prefixlen_233__D,
                IPv4Interface_with_prefixlen_233__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_netmask,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Interface_with_netmask_234__D,
                IPv4Interface_with_netmask_234__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_hostmask,
            p::functools::property(Args::from([p::Func::plain(
                &IPv4Interface_with_hostmask_235__D,
                IPv4Interface_with_hostmask_235__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("IPv4Interface", "IPv4Interface", __NAME, vec![__g(11)?], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.set(S::_address_class, __g(11)?);
        ns.set(
            S::__init__,
            p::Func::plain(
                &IPv4Network___init___236__D,
                IPv4Network___init___236__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::is_global,
            p::functools::property(Args::from([p::call1(
                &p::functools::lru_cache(Args::default())?,
                p::Func::plain(&IPv4Network_is_global_248__D, IPv4Network_is_global_248__v, vec![]),
            )?]))?,
        );
        let made = p::build_class("IPv4Network", "IPv4Network", __NAME, vec![__g(10)?, __g(8)?], ns)?;
        made
    });
    __set(14, {
        let mut ns = p::Namespace::default();
        ns.set(S::_linklocal_network, p::call(&__g(13)?, Args::from([__k(59)]))?);
        ns.set(S::_loopback_network, p::call(&__g(13)?, Args::from([__k(60)]))?);
        ns.set(S::_multicast_network, p::call(&__g(13)?, Args::from([__k(61)]))?);
        ns.set(S::_public_network, p::call(&__g(13)?, Args::from([__k(58)]))?);
        ns.set(
            S::_private_networks,
            Val::list(vec![
                p::call(&__g(13)?, Args::from([__k(62)]))?,
                p::call(&__g(13)?, Args::from([__k(63)]))?,
                p::call(&__g(13)?, Args::from([__k(60)]))?,
                p::call(&__g(13)?, Args::from([__k(59)]))?,
                p::call(&__g(13)?, Args::from([__k(64)]))?,
                p::call(&__g(13)?, Args::from([__k(65)]))?,
                p::call(&__g(13)?, Args::from([__k(66)]))?,
                p::call(&__g(13)?, Args::from([__k(67)]))?,
                p::call(&__g(13)?, Args::from([__k(68)]))?,
                p::call(&__g(13)?, Args::from([__k(69)]))?,
                p::call(&__g(13)?, Args::from([__k(70)]))?,
                p::call(&__g(13)?, Args::from([__k(71)]))?,
                p::call(&__g(13)?, Args::from([__k(72)]))?,
                p::call(&__g(13)?, Args::from([__k(73)]))?,
            ]),
        );
        ns.set(
            S::_private_networks_exceptions,
            Val::list(vec![p::call(&__g(13)?, Args::from([__k(74)]))?, p::call(&__g(13)?, Args::from([__k(75)]))?]),
        );
        ns.set(S::_reserved_network, p::call(&__g(13)?, Args::from([__k(72)]))?);
        ns.set(S::_unspecified_address, p::call(&__g(11)?, Args::from([__k(76)]))?);
        let made = p::build_class("_IPv4Constants", "_IPv4Constants", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part2() -> R<()> {
    let t249_ = __g(14)?;
    p::set_attr(&__g(11)?, S::_constants, t249_)?;
    let t250_ = __g(14)?;
    p::set_attr(&__g(13)?, S::_constants, t250_)?;
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(10));
        ns.set(S::_version, Val::Int(6i64));
        ns.set(S::_ALL_ONES, p::sub(&p::pow(2i64, &__g(2)?)?, 1i64)?);
        ns.set(S::_HEXTET_COUNT, Val::Int(8i64));
        ns.set(S::_HEX_DIGITS, p::construct(T::FrozenSet, Args::from([__k(77)]))?);
        ns.set(S::_max_prefixlen, __g(2)?);
        ns.set(S::_netmask_cache, Val::dict(Default::default()));
        ns.set(
            S::_make_netmask,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV6__make_netmask_251__D,
                _BaseV6__make_netmask_251__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_ip_int_from_string,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV6__ip_int_from_string_255__D,
                _BaseV6__ip_int_from_string_255__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_parse_hextet,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV6__parse_hextet_273__D,
                _BaseV6__parse_hextet_273__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_compress_hextets,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV6__compress_hextets_274__D,
                _BaseV6__compress_hextets_274__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_string_from_ip_int,
            p::functools::classmethod(Args::from([p::Func::plain(
                &_BaseV6__string_from_ip_int_281__D,
                _BaseV6__string_from_ip_int_281__v,
                vec![Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::_explode_shorthand_ip_string,
            p::Func::plain(
                &_BaseV6__explode_shorthand_ip_string_285__D,
                _BaseV6__explode_shorthand_ip_string_285__v,
                vec![],
            ),
        );
        ns.set(
            S::_reverse_pointer,
            p::Func::plain(&_BaseV6__reverse_pointer_289__D, _BaseV6__reverse_pointer_289__v, vec![]),
        );
        ns.set(
            S::_split_scope_id,
            p::functools::staticmethod(Args::from([p::Func::plain(
                &_BaseV6__split_scope_id_290__D,
                _BaseV6__split_scope_id_290__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::max_prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseV6_max_prefixlen_295__D,
                _BaseV6_max_prefixlen_295__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::version,
            p::functools::property(Args::from([p::Func::plain(
                &_BaseV6_version_296__D,
                _BaseV6_version_296__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("_BaseV6", "_BaseV6", __NAME, vec![], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(95));
        ns.set(S::__init__, p::Func::plain(&IPv6Address___init___297__D, IPv6Address___init___297__v, vec![]));
        ns.set(
            S::_explode_shorthand_ip_string,
            p::Func::plain(
                &IPv6Address__explode_shorthand_ip_string_307__D,
                IPv6Address__explode_shorthand_ip_string_307__v,
                vec![],
            ),
        );
        ns.set(
            S::_reverse_pointer,
            p::Func::plain(&IPv6Address__reverse_pointer_309__D, IPv6Address__reverse_pointer_309__v, vec![]),
        );
        ns.set(
            S::_ipv4_mapped_ipv6_to_str,
            p::Func::plain(
                &IPv6Address__ipv4_mapped_ipv6_to_str_311__D,
                IPv6Address__ipv4_mapped_ipv6_to_str_311__v,
                vec![],
            ),
        );
        ns.set(S::__str__, p::Func::plain(&IPv6Address___str___312__D, IPv6Address___str___312__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&IPv6Address___hash___313__D, IPv6Address___hash___313__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&IPv6Address___eq___314__D, IPv6Address___eq___314__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&IPv6Address___reduce___315__D, IPv6Address___reduce___315__v, vec![]));
        ns.set(
            S::scope_id,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_scope_id_316__D,
                IPv6Address_scope_id_316__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::packed,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_packed_317__D,
                IPv6Address_packed_317__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_multicast,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_multicast_318__D,
                IPv6Address_is_multicast_318__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_reserved,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_reserved_319__D,
                IPv6Address_is_reserved_319__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_link_local,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_link_local_324__D,
                IPv6Address_is_link_local_324__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_site_local,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_site_local_325__D,
                IPv6Address_is_site_local_325__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_private,
            p::functools::property(Args::from([p::call1(
                &p::functools::lru_cache(Args::default())?,
                p::Func::plain(&IPv6Address_is_private_326__D, IPv6Address_is_private_326__v, vec![]),
            )?]))?,
        );
        ns.set(
            S::is_global,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_global_335__D,
                IPv6Address_is_global_335__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_unspecified,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_unspecified_336__D,
                IPv6Address_is_unspecified_336__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_loopback,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_is_loopback_337__D,
                IPv6Address_is_loopback_337__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::ipv4_mapped,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_ipv4_mapped_338__D,
                IPv6Address_ipv4_mapped_338__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::teredo,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_teredo_339__D,
                IPv6Address_teredo_339__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::sixtofour,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Address_sixtofour_340__D,
                IPv6Address_sixtofour_340__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("IPv6Address", "IPv6Address", __NAME, vec![__g(15)?, __g(7)?], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&IPv6Interface___init___341__D, IPv6Interface___init___341__v, vec![]));
        ns.set(
            S::hostmask,
            p::functools::cached_property(Args::from([p::Func::plain(
                &IPv6Interface_hostmask_348__D,
                IPv6Interface_hostmask_348__v,
                vec![],
            )]))?,
        );
        ns.set(S::__str__, p::Func::plain(&IPv6Interface___str___349__D, IPv6Interface___str___349__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&IPv6Interface___eq___350__D, IPv6Interface___eq___350__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&IPv6Interface___lt___354__D, IPv6Interface___lt___354__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&IPv6Interface___hash___360__D, IPv6Interface___hash___360__v, vec![]));
        ns.set(S::__reduce__, p::attr(&__g(5)?, S::__reduce__)?);
        ns.set(
            S::ip,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_ip_361__D,
                IPv6Interface_ip_361__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_prefixlen,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_with_prefixlen_362__D,
                IPv6Interface_with_prefixlen_362__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_netmask,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_with_netmask_363__D,
                IPv6Interface_with_netmask_363__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::with_hostmask,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_with_hostmask_364__D,
                IPv6Interface_with_hostmask_364__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_unspecified,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_is_unspecified_365__D,
                IPv6Interface_is_unspecified_365__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::is_loopback,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Interface_is_loopback_367__D,
                IPv6Interface_is_loopback_367__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("IPv6Interface", "IPv6Interface", __NAME, vec![__g(16)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part3() -> R<()> {
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(S::_address_class, __g(16)?);
        ns.set(
            S::__init__,
            p::Func::plain(
                &IPv6Network___init___369__D,
                IPv6Network___init___369__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(S::hosts, p::Func::plain(&IPv6Network_hosts_381__D, IPv6Network_hosts_381__v, vec![]));
        ns.set(
            S::is_site_local,
            p::functools::property(Args::from([p::Func::plain(
                &IPv6Network_is_site_local_385__D,
                IPv6Network_is_site_local_385__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("IPv6Network", "IPv6Network", __NAME, vec![__g(15)?, __g(8)?], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        ns.set(S::_linklocal_network, p::call(&__g(18)?, Args::from([__k(98)]))?);
        ns.set(S::_multicast_network, p::call(&__g(18)?, Args::from([__k(99)]))?);
        ns.set(
            S::_private_networks,
            Val::list(vec![
                p::call(&__g(18)?, Args::from([__k(100)]))?,
                p::call(&__g(18)?, Args::from([__k(101)]))?,
                p::call(&__g(18)?, Args::from([__k(102)]))?,
                p::call(&__g(18)?, Args::from([__k(103)]))?,
                p::call(&__g(18)?, Args::from([__k(104)]))?,
                p::call(&__g(18)?, Args::from([__k(105)]))?,
                p::call(&__g(18)?, Args::from([__k(106)]))?,
                p::call(&__g(18)?, Args::from([__k(107)]))?,
                p::call(&__g(18)?, Args::from([__k(108)]))?,
                p::call(&__g(18)?, Args::from([__k(109)]))?,
                p::call(&__g(18)?, Args::from([__k(98)]))?,
            ]),
        );
        ns.set(
            S::_private_networks_exceptions,
            Val::list(vec![
                p::call(&__g(18)?, Args::from([__k(110)]))?,
                p::call(&__g(18)?, Args::from([__k(111)]))?,
                p::call(&__g(18)?, Args::from([__k(112)]))?,
                p::call(&__g(18)?, Args::from([__k(113)]))?,
                p::call(&__g(18)?, Args::from([__k(114)]))?,
                p::call(&__g(18)?, Args::from([__k(115)]))?,
            ]),
        );
        ns.set(
            S::_reserved_networks,
            Val::list(vec![
                p::call(&__g(18)?, Args::from([__k(116)]))?,
                p::call(&__g(18)?, Args::from([__k(117)]))?,
                p::call(&__g(18)?, Args::from([__k(118)]))?,
                p::call(&__g(18)?, Args::from([__k(119)]))?,
                p::call(&__g(18)?, Args::from([__k(120)]))?,
                p::call(&__g(18)?, Args::from([__k(121)]))?,
                p::call(&__g(18)?, Args::from([__k(122)]))?,
                p::call(&__g(18)?, Args::from([__k(123)]))?,
                p::call(&__g(18)?, Args::from([__k(124)]))?,
                p::call(&__g(18)?, Args::from([__k(125)]))?,
                p::call(&__g(18)?, Args::from([__k(126)]))?,
                p::call(&__g(18)?, Args::from([__k(127)]))?,
                p::call(&__g(18)?, Args::from([__k(128)]))?,
                p::call(&__g(18)?, Args::from([__k(129)]))?,
                p::call(&__g(18)?, Args::from([__k(130)]))?,
            ]),
        );
        ns.set(S::_sitelocal_network, p::call(&__g(18)?, Args::from([__k(131)]))?);
        let made = p::build_class("_IPv6Constants", "_IPv6Constants", __NAME, vec![], ns)?;
        made
    });
    let t387_ = __g(19)?;
    p::set_attr(&__g(16)?, S::_constants, t387_)?;
    let t388_ = __g(19)?;
    p::set_attr(&__g(18)?, S::_constants, t388_)?;
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1, __part2, __part3])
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
pub fn g____version__() -> R {
    __g(0)
}
pub fn g__IPV4LENGTH() -> R {
    __g(1)
}
pub fn g__IPV6LENGTH() -> R {
    __g(2)
}
pub fn g__AddressValueError() -> R {
    __g(3)
}
pub fn g__NetmaskValueError() -> R {
    __g(4)
}
pub fn g___IPAddressBase() -> R {
    __g(5)
}
pub fn g___address_fmt_re() -> R {
    __g(6)
}
pub fn g___BaseAddress() -> R {
    __g(7)
}
pub fn g___BaseNetwork() -> R {
    __g(8)
}
pub fn g___BaseConstants() -> R {
    __g(9)
}
pub fn g___BaseV4() -> R {
    __g(10)
}
pub fn g__IPv4Address() -> R {
    __g(11)
}
pub fn g__IPv4Interface() -> R {
    __g(12)
}
pub fn g__IPv4Network() -> R {
    __g(13)
}
pub fn g___IPv4Constants() -> R {
    __g(14)
}
pub fn g___BaseV6() -> R {
    __g(15)
}
pub fn g__IPv6Address() -> R {
    __g(16)
}
pub fn g__IPv6Interface() -> R {
    __g(17)
}
pub fn g__IPv6Network() -> R {
    __g(18)
}
pub fn g___IPv6Constants() -> R {
    __g(19)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "functools" => p::functools::module(),
        "ip_address" => ip_address__f(),
        "ip_network" => ip_network__f(),
        "ip_interface" => ip_interface__f(),
        "v4_int_to_packed" => v4_int_to_packed__f(),
        "v6_int_to_packed" => v6_int_to_packed__f(),
        "_split_optional_netmask" => _split_optional_netmask__f(),
        "_find_address_range" => _find_address_range__f(),
        "_count_righthand_zero_bits" => _count_righthand_zero_bits__f(),
        "summarize_address_range" => summarize_address_range__f(),
        "_collapse_addresses_internal" => _collapse_addresses_internal__f(),
        "collapse_addresses" => collapse_addresses__f(),
        "get_mixed_type_key" => get_mixed_type_key__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(32); static __K: p::Globals = p::Globals::new(132); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("1.0"),
    || p::tval(T::ValueError),
    || Val::str("Address negative or too large for IPv4"),
    || Val::str("Address negative or too large for IPv6"),
    || Val::str("/"),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || Val::str("first and last must be IP addresses, not networks"),
    || Val::str("%s and %s are not of the same version"),
    || Val::str("last IP address must be greater than first"),
    || Val::str("unknown IP version"),
    || Val::tuple([]),
    || p::tval(T::Property),
    || Val::str("%200s has no version specified"),
    || Val::str("%d (< 0) is not permitted as an IPv%d address"),
    || Val::str("%d (>= 2**%d) is not permitted as an IPv%d address"),
    || Val::str("%r (len %d != %d) is not permitted as an IPv%d address"),
    || p::tval(T::ClassMethod),
    || Val::str("big"),
    || Val::str("Netmask pattern %r mixes zeroes & ones"),
    || Val::str("%r is not a valid netmask"),
    || Val::str("%s(%r)"),
    || p::builtins::function(S::hex).unwrap_or_default(),
    || p::builtins::function(S::format).unwrap_or_default(),
    || Val::str("(#?)(_?)([xbnX])"),
    || Val::str("b"),
    || Val::str("x"),
    || p::native_attr(&p::functools::module(), S::total_ordering),
    || Val::str("%s/%d"),
    || Val::str("address out of range"),
    || p::native_attr(&p::functools::module(), S::cached_property),
    || Val::str("%s/%s"),
    || Val::str("%200s has no associated address class"),
    || Val::str("%s is not a network object"),
    || Val::str("%s not contained in %s"),
    || Val::str("Error performing exclusion: s1: %s s2: %s other: %s"),
    || Val::str("%s and %s are not of the same type"),
    || Val::str("new prefix must be longer"),
    || Val::str("cannot set prefixlen_diff and new_prefix"),
    || Val::str("prefix length diff must be > 0"),
    || Val::str("prefix length diff %d is invalid for netblock %s"),
    || Val::str("new prefix must be shorter"),
    || Val::str("current prefixlen is %d, cannot have a prefixlen_diff of %d"),
    || p::tval(T::StaticMethod),
    || Val::str("Address cannot be empty"),
    || Val::str("."),
    || Val::str("Expected 4 octets in %r"),
    || p::tval(T::Int),
    || p::builtins::function(S::map).unwrap_or_default(),
    || Val::str("%s in %r"),
    || Val::str("Empty octet not permitted"),
    || Val::str("Only decimal digits permitted in %r"),
    || Val::str("At most 3 characters permitted in %r"),
    || Val::str("Leading zeros are not permitted in %r"),
    || Val::str("Octet %d (> 255) not permitted"),
    || p::tval(T::Str),
    || Val::str(".in-addr.arpa"),
    || Val::tuple([Val::str("_ip"), Val::str("__weakref__")]),
    || Val::str("%s has host bits set"),
    || Val::str("100.64.0.0/10"),
    || Val::str("169.254.0.0/16"),
    || Val::str("127.0.0.0/8"),
    || Val::str("224.0.0.0/4"),
    || Val::str("0.0.0.0/8"),
    || Val::str("10.0.0.0/8"),
    || Val::str("172.16.0.0/12"),
    || Val::str("192.0.0.0/24"),
    || Val::str("192.0.0.170/31"),
    || Val::str("192.0.2.0/24"),
    || Val::str("192.168.0.0/16"),
    || Val::str("198.18.0.0/15"),
    || Val::str("198.51.100.0/24"),
    || Val::str("203.0.113.0/24"),
    || Val::str("240.0.0.0/4"),
    || Val::str("255.255.255.255/32"),
    || Val::str("192.0.0.9/32"),
    || Val::str("192.0.0.10/32"),
    || Val::str("0.0.0.0"),
    || Val::str("0123456789ABCDEFabcdef"),
    || Val::str(":"),
    || Val::str("At least %d parts expected in %r"),
    || Val::str("%x"),
    || Val::str("At most %d colons permitted in %r"),
    || Val::str("At most one '::' permitted in %r"),
    || Val::str("Leading ':' only permitted as part of '::' in %r"),
    || Val::str("Trailing ':' only permitted as part of '::' in %r"),
    || Val::str("Expected at most %d other parts with '::' in %r"),
    || Val::str("Exactly %d parts expected without '::' in %r"),
    || Val::str("Only hex digits permitted in %r"),
    || Val::str("At most 4 characters permitted in %r"),
    || Val::str(""),
    || Val::str("IPv6 address is too large"),
    || Val::str("%032x"),
    || Val::str(".ip6.arpa"),
    || Val::str("%"),
    || Val::str("Invalid IPv6 address: \"%r\""),
    || Val::tuple([Val::str("_ip"), Val::str("_scope_id"), Val::str("__weakref__")]),
    || Val::str("Can not apply to non-IPv4-mapped IPv6 address %s"),
    || Val::str("%s:%s"),
    || Val::str("fe80::/10"),
    || Val::str("ff00::/8"),
    || Val::str("::1/128"),
    || Val::str("::/128"),
    || Val::str("::ffff:0:0/96"),
    || Val::str("64:ff9b:1::/48"),
    || Val::str("100::/64"),
    || Val::str("2001::/23"),
    || Val::str("2001:db8::/32"),
    || Val::str("2002::/16"),
    || Val::str("3fff::/20"),
    || Val::str("fc00::/7"),
    || Val::str("2001:1::1/128"),
    || Val::str("2001:1::2/128"),
    || Val::str("2001:3::/32"),
    || Val::str("2001:4:112::/48"),
    || Val::str("2001:20::/28"),
    || Val::str("2001:30::/28"),
    || Val::str("::/8"),
    || Val::str("100::/8"),
    || Val::str("200::/7"),
    || Val::str("400::/6"),
    || Val::str("800::/5"),
    || Val::str("1000::/4"),
    || Val::str("4000::/3"),
    || Val::str("6000::/3"),
    || Val::str("8000::/3"),
    || Val::str("A000::/3"),
    || Val::str("C000::/3"),
    || Val::str("E000::/4"),
    || Val::str("F000::/5"),
    || Val::str("F800::/6"),
    || Val::str("FE00::/9"),
    || Val::str("fec0::/10"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__version__",
    "IPV4LENGTH",
    "IPV6LENGTH",
    "AddressValueError",
    "NetmaskValueError",
    "_IPAddressBase",
    "_address_fmt_re",
    "_BaseAddress",
    "_BaseNetwork",
    "_BaseConstants",
    "_BaseV4",
    "IPv4Address",
    "IPv4Interface",
    "IPv4Network",
    "_IPv4Constants",
    "_BaseV6",
    "IPv6Address",
    "IPv6Interface",
    "IPv6Network",
    "_IPv6Constants",
    "ip_address",
    "ip_network",
    "ip_interface",
    "v4_int_to_packed",
    "v6_int_to_packed",
    "_split_optional_netmask",
    "_find_address_range",
    "_count_righthand_zero_bits",
    "summarize_address_range",
    "_collapse_addresses_internal",
    "collapse_addresses",
    "get_mixed_type_key",
];
pub fn ip_address(mut address: Val) -> R {
    let r2_: R<()> = 'try1_: {
        return Ok(p::t!('try1_, p::call(&p::t!('try1_, __g(11)), Args::from([address.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if (e3_.matches(&__g(3)?)? || e3_.matches(&__g(4)?)?) {
            } else {
                return Err(e3_);
            }
        }
    }
    let r5_: R<()> = 'try4_: {
        return Ok(p::t!('try4_, p::call(&p::t!('try4_, __g(16)), Args::from([address.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if (e6_.matches(&__g(3)?)? || e6_.matches(&__g(4)?)?) {
            } else {
                return Err(e6_);
            }
        }
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([{
                let mut s7_ = String::new();
                p::piece(&mut s7_, &address, 'r', "")?;
                s7_.push_str(" does not appear to be an IPv4 or IPv6 address");
                Val::str(s7_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ip_address__v(a: &mut [Val]) -> R {
    ip_address(std::mem::take(&mut a[0]))
}
static ip_address__D: p::FnDef =
    p::FnDef { name: "ip_address", qualname: "ip_address", module: __NAME, params: &[(S::address, p::Kind::Normal)] };
pub fn ip_address__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&ip_address__D, ip_address__v, vec![]))
}
pub fn ip_network(mut address: Val, mut strict: Val) -> R {
    let r9_: R<()> = 'try8_: {
        return Ok(p::t!('try8_, p::call(&p::t!('try8_, __g(13)), Args::from([address.clone(), strict.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r9_ {
        Ok(()) => {}
        Err(e10_) => {
            if (e10_.matches(&__g(3)?)? || e10_.matches(&__g(4)?)?) {
            } else {
                return Err(e10_);
            }
        }
    }
    let r12_: R<()> = 'try11_: {
        return Ok(p::t!('try11_, p::call(&p::t!('try11_, __g(18)), Args::from([address.clone(), strict.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r12_ {
        Ok(()) => {}
        Err(e13_) => {
            if (e13_.matches(&__g(3)?)? || e13_.matches(&__g(4)?)?) {
            } else {
                return Err(e13_);
            }
        }
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([{
                let mut s14_ = String::new();
                p::piece(&mut s14_, &address, 'r', "")?;
                s14_.push_str(" does not appear to be an IPv4 or IPv6 network");
                Val::str(s14_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ip_network__v(a: &mut [Val]) -> R {
    ip_network(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ip_network__D: p::FnDef = p::FnDef {
    name: "ip_network",
    qualname: "ip_network",
    module: __NAME,
    params: &[(S::address, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn ip_network__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&ip_network__D, ip_network__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn ip_interface(mut address: Val) -> R {
    let r16_: R<()> = 'try15_: {
        return Ok(p::t!('try15_, p::call(&p::t!('try15_, __g(12)), Args::from([address.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r16_ {
        Ok(()) => {}
        Err(e17_) => {
            if (e17_.matches(&__g(3)?)? || e17_.matches(&__g(4)?)?) {
            } else {
                return Err(e17_);
            }
        }
    }
    let r19_: R<()> = 'try18_: {
        return Ok(p::t!('try18_, p::call(&p::t!('try18_, __g(17)), Args::from([address.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r19_ {
        Ok(()) => {}
        Err(e20_) => {
            if (e20_.matches(&__g(3)?)? || e20_.matches(&__g(4)?)?) {
            } else {
                return Err(e20_);
            }
        }
    }
    {
        let e = p::raised(p::construct(
            T::ValueError,
            Args::from([{
                let mut s21_ = String::new();
                p::piece(&mut s21_, &address, 'r', "")?;
                s21_.push_str(" does not appear to be an IPv4 or IPv6 interface");
                Val::str(s21_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ip_interface__v(a: &mut [Val]) -> R {
    ip_interface(std::mem::take(&mut a[0]))
}
static ip_interface__D: p::FnDef = p::FnDef {
    name: "ip_interface",
    qualname: "ip_interface",
    module: __NAME,
    params: &[(S::address, p::Kind::Normal)],
};
pub fn ip_interface__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&ip_interface__D, ip_interface__v, vec![]))
}
pub fn v4_int_to_packed(mut address: Val) -> R {
    let r23_: R<()> = 'try22_: {
        return Ok(p::t!('try22_, p::call_method(&address, S::to_bytes, Args::from([Val::Int(4i64)]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r23_ {
        Ok(()) => {}
        Err(e24_) => {
            if e24_.is(T::OverflowError) {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(2)]))?).during(&e24_);
                    return Err(e);
                }
            } else {
                return Err(e24_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn v4_int_to_packed__v(a: &mut [Val]) -> R {
    v4_int_to_packed(std::mem::take(&mut a[0]))
}
static v4_int_to_packed__D: p::FnDef = p::FnDef {
    name: "v4_int_to_packed",
    qualname: "v4_int_to_packed",
    module: __NAME,
    params: &[(S::address, p::Kind::Normal)],
};
pub fn v4_int_to_packed__f() -> Val {
    p::cached(&__G, 23, || p::Func::plain(&v4_int_to_packed__D, v4_int_to_packed__v, vec![]))
}
pub fn v6_int_to_packed(mut address: Val) -> R {
    let r26_: R<()> = 'try25_: {
        return Ok(p::t!('try25_, p::call_method(&address, S::to_bytes, Args::from([Val::Int(16i64)]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r26_ {
        Ok(()) => {}
        Err(e27_) => {
            if e27_.is(T::OverflowError) {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(3)]))?).during(&e27_);
                    return Err(e);
                }
            } else {
                return Err(e27_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn v6_int_to_packed__v(a: &mut [Val]) -> R {
    v6_int_to_packed(std::mem::take(&mut a[0]))
}
static v6_int_to_packed__D: p::FnDef = p::FnDef {
    name: "v6_int_to_packed",
    qualname: "v6_int_to_packed",
    module: __NAME,
    params: &[(S::address, p::Kind::Normal)],
};
pub fn v6_int_to_packed__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&v6_int_to_packed__D, v6_int_to_packed__v, vec![]))
}
pub fn _split_optional_netmask(mut address: Val) -> R {
    let mut addr = Val::Unbound;
    addr = p::call_method(&Val::Str(p::str(&address)?), S::split, Args::from([__k(4)]))?;
    if p::gt(p::len(&addr)?, 2i64)? {
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([{
                    let mut s28_ = String::new();
                    s28_.push_str("Only one '/' permitted in ");
                    p::piece(&mut s28_, &address, 'r', "")?;
                    Val::str(s28_)
                }]),
            )?);
            return Err(e);
        }
    }
    return Ok(addr.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _split_optional_netmask__v(a: &mut [Val]) -> R {
    _split_optional_netmask(std::mem::take(&mut a[0]))
}
static _split_optional_netmask__D: p::FnDef = p::FnDef {
    name: "_split_optional_netmask",
    qualname: "_split_optional_netmask",
    module: __NAME,
    params: &[(S::address, p::Kind::Normal)],
};
pub fn _split_optional_netmask__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&_split_optional_netmask__D, _split_optional_netmask__v, vec![]))
}
pub fn _find_address_range(mut addresses: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut it = Val::Unbound;
        let mut first = Val::Unbound;
        let mut last = Val::Unbound;
        let mut ip = Val::Unbound;
        it = p::call(&__k(5), Args::from([addresses.clone()]))?;
        let t29_ = p::builtins::next(&it)?;
        first = t29_.clone();
        last = t29_;
        let mut it30_ = p::iter(&it)?;
        'l32_: while let Some(t31_) = it30_.next()? {
            ip = t31_;
            if p::ne(&p::attr(&ip, S::_ip)?, &p::add(&p::attr(&last, S::_ip)?, 1i64)?)? {
                y__.give(Val::tuple([first.clone(), last.clone()])).await?;
                first = ip.clone();
            }
            last = ip.clone();
        }
        y__.give(Val::tuple([first.clone(), last.clone()])).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _find_address_range__v(a: &mut [Val]) -> R {
    _find_address_range(std::mem::take(&mut a[0]))
}
static _find_address_range__D: p::FnDef = p::FnDef {
    name: "_find_address_range",
    qualname: "_find_address_range",
    module: __NAME,
    params: &[(S::addresses, p::Kind::Normal)],
};
pub fn _find_address_range__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&_find_address_range__D, _find_address_range__v, vec![]))
}
pub fn _count_righthand_zero_bits(mut number: Val, mut bits: Val) -> R {
    if p::eq(&number, 0i64)? {
        return Ok(bits.clone());
    }
    return Ok(p::builtins::min2(
        bits.clone(),
        p::call_method(&p::bitand(&p::invert(&number)?, &p::sub(&number, 1i64)?)?, S::bit_length, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _count_righthand_zero_bits__v(a: &mut [Val]) -> R {
    _count_righthand_zero_bits(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _count_righthand_zero_bits__D: p::FnDef = p::FnDef {
    name: "_count_righthand_zero_bits",
    qualname: "_count_righthand_zero_bits",
    module: __NAME,
    params: &[(S::number, p::Kind::Normal), (S::bits, p::Kind::Normal)],
};
pub fn _count_righthand_zero_bits__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&_count_righthand_zero_bits__D, _count_righthand_zero_bits__v, vec![]))
}
pub fn summarize_address_range(mut first: Val, mut last: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut ip = Val::Unbound;
        let mut ip_bits = Val::Unbound;
        let mut first_int = Val::Unbound;
        let mut last_int = Val::Unbound;
        let mut nbits = Val::Unbound;
        let mut net = Val::Unbound;
        if !(p::isinstance(&first, &__g(7)?)? && p::isinstance(&last, &__g(7)?)?) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(6)]))?);
                return Err(e);
            }
        }
        if p::ne(&p::attr(&first, S::version)?, &p::attr(&last, S::version)?)? {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::modulo(&__k(7), &Val::tuple([first.clone(), last.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if p::gt(&first, &last)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(8)]))?);
                return Err(e);
            }
        }
        if p::eq(&p::attr(&first, S::version)?, 4i64)? {
            ip = __g(13)?;
        } else {
            if p::eq(&p::attr(&first, S::version)?, 6i64)? {
                ip = __g(18)?;
            } else {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(9)]))?);
                    return Err(e);
                }
            }
        }
        ip_bits = p::attr(&first, S::_max_prefixlen)?;
        first_int = p::attr(&first, S::_ip)?;
        last_int = p::attr(&last, S::_ip)?;
        'l33_: while p::le(&first_int, &last_int)? {
            nbits = p::builtins::min2(
                _count_righthand_zero_bits(first_int.clone(), ip_bits.clone())?,
                p::sub(
                    &p::call_method(&p::add(&p::sub(&last_int, &first_int)?, 1i64)?, S::bit_length, Args::default())?,
                    1i64,
                )?,
            )?;
            net = p::call(&ip, Args::from([Val::tuple([first_int.clone(), p::sub(&ip_bits, &nbits)?])]))?;
            y__.give(net.clone()).await?;
            p::augment(p::Op::Add, p::shl(1i64, &nbits)?, &mut first_int)?;
            if p::eq(&p::sub(&first_int, 1i64)?, &p::attr(&ip, S::_ALL_ONES)?)? {
                break 'l33_;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn summarize_address_range__v(a: &mut [Val]) -> R {
    summarize_address_range(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static summarize_address_range__D: p::FnDef = p::FnDef {
    name: "summarize_address_range",
    qualname: "summarize_address_range",
    module: __NAME,
    params: &[(S::first, p::Kind::Normal), (S::last, p::Kind::Normal)],
};
pub fn summarize_address_range__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&summarize_address_range__D, summarize_address_range__v, vec![]))
}
pub fn _collapse_addresses_internal(mut addresses: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut to_merge = Val::Unbound;
        let mut subnets = Val::Unbound;
        let mut net = Val::Unbound;
        let mut supernet = Val::Unbound;
        let mut existing = Val::Unbound;
        let mut last = Val::Unbound;
        to_merge = Val::list(p::to_vec(&addresses)?);
        subnets = Val::dict(Default::default());
        'l34_: while p::truthy(&to_merge)? {
            net = p::call_method(&to_merge, S::pop, Args::default())?;
            supernet = p::call_method(&net, S::supernet, Args::default())?;
            existing = p::call_method(&subnets, S::get, Args::from([supernet.clone()]))?;
            if existing.is_none() {
                let t35_ = net.clone();
                p::setitem(&subnets, &supernet, t35_)?;
            } else {
                if p::ne(&existing, &net)? {
                    p::delitem(&subnets, &supernet.clone())?;
                    p::call_method(&to_merge, S::append, Args::from([supernet.clone()]))?;
                }
            }
        }
        last = Val::None;
        let mut it36_ =
            p::iter(&p::builtins::sorted(Args::from([p::call_method(&subnets, S::values, Args::default())?]))?)?;
        'l38_: while let Some(t37_) = it36_.next()? {
            net = t37_;
            if !last.is_none() {
                if p::ge(&p::attr(&last, S::broadcast_address)?, &p::attr(&net, S::broadcast_address)?)? {
                    continue 'l38_;
                }
            }
            y__.give(net.clone()).await?;
            last = net.clone();
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _collapse_addresses_internal__v(a: &mut [Val]) -> R {
    _collapse_addresses_internal(std::mem::take(&mut a[0]))
}
static _collapse_addresses_internal__D: p::FnDef = p::FnDef {
    name: "_collapse_addresses_internal",
    qualname: "_collapse_addresses_internal",
    module: __NAME,
    params: &[(S::addresses, p::Kind::Normal)],
};
pub fn _collapse_addresses_internal__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_collapse_addresses_internal__D, _collapse_addresses_internal__v, vec![]))
}
pub fn collapse_addresses(mut addresses: Val) -> R {
    let mut addrs = Val::Unbound;
    let mut ips = Val::Unbound;
    let mut nets = Val::Unbound;
    let mut ip = Val::Unbound;
    let mut first = Val::Unbound;
    let mut last = Val::Unbound;
    addrs = Val::list(vec![]);
    ips = Val::list(vec![]);
    nets = Val::list(vec![]);
    let mut it39_ = p::iter(&addresses)?;
    'l41_: while let Some(t40_) = it39_.next()? {
        ip = t40_;
        if p::isinstance(&ip, &__g(7)?)? {
            if (p::truthy(&ips)? && p::ne(&p::attr(&p::at(&ips, (-1i64))?, S::_version)?, &p::attr(&ip, S::_version)?)?)
            {
                {
                    let e = p::raised(p::construct(
                        T::TypeError,
                        Args::from([p::modulo(&__k(7), &Val::tuple([ip.clone(), p::at(&ips, (-1i64))?]))?]),
                    )?);
                    return Err(e);
                }
            }
            p::call_method(&ips, S::append, Args::from([ip.clone()]))?;
        } else {
            if p::eq(&p::attr(&ip, S::_prefixlen)?, &p::attr(&ip, S::_max_prefixlen)?)? {
                if (p::truthy(&ips)?
                    && p::ne(&p::attr(&p::at(&ips, (-1i64))?, S::_version)?, &p::attr(&ip, S::_version)?)?)
                {
                    {
                        let e = p::raised(p::construct(
                            T::TypeError,
                            Args::from([p::modulo(&__k(7), &Val::tuple([ip.clone(), p::at(&ips, (-1i64))?]))?]),
                        )?);
                        return Err(e);
                    }
                }
                let r43_: R<()> = 'try42_: {
                    p::t!('try42_, p::call_method(&ips, S::append, Args::from([p::t!('try42_, p::attr(&ip, S::ip))])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r43_ {
                    Ok(()) => {}
                    Err(e44_) => {
                        if e44_.is(T::AttributeError) {
                            p::call_method(&ips, S::append, Args::from([p::attr(&ip, S::network_address)?]))?;
                        } else {
                            return Err(e44_);
                        }
                    }
                }
            } else {
                if (p::truthy(&nets)?
                    && p::ne(&p::attr(&p::at(&nets, (-1i64))?, S::_version)?, &p::attr(&ip, S::_version)?)?)
                {
                    {
                        let e = p::raised(p::construct(
                            T::TypeError,
                            Args::from([p::modulo(&__k(7), &Val::tuple([ip.clone(), p::at(&nets, (-1i64))?]))?]),
                        )?);
                        return Err(e);
                    }
                }
                p::call_method(&nets, S::append, Args::from([ip.clone()]))?;
            }
        }
    }
    ips = p::builtins::sorted(Args::from([p::construct(T::Set, Args::from([ips.clone()]))?]))?;
    if p::truthy(&ips)? {
        let mut it45_ = p::iter(&_find_address_range(ips.clone())?)?;
        'l47_: while let Some(t46_) = it45_.next()? {
            let [t48_, t49_] = p::unpack::<2>(&t46_)?;
            first = t48_;
            last = t49_;
            p::call_method(&addrs, S::extend, Args::from([summarize_address_range(first.clone(), last.clone())?]))?;
        }
    }
    return Ok(_collapse_addresses_internal(p::add(&addrs, &nets)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn collapse_addresses__v(a: &mut [Val]) -> R {
    collapse_addresses(std::mem::take(&mut a[0]))
}
static collapse_addresses__D: p::FnDef = p::FnDef {
    name: "collapse_addresses",
    qualname: "collapse_addresses",
    module: __NAME,
    params: &[(S::addresses, p::Kind::Normal)],
};
pub fn collapse_addresses__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&collapse_addresses__D, collapse_addresses__v, vec![]))
}
pub fn get_mixed_type_key(mut obj: Val) -> R {
    if p::isinstance(&obj, &__g(8)?)? {
        return Ok(p::call_method(&obj, S::_get_networks_key, Args::default())?);
    } else {
        if p::isinstance(&obj, &__g(7)?)? {
            return Ok(p::call_method(&obj, S::_get_address_key, Args::default())?);
        }
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_mixed_type_key__v(a: &mut [Val]) -> R {
    get_mixed_type_key(std::mem::take(&mut a[0]))
}
static get_mixed_type_key__D: p::FnDef = p::FnDef {
    name: "get_mixed_type_key",
    qualname: "get_mixed_type_key",
    module: __NAME,
    params: &[(S::obj, p::Kind::Normal)],
};
pub fn get_mixed_type_key__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&get_mixed_type_key__D, get_mixed_type_key__v, vec![]))
}
pub fn _IPAddressBase_exploded_50(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::_explode_shorthand_ip_string, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase_exploded_50__v(a: &mut [Val]) -> R {
    _IPAddressBase_exploded_50(std::mem::take(&mut a[0]))
}
static _IPAddressBase_exploded_50__D: p::FnDef = p::FnDef {
    name: "exploded",
    qualname: "_IPAddressBase.exploded",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _IPAddressBase_compressed_51(mut self_: Val) -> R {
    return Ok(Val::Str(p::str(&self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase_compressed_51__v(a: &mut [Val]) -> R {
    _IPAddressBase_compressed_51(std::mem::take(&mut a[0]))
}
static _IPAddressBase_compressed_51__D: p::FnDef = p::FnDef {
    name: "compressed",
    qualname: "_IPAddressBase.compressed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _IPAddressBase_reverse_pointer_52(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::_reverse_pointer, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase_reverse_pointer_52__v(a: &mut [Val]) -> R {
    _IPAddressBase_reverse_pointer_52(std::mem::take(&mut a[0]))
}
static _IPAddressBase_reverse_pointer_52__D: p::FnDef = p::FnDef {
    name: "reverse_pointer",
    qualname: "_IPAddressBase.reverse_pointer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _IPAddressBase_version_53(mut self_: Val) -> R {
    let mut msg = Val::Unbound;
    msg = p::modulo(&__k(12), &Val::tuple([Val::Class(p::class_of(&self_))]))?;
    {
        let e = p::raised(p::construct(T::NotImplementedError, Args::from([msg.clone()]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase_version_53__v(a: &mut [Val]) -> R {
    _IPAddressBase_version_53(std::mem::take(&mut a[0]))
}
static _IPAddressBase_version_53__D: p::FnDef = p::FnDef {
    name: "version",
    qualname: "_IPAddressBase.version",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _IPAddressBase__check_int_address_54(mut self_: Val, mut address: Val) -> R {
    let mut msg = Val::Unbound;
    if p::lt(&address, 0i64)? {
        msg = __k(13);
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([p::modulo(&msg, &Val::tuple([address.clone(), p::attr(&self_, S::_version)?]))?]),
            )?);
            return Err(e);
        }
    }
    if p::gt(&address, &p::attr(&self_, S::_ALL_ONES)?)? {
        msg = __k(14);
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([p::modulo(
                    &msg,
                    &Val::tuple([address.clone(), p::attr(&self_, S::_max_prefixlen)?, p::attr(&self_, S::_version)?]),
                )?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__check_int_address_54__v(a: &mut [Val]) -> R {
    _IPAddressBase__check_int_address_54(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__check_int_address_54__D: p::FnDef = p::FnDef {
    name: "_check_int_address",
    qualname: "_IPAddressBase._check_int_address",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn _IPAddressBase__check_packed_address_55(mut self_: Val, mut address: Val, mut expected_len: Val) -> R {
    let mut address_len = Val::Unbound;
    let mut msg = Val::Unbound;
    address_len = Val::Int(p::len(&address)?);
    if p::ne(&address_len, &expected_len)? {
        msg = __k(15);
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([p::modulo(
                    &msg,
                    &Val::tuple([
                        address.clone(),
                        address_len.clone(),
                        expected_len.clone(),
                        p::attr(&self_, S::_version)?,
                    ]),
                )?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__check_packed_address_55__v(a: &mut [Val]) -> R {
    _IPAddressBase__check_packed_address_55(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static _IPAddressBase__check_packed_address_55__D: p::FnDef = p::FnDef {
    name: "_check_packed_address",
    qualname: "_IPAddressBase._check_packed_address",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal), (S::expected_len, p::Kind::Normal)],
};
pub fn _IPAddressBase__ip_int_from_prefix_56(mut cls: Val, mut prefixlen: Val) -> R {
    return Ok(p::bitxor(&p::attr(&cls, S::_ALL_ONES)?, &p::shr(&p::attr(&cls, S::_ALL_ONES)?, &prefixlen)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__ip_int_from_prefix_56__v(a: &mut [Val]) -> R {
    _IPAddressBase__ip_int_from_prefix_56(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__ip_int_from_prefix_56__D: p::FnDef = p::FnDef {
    name: "_ip_int_from_prefix",
    qualname: "_IPAddressBase._ip_int_from_prefix",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::prefixlen, p::Kind::Normal)],
};
pub fn _IPAddressBase__prefix_from_ip_int_57(mut cls: Val, mut ip_int: Val) -> R {
    let mut trailing_zeroes = Val::Unbound;
    let mut prefixlen = Val::Unbound;
    let mut leading_ones = Val::Unbound;
    let mut all_ones = Val::Unbound;
    let mut byteslen = Val::Unbound;
    let mut details = Val::Unbound;
    let mut msg = Val::Unbound;
    trailing_zeroes = _count_righthand_zero_bits(ip_int.clone(), p::attr(&cls, S::_max_prefixlen)?)?;
    prefixlen = p::sub(&p::attr(&cls, S::_max_prefixlen)?, &trailing_zeroes)?;
    leading_ones = p::shr(&ip_int, &trailing_zeroes)?;
    all_ones = p::sub(&p::shl(1i64, &prefixlen)?, 1i64)?;
    if p::ne(&leading_ones, &all_ones)? {
        byteslen = p::floordiv(&p::attr(&cls, S::_max_prefixlen)?, 8i64)?;
        details = p::call_method(&ip_int, S::to_bytes, Args::from([byteslen.clone(), __k(17)]))?;
        msg = __k(18);
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&msg, &details)?]))?);
            return Err(e);
        }
    }
    return Ok(prefixlen.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__prefix_from_ip_int_57__v(a: &mut [Val]) -> R {
    _IPAddressBase__prefix_from_ip_int_57(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__prefix_from_ip_int_57__D: p::FnDef = p::FnDef {
    name: "_prefix_from_ip_int",
    qualname: "_IPAddressBase._prefix_from_ip_int",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_int, p::Kind::Normal)],
};
pub fn _IPAddressBase__report_invalid_netmask_58(mut cls: Val, mut netmask_str: Val) -> R {
    let mut msg = Val::Unbound;
    msg = p::modulo(&__k(19), &netmask_str)?;
    {
        let e = p::raised_from(p::call(&__g(4)?, Args::from([msg.clone()]))?, Val::None);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__report_invalid_netmask_58__v(a: &mut [Val]) -> R {
    _IPAddressBase__report_invalid_netmask_58(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__report_invalid_netmask_58__D: p::FnDef = p::FnDef {
    name: "_report_invalid_netmask",
    qualname: "_IPAddressBase._report_invalid_netmask",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::netmask_str, p::Kind::Normal)],
};
pub fn _IPAddressBase__prefix_from_prefix_string_59(mut cls: Val, mut prefixlen_str: Val) -> R {
    let mut prefixlen = Val::Unbound;
    if !(p::truthy(&p::call_method(&prefixlen_str, S::isascii, Args::default())?)?
        && p::truthy(&p::call_method(&prefixlen_str, S::isdigit, Args::default())?)?)
    {
        p::call_method(&cls, S::_report_invalid_netmask, Args::from([prefixlen_str.clone()]))?;
    }
    let r61_: R<()> = 'try60_: {
        prefixlen = p::t!('try60_, p::builtins::to_int(&prefixlen_str));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r61_ {
        Ok(()) => {}
        Err(e62_) => {
            if e62_.is(T::ValueError) {
                p::call_method(&cls, S::_report_invalid_netmask, Args::from([prefixlen_str.clone()]))?;
            } else {
                return Err(e62_);
            }
        }
    }
    if !({
        let t63_ = 0i64;
        let t64_ = (*p::bound(&prefixlen, "prefixlen")?).clone();
        if !p::le(t63_, &t64_)? { false } else { p::le(&t64_, &p::attr(&cls, S::_max_prefixlen)?)? }
    }) {
        p::call_method(&cls, S::_report_invalid_netmask, Args::from([prefixlen_str.clone()]))?;
    }
    return Ok((*p::bound(&prefixlen, "prefixlen")?).clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__prefix_from_prefix_string_59__v(a: &mut [Val]) -> R {
    _IPAddressBase__prefix_from_prefix_string_59(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__prefix_from_prefix_string_59__D: p::FnDef = p::FnDef {
    name: "_prefix_from_prefix_string",
    qualname: "_IPAddressBase._prefix_from_prefix_string",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::prefixlen_str, p::Kind::Normal)],
};
pub fn _IPAddressBase__prefix_from_ip_string_65(mut cls: Val, mut ip_str: Val) -> R {
    let mut ip_int = Val::Unbound;
    let r67_: R<()> = 'try66_: {
        ip_int = p::t!('try66_, p::call_method(&cls, S::_ip_int_from_string, Args::from([ip_str.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r67_ {
        Ok(()) => {}
        Err(e68_) => {
            if e68_.matches(&__g(3)?)? {
                p::call_method(&cls, S::_report_invalid_netmask, Args::from([ip_str.clone()]))?;
            } else {
                return Err(e68_);
            }
        }
    }
    let r70_: R<()> = 'try69_: {
        return Ok(
            p::t!('try69_, p::call_method(&cls, S::_prefix_from_ip_int, Args::from([(*p::t!('try69_, p::bound(&ip_int, "ip_int"))).clone()]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r70_ {
        Ok(()) => {}
        Err(e71_) => {
            if e71_.is(T::ValueError) {
            } else {
                return Err(e71_);
            }
        }
    }
    ip_int = p::inplace(p::Op::Xor, &(*p::bound(&ip_int, "ip_int")?), &p::attr(&cls, S::_ALL_ONES)?)?;
    let r73_: R<()> = 'try72_: {
        return Ok(p::t!('try72_, p::call_method(&cls, S::_prefix_from_ip_int, Args::from([ip_int.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r73_ {
        Ok(()) => {}
        Err(e74_) => {
            if e74_.is(T::ValueError) {
                p::call_method(&cls, S::_report_invalid_netmask, Args::from([ip_str.clone()]))?;
            } else {
                return Err(e74_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__prefix_from_ip_string_65__v(a: &mut [Val]) -> R {
    _IPAddressBase__prefix_from_ip_string_65(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__prefix_from_ip_string_65__D: p::FnDef = p::FnDef {
    name: "_prefix_from_ip_string",
    qualname: "_IPAddressBase._prefix_from_ip_string",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_str, p::Kind::Normal)],
};
pub fn _IPAddressBase__split_addr_prefix_75(mut cls: Val, mut address: Val) -> R {
    if (p::is_a(&address, T::Bytes) || p::is_a(&address, T::Int)) {
        return Ok(Val::tuple([address.clone(), p::attr(&cls, S::_max_prefixlen)?]));
    }
    if !p::is_a(&address, T::Tuple) {
        address = _split_optional_netmask(address.clone())?;
    }
    if p::gt(p::len(&address)?, 1i64)? {
        return Ok(address.clone());
    }
    return Ok(Val::tuple([p::at(&address, 0i64)?, p::attr(&cls, S::_max_prefixlen)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase__split_addr_prefix_75__v(a: &mut [Val]) -> R {
    _IPAddressBase__split_addr_prefix_75(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _IPAddressBase__split_addr_prefix_75__D: p::FnDef = p::FnDef {
    name: "_split_addr_prefix",
    qualname: "_IPAddressBase._split_addr_prefix",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn _IPAddressBase___reduce___76(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, Val::tuple([Val::Str(p::str(&self_)?)])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _IPAddressBase___reduce___76__v(a: &mut [Val]) -> R {
    _IPAddressBase___reduce___76(std::mem::take(&mut a[0]))
}
static _IPAddressBase___reduce___76__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "_IPAddressBase.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___int___77(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_ip)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___int___77__v(a: &mut [Val]) -> R {
    _BaseAddress___int___77(std::mem::take(&mut a[0]))
}
static _BaseAddress___int___77__D: p::FnDef = p::FnDef {
    name: "__int__",
    qualname: "_BaseAddress.__int__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___eq___78(mut self_: Val, mut other: Val) -> R {
    let r80_: R<()> = 'try79_: {
        return Ok({
            let t82_ = p::t!('try79_, p::eq_v(&p::t!('try79_, p::attr(&self_, S::_ip)), &p::t!('try79_, p::attr(&other, S::_ip))));
            if p::t!('try79_, p::truthy(&t82_)) {
                p::t!('try79_, p::eq_v(&p::t!('try79_, p::attr(&self_, S::_version)), &p::t!('try79_, p::attr(&other, S::_version))))
            } else {
                t82_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r80_ {
        Ok(()) => {}
        Err(e81_) => {
            if e81_.is(T::AttributeError) {
                return Ok(Val::NotImplemented);
            } else {
                return Err(e81_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___eq___78__v(a: &mut [Val]) -> R {
    _BaseAddress___eq___78(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseAddress___eq___78__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "_BaseAddress.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseAddress___lt___83(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(7)?)? {
        return Ok(Val::NotImplemented);
    }
    if p::ne(&p::attr(&self_, S::_version)?, &p::attr(&other, S::_version)?)? {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(7), &Val::tuple([self_.clone(), other.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::ne(&p::attr(&self_, S::_ip)?, &p::attr(&other, S::_ip)?)? {
        return Ok(p::lt_v(&p::attr(&self_, S::_ip)?, &p::attr(&other, S::_ip)?)?);
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___lt___83__v(a: &mut [Val]) -> R {
    _BaseAddress___lt___83(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseAddress___lt___83__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "_BaseAddress.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseAddress___add___84(mut self_: Val, mut other: Val) -> R {
    if !p::is_a(&other, T::Int) {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::call_method(&self_, S::__class__, Args::from([p::add(&p::builtins::to_int(&self_)?, &other)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___add___84__v(a: &mut [Val]) -> R {
    _BaseAddress___add___84(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseAddress___add___84__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "_BaseAddress.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseAddress___sub___85(mut self_: Val, mut other: Val) -> R {
    if !p::is_a(&other, T::Int) {
        return Ok(Val::NotImplemented);
    }
    return Ok(p::call_method(&self_, S::__class__, Args::from([p::sub(&p::builtins::to_int(&self_)?, &other)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___sub___85__v(a: &mut [Val]) -> R {
    _BaseAddress___sub___85(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseAddress___sub___85__D: p::FnDef = p::FnDef {
    name: "__sub__",
    qualname: "_BaseAddress.__sub__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseAddress___repr___86(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(20),
        &Val::tuple([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, Val::Str(p::str(&self_)?)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___repr___86__v(a: &mut [Val]) -> R {
    _BaseAddress___repr___86(std::mem::take(&mut a[0]))
}
static _BaseAddress___repr___86__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "_BaseAddress.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___str___87(mut self_: Val) -> R {
    return Ok(Val::Str(p::str(&p::call_method(
        &self_,
        S::_string_from_ip_int,
        Args::from([p::attr(&self_, S::_ip)?]),
    )?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___str___87__v(a: &mut [Val]) -> R {
    _BaseAddress___str___87(std::mem::take(&mut a[0]))
}
static _BaseAddress___str___87__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "_BaseAddress.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___hash___88(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&p::call(
        &__k(21),
        Args::from([p::builtins::to_int(&p::attr(&self_, S::_ip)?)?]),
    )?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___hash___88__v(a: &mut [Val]) -> R {
    _BaseAddress___hash___88(std::mem::take(&mut a[0]))
}
static _BaseAddress___hash___88__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "_BaseAddress.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress__get_address_key_89(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::_version)?, self_.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress__get_address_key_89__v(a: &mut [Val]) -> R {
    _BaseAddress__get_address_key_89(std::mem::take(&mut a[0]))
}
static _BaseAddress__get_address_key_89__D: p::FnDef = p::FnDef {
    name: "_get_address_key",
    qualname: "_BaseAddress._get_address_key",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___reduce___90(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, Val::tuple([p::attr(&self_, S::_ip)?])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___reduce___90__v(a: &mut [Val]) -> R {
    _BaseAddress___reduce___90(std::mem::take(&mut a[0]))
}
static _BaseAddress___reduce___90__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "_BaseAddress.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseAddress___format___91(mut self_: Val, mut fmt: Val) -> R {
    let mut m = Val::Unbound;
    let mut alternate = Val::Unbound;
    let mut grouping = Val::Unbound;
    let mut fmt_base = Val::Unbound;
    let mut padlen = Val::Unbound;
    if (!p::truthy(&fmt)? || p::eq_str(&p::at(&fmt, (-1i64))?, "s")?) {
        return Ok(p::call(&__k(22), Args::from([Val::Str(p::str(&self_)?), fmt.clone()]))?);
    }
    if __g(6)?.is_none() {
        __set(6, p::re::compile(Args::from([__k(23)]))?);
    }
    m = p::call_method(&__g(6)?, S::fullmatch, Args::from([fmt.clone()]))?;
    if !p::truthy(&m)? {
        return Ok(p::super_call(&__g(7)?, &self_, S::__format__, Args::from([fmt.clone()]))?);
    }
    let t92_ = p::call_method(&m, S::groups, Args::default())?;
    let [t93_, t94_, t95_] = p::unpack::<3>(&t92_)?;
    alternate = t93_;
    grouping = t94_;
    fmt_base = t95_;
    if p::eq_str(&fmt_base, "n")? {
        if p::eq(&p::attr(&self_, S::_version)?, 4i64)? {
            fmt_base = __k(24);
        } else {
            fmt_base = __k(25);
        }
    }
    if p::eq_str(&fmt_base, "b")? {
        padlen = p::attr(&self_, S::_max_prefixlen)?;
    } else {
        padlen = p::floordiv(&p::attr(&self_, S::_max_prefixlen)?, 4i64)?;
    }
    if p::truthy(&grouping)? {
        p::augment(p::Op::Add, p::sub(&p::floordiv(&padlen, 4i64)?, 1i64)?, &mut padlen)?;
    }
    if p::truthy(&alternate)? {
        p::augment(p::Op::Add, Val::Int(2i64), &mut padlen)?;
    }
    return Ok(p::call(
        &__k(22),
        Args::from([p::builtins::to_int(&self_)?, {
            let mut s96_ = String::new();
            p::piece(&mut s96_, &alternate, ' ', "")?;
            s96_.push_str("0");
            p::piece(&mut s96_, &padlen, ' ', "")?;
            p::piece(&mut s96_, &grouping, ' ', "")?;
            p::piece(&mut s96_, &fmt_base, ' ', "")?;
            Val::str(s96_)
        }]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseAddress___format___91__v(a: &mut [Val]) -> R {
    _BaseAddress___format___91(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseAddress___format___91__D: p::FnDef = p::FnDef {
    name: "__format__",
    qualname: "_BaseAddress.__format__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fmt, p::Kind::Normal)],
};
pub fn _BaseNetwork___repr___97(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(20),
        &Val::tuple([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, Val::Str(p::str(&self_)?)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___repr___97__v(a: &mut [Val]) -> R {
    _BaseNetwork___repr___97(std::mem::take(&mut a[0]))
}
static _BaseNetwork___repr___97__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "_BaseNetwork.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork___str___98(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(27),
        &Val::tuple([p::attr(&self_, S::network_address)?, p::attr(&self_, S::prefixlen)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___str___98__v(a: &mut [Val]) -> R {
    _BaseNetwork___str___98(std::mem::take(&mut a[0]))
}
static _BaseNetwork___str___98__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "_BaseNetwork.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_hosts_99(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut network = Val::Unbound;
        let mut broadcast = Val::Unbound;
        let mut x = Val::Unbound;
        network = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
        broadcast = p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?;
        let mut it100_ = p::range_iter(&[p::add(&network, 1i64)?, broadcast.clone()])?;
        'l102_: while let Some(t101_) = it100_.next()? {
            x = t101_;
            y__.give(p::call_method(&self_, S::_address_class, Args::from([x.clone()]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _BaseNetwork_hosts_99__v(a: &mut [Val]) -> R {
    _BaseNetwork_hosts_99(std::mem::take(&mut a[0]))
}
static _BaseNetwork_hosts_99__D: p::FnDef =
    p::FnDef { name: "hosts", qualname: "_BaseNetwork.hosts", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _BaseNetwork___iter___103(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut network = Val::Unbound;
        let mut broadcast = Val::Unbound;
        let mut x = Val::Unbound;
        network = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
        broadcast = p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?;
        let mut it104_ = p::range_iter(&[network.clone(), p::add(&broadcast, 1i64)?])?;
        'l106_: while let Some(t105_) = it104_.next()? {
            x = t105_;
            y__.give(p::call_method(&self_, S::_address_class, Args::from([x.clone()]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _BaseNetwork___iter___103__v(a: &mut [Val]) -> R {
    _BaseNetwork___iter___103(std::mem::take(&mut a[0]))
}
static _BaseNetwork___iter___103__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "_BaseNetwork.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork___getitem___107(mut self_: Val, mut n: Val) -> R {
    let mut network = Val::Unbound;
    let mut broadcast = Val::Unbound;
    network = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
    broadcast = p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?;
    if p::ge(&n, 0i64)? {
        if p::gt(&p::add(&network, &n)?, &broadcast)? {
            {
                let e = p::raised(p::construct(T::IndexError, Args::from([__k(28)]))?);
                return Err(e);
            }
        }
        return Ok(p::call_method(&self_, S::_address_class, Args::from([p::add(&network, &n)?]))?);
    } else {
        p::augment(p::Op::Add, Val::Int(1i64), &mut n)?;
        if p::lt(&p::add(&broadcast, &n)?, &network)? {
            {
                let e = p::raised(p::construct(T::IndexError, Args::from([__k(28)]))?);
                return Err(e);
            }
        }
        return Ok(p::call_method(&self_, S::_address_class, Args::from([p::add(&broadcast, &n)?]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___getitem___107__v(a: &mut [Val]) -> R {
    _BaseNetwork___getitem___107(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork___getitem___107__D: p::FnDef = p::FnDef {
    name: "__getitem__",
    qualname: "_BaseNetwork.__getitem__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn _BaseNetwork___lt___108(mut self_: Val, mut other: Val) -> R {
    if !p::isinstance(&other, &__g(8)?)? {
        return Ok(Val::NotImplemented);
    }
    if p::ne(&p::attr(&self_, S::_version)?, &p::attr(&other, S::_version)?)? {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(7), &Val::tuple([self_.clone(), other.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::ne(&p::attr(&self_, S::network_address)?, &p::attr(&other, S::network_address)?)? {
        return Ok(p::lt_v(&p::attr(&self_, S::network_address)?, &p::attr(&other, S::network_address)?)?);
    }
    if p::ne(&p::attr(&self_, S::netmask)?, &p::attr(&other, S::netmask)?)? {
        return Ok(p::lt_v(&p::attr(&self_, S::netmask)?, &p::attr(&other, S::netmask)?)?);
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___lt___108__v(a: &mut [Val]) -> R {
    _BaseNetwork___lt___108(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork___lt___108__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "_BaseNetwork.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork___eq___109(mut self_: Val, mut other: Val) -> R {
    let r111_: R<()> = 'try110_: {
        return Ok({
            let t114_ = p::t!('try110_, p::eq_v(&p::t!('try110_, p::attr(&self_, S::_version)), &p::t!('try110_, p::attr(&other, S::_version))));
            if p::t!('try110_, p::truthy(&t114_)) {
                {
                    let t113_ = p::t!('try110_, p::eq_v(&p::t!('try110_, p::attr(&self_, S::network_address)), &p::t!('try110_, p::attr(&other, S::network_address))));
                    if p::t!('try110_, p::truthy(&t113_)) {
                        p::t!('try110_, p::eq_v(&p::t!('try110_, p::builtins::to_int(&p::t!('try110_, p::attr(&self_, S::netmask)))), &p::t!('try110_, p::builtins::to_int(&p::t!('try110_, p::attr(&other, S::netmask))))))
                    } else {
                        t113_
                    }
                }
            } else {
                t114_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r111_ {
        Ok(()) => {}
        Err(e112_) => {
            if e112_.is(T::AttributeError) {
                return Ok(Val::NotImplemented);
            } else {
                return Err(e112_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___eq___109__v(a: &mut [Val]) -> R {
    _BaseNetwork___eq___109(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork___eq___109__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "_BaseNetwork.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork___hash___115(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&Val::tuple([
        p::builtins::to_int(&p::attr(&self_, S::network_address)?)?,
        p::builtins::to_int(&p::attr(&self_, S::netmask)?)?,
    ]))?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___hash___115__v(a: &mut [Val]) -> R {
    _BaseNetwork___hash___115(std::mem::take(&mut a[0]))
}
static _BaseNetwork___hash___115__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "_BaseNetwork.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork___contains___116(mut self_: Val, mut other: Val) -> R {
    if p::ne(&p::attr(&self_, S::_version)?, &p::attr(&other, S::_version)?)? {
        return Ok(Val::Bool(false));
    }
    if p::isinstance(&other, &__g(8)?)? {
        return Ok(Val::Bool(false));
    } else {
        return Ok(p::eq_v(
            &p::bitand(&p::attr(&other, S::_ip)?, &p::attr(&p::attr(&self_, S::netmask)?, S::_ip)?)?,
            &p::attr(&p::attr(&self_, S::network_address)?, S::_ip)?,
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork___contains___116__v(a: &mut [Val]) -> R {
    _BaseNetwork___contains___116(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork___contains___116__D: p::FnDef = p::FnDef {
    name: "__contains__",
    qualname: "_BaseNetwork.__contains__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork_overlaps_117(mut self_: Val, mut other: Val) -> R {
    return Ok(Val::Bool(
        (p::contains(&other, &p::attr(&self_, S::network_address)?)?
            || (p::contains(&other, &p::attr(&self_, S::broadcast_address)?)?
                || (p::contains(&self_, &p::attr(&other, S::network_address)?)?
                    || p::contains(&self_, &p::attr(&other, S::broadcast_address)?)?))),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_overlaps_117__v(a: &mut [Val]) -> R {
    _BaseNetwork_overlaps_117(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork_overlaps_117__D: p::FnDef = p::FnDef {
    name: "overlaps",
    qualname: "_BaseNetwork.overlaps",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork_broadcast_address_118(mut self_: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_address_class,
        Args::from([p::bitor(
            &p::builtins::to_int(&p::attr(&self_, S::network_address)?)?,
            &p::builtins::to_int(&p::attr(&self_, S::hostmask)?)?,
        )?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_broadcast_address_118__v(a: &mut [Val]) -> R {
    _BaseNetwork_broadcast_address_118(std::mem::take(&mut a[0]))
}
static _BaseNetwork_broadcast_address_118__D: p::FnDef = p::FnDef {
    name: "broadcast_address",
    qualname: "_BaseNetwork.broadcast_address",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_hostmask_119(mut self_: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_address_class,
        Args::from([p::bitxor(&p::builtins::to_int(&p::attr(&self_, S::netmask)?)?, &p::attr(&self_, S::_ALL_ONES)?)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_hostmask_119__v(a: &mut [Val]) -> R {
    _BaseNetwork_hostmask_119(std::mem::take(&mut a[0]))
}
static _BaseNetwork_hostmask_119__D: p::FnDef = p::FnDef {
    name: "hostmask",
    qualname: "_BaseNetwork.hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_with_prefixlen_120(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(27),
        &Val::tuple([p::attr(&self_, S::network_address)?, p::attr(&self_, S::_prefixlen)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_with_prefixlen_120__v(a: &mut [Val]) -> R {
    _BaseNetwork_with_prefixlen_120(std::mem::take(&mut a[0]))
}
static _BaseNetwork_with_prefixlen_120__D: p::FnDef = p::FnDef {
    name: "with_prefixlen",
    qualname: "_BaseNetwork.with_prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_with_netmask_121(mut self_: Val) -> R {
    return Ok(p::modulo(&__k(30), &Val::tuple([p::attr(&self_, S::network_address)?, p::attr(&self_, S::netmask)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_with_netmask_121__v(a: &mut [Val]) -> R {
    _BaseNetwork_with_netmask_121(std::mem::take(&mut a[0]))
}
static _BaseNetwork_with_netmask_121__D: p::FnDef = p::FnDef {
    name: "with_netmask",
    qualname: "_BaseNetwork.with_netmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_with_hostmask_122(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([p::attr(&self_, S::network_address)?, p::attr(&self_, S::hostmask)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_with_hostmask_122__v(a: &mut [Val]) -> R {
    _BaseNetwork_with_hostmask_122(std::mem::take(&mut a[0]))
}
static _BaseNetwork_with_hostmask_122__D: p::FnDef = p::FnDef {
    name: "with_hostmask",
    qualname: "_BaseNetwork.with_hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_num_addresses_123(mut self_: Val) -> R {
    return Ok(p::add(
        &p::sub(
            &p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?,
            &p::builtins::to_int(&p::attr(&self_, S::network_address)?)?,
        )?,
        1i64,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_num_addresses_123__v(a: &mut [Val]) -> R {
    _BaseNetwork_num_addresses_123(std::mem::take(&mut a[0]))
}
static _BaseNetwork_num_addresses_123__D: p::FnDef = p::FnDef {
    name: "num_addresses",
    qualname: "_BaseNetwork.num_addresses",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork__address_class_124(mut self_: Val) -> R {
    let mut msg = Val::Unbound;
    msg = p::modulo(&__k(31), &Val::tuple([Val::Class(p::class_of(&self_))]))?;
    {
        let e = p::raised(p::construct(T::NotImplementedError, Args::from([msg.clone()]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork__address_class_124__v(a: &mut [Val]) -> R {
    _BaseNetwork__address_class_124(std::mem::take(&mut a[0]))
}
static _BaseNetwork__address_class_124__D: p::FnDef = p::FnDef {
    name: "_address_class",
    qualname: "_BaseNetwork._address_class",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_prefixlen_125(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_prefixlen)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_prefixlen_125__v(a: &mut [Val]) -> R {
    _BaseNetwork_prefixlen_125(std::mem::take(&mut a[0]))
}
static _BaseNetwork_prefixlen_125__D: p::FnDef = p::FnDef {
    name: "prefixlen",
    qualname: "_BaseNetwork.prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_address_exclude_126(mut self_: Val, mut other: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut s1 = Val::Unbound;
        let mut s2 = Val::Unbound;
        if !p::eq(&p::attr(&self_, S::_version)?, &p::attr(&other, S::_version)?)? {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::modulo(&__k(7), &Val::tuple([self_.clone(), other.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if !p::isinstance(&other, &__g(8)?)? {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(32), &other)?]))?);
                return Err(e);
            }
        }
        if !p::truthy(&p::call_method(&other, S::subnet_of, Args::from([self_.clone()]))?)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::modulo(&__k(33), &Val::tuple([other.clone(), self_.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if p::eq(&other, &self_)? {
            return Ok(Val::None);
        }
        other = p::call_method(
            &other,
            S::__class__,
            Args::from([p::modulo(
                &__k(30),
                &Val::tuple([p::attr(&other, S::network_address)?, p::attr(&other, S::prefixlen)?]),
            )?]),
        )?;
        let t127_ = p::call_method(&self_, S::subnets, Args::default())?;
        let [t128_, t129_] = p::unpack::<2>(&t127_)?;
        s1 = t128_;
        s2 = t129_;
        'l130_: while (p::ne(&s1, &other)? && p::ne(&s2, &other)?) {
            if p::truthy(&p::call_method(&other, S::subnet_of, Args::from([s1.clone()]))?)? {
                y__.give(s2.clone()).await?;
                let t131_ = p::call_method(&s1, S::subnets, Args::default())?;
                let [t132_, t133_] = p::unpack::<2>(&t131_)?;
                s1 = t132_;
                s2 = t133_;
            } else {
                if p::truthy(&p::call_method(&other, S::subnet_of, Args::from([s2.clone()]))?)? {
                    y__.give(s1.clone()).await?;
                    let t134_ = p::call_method(&s2, S::subnets, Args::default())?;
                    let [t135_, t136_] = p::unpack::<2>(&t134_)?;
                    s1 = t135_;
                    s2 = t136_;
                } else {
                    {
                        let e = p::raised(p::construct(
                            T::AssertionError,
                            Args::from([p::modulo(&__k(34), &Val::tuple([s1.clone(), s2.clone(), other.clone()]))?]),
                        )?);
                        return Err(e);
                    }
                }
            }
        }
        if p::eq(&s1, &other)? {
            y__.give(s2.clone()).await?;
        } else {
            if p::eq(&s2, &other)? {
                y__.give(s1.clone()).await?;
            } else {
                {
                    let e = p::raised(p::construct(
                        T::AssertionError,
                        Args::from([p::modulo(&__k(34), &Val::tuple([s1.clone(), s2.clone(), other.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _BaseNetwork_address_exclude_126__v(a: &mut [Val]) -> R {
    _BaseNetwork_address_exclude_126(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork_address_exclude_126__D: p::FnDef = p::FnDef {
    name: "address_exclude",
    qualname: "_BaseNetwork.address_exclude",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork_compare_networks_137(mut self_: Val, mut other: Val) -> R {
    if p::ne(&p::attr(&self_, S::_version)?, &p::attr(&other, S::_version)?)? {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(35), &Val::tuple([self_.clone(), other.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    if p::lt(&p::attr(&self_, S::network_address)?, &p::attr(&other, S::network_address)?)? {
        return Ok(Val::Int((-1i64)));
    }
    if p::gt(&p::attr(&self_, S::network_address)?, &p::attr(&other, S::network_address)?)? {
        return Ok(Val::Int(1i64));
    }
    if p::lt(&p::attr(&self_, S::netmask)?, &p::attr(&other, S::netmask)?)? {
        return Ok(Val::Int((-1i64)));
    }
    if p::gt(&p::attr(&self_, S::netmask)?, &p::attr(&other, S::netmask)?)? {
        return Ok(Val::Int(1i64));
    }
    return Ok(Val::Int(0i64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_compare_networks_137__v(a: &mut [Val]) -> R {
    _BaseNetwork_compare_networks_137(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork_compare_networks_137__D: p::FnDef = p::FnDef {
    name: "compare_networks",
    qualname: "_BaseNetwork.compare_networks",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork__get_networks_key_138(mut self_: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::_version)?,
        p::attr(&self_, S::network_address)?,
        p::attr(&self_, S::netmask)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork__get_networks_key_138__v(a: &mut [Val]) -> R {
    _BaseNetwork__get_networks_key_138(std::mem::take(&mut a[0]))
}
static _BaseNetwork__get_networks_key_138__D: p::FnDef = p::FnDef {
    name: "_get_networks_key",
    qualname: "_BaseNetwork._get_networks_key",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_subnets_139(mut self_: Val, mut prefixlen_diff: Val, mut new_prefix: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut new_prefixlen = Val::Unbound;
        let mut start = Val::Unbound;
        let mut end = Val::Unbound;
        let mut step = Val::Unbound;
        let mut new_addr = Val::Unbound;
        let mut current = Val::Unbound;
        if p::eq(&p::attr(&self_, S::_prefixlen)?, &p::attr(&self_, S::_max_prefixlen)?)? {
            y__.give(self_.clone()).await?;
            return Ok(Val::None);
        }
        if !new_prefix.is_none() {
            if p::lt(&new_prefix, &p::attr(&self_, S::_prefixlen)?)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(36)]))?);
                    return Err(e);
                }
            }
            if p::ne(&prefixlen_diff, 1i64)? {
                {
                    let e = p::raised(p::construct(T::ValueError, Args::from([__k(37)]))?);
                    return Err(e);
                }
            }
            prefixlen_diff = p::sub(&new_prefix, &p::attr(&self_, S::_prefixlen)?)?;
        }
        if p::lt(&prefixlen_diff, 0i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(38)]))?);
                return Err(e);
            }
        }
        new_prefixlen = p::add(&p::attr(&self_, S::_prefixlen)?, &prefixlen_diff)?;
        if p::gt(&new_prefixlen, &p::attr(&self_, S::_max_prefixlen)?)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::modulo(&__k(39), &Val::tuple([new_prefixlen.clone(), self_.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        start = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
        end = p::add(&p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?, 1i64)?;
        step = p::shr(&p::add(&p::builtins::to_int(&p::attr(&self_, S::hostmask)?)?, 1i64)?, &prefixlen_diff)?;
        let mut it140_ = p::range_iter(&[start.clone(), end.clone(), step.clone()])?;
        'l142_: while let Some(t141_) = it140_.next()? {
            new_addr = t141_;
            current = p::call_method(
                &self_,
                S::__class__,
                Args::from([Val::tuple([new_addr.clone(), new_prefixlen.clone()])]),
            )?;
            y__.give(current.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _BaseNetwork_subnets_139__v(a: &mut [Val]) -> R {
    _BaseNetwork_subnets_139(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _BaseNetwork_subnets_139__D: p::FnDef = p::FnDef {
    name: "subnets",
    qualname: "_BaseNetwork.subnets",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefixlen_diff, p::Kind::Normal), (S::new_prefix, p::Kind::Normal)],
};
pub fn _BaseNetwork_supernet_143(mut self_: Val, mut prefixlen_diff: Val, mut new_prefix: Val) -> R {
    let mut new_prefixlen = Val::Unbound;
    if p::eq(&p::attr(&self_, S::_prefixlen)?, 0i64)? {
        return Ok(self_.clone());
    }
    if !new_prefix.is_none() {
        if p::gt(&new_prefix, &p::attr(&self_, S::_prefixlen)?)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(40)]))?);
                return Err(e);
            }
        }
        if p::ne(&prefixlen_diff, 1i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(37)]))?);
                return Err(e);
            }
        }
        prefixlen_diff = p::sub(&p::attr(&self_, S::_prefixlen)?, &new_prefix)?;
    }
    new_prefixlen = p::sub(&p::attr(&self_, S::prefixlen)?, &prefixlen_diff)?;
    if p::lt(&new_prefixlen, 0i64)? {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(
                    &__k(41),
                    &Val::tuple([p::attr(&self_, S::prefixlen)?, prefixlen_diff.clone()]),
                )?]),
            )?);
            return Err(e);
        }
    }
    return Ok(p::call_method(
        &self_,
        S::__class__,
        Args::from([Val::tuple([
            p::bitand(
                &p::builtins::to_int(&p::attr(&self_, S::network_address)?)?,
                &p::shl(&p::builtins::to_int(&p::attr(&self_, S::netmask)?)?, &prefixlen_diff)?,
            )?,
            new_prefixlen.clone(),
        ])]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_supernet_143__v(a: &mut [Val]) -> R {
    _BaseNetwork_supernet_143(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _BaseNetwork_supernet_143__D: p::FnDef = p::FnDef {
    name: "supernet",
    qualname: "_BaseNetwork.supernet",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::prefixlen_diff, p::Kind::Normal), (S::new_prefix, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_multicast_144(mut self_: Val) -> R {
    return Ok({
        let t145_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_multicast)?;
        if p::truthy(&t145_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_multicast)? } else { t145_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_multicast_144__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_multicast_144(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_multicast_144__D: p::FnDef = p::FnDef {
    name: "is_multicast",
    qualname: "_BaseNetwork.is_multicast",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork__is_subnet_of_146(mut a: Val, mut b: Val) -> R {
    let r148_: R<()> = 'try147_: {
        if p::t!('try147_, p::ne(&p::t!('try147_, p::attr(&a, S::_version)), &p::t!('try147_, p::attr(&b, S::_version))))
        {
            {
                let e = p::raised(
                    p::t!('try147_, p::construct(T::TypeError, Args::from([{ let mut s150_ = String::new(); p::t!('try147_, p::piece(&mut s150_, &a, ' ', "")); s150_.push_str(" and "); p::t!('try147_, p::piece(&mut s150_, &b, ' ', "")); s150_.push_str(" are not of the same version"); Val::str(s150_) }]))),
                );
                break 'try147_ Err(e);
            }
        }
        return Ok({
            let t151_ = p::t!('try147_, p::le_v(&p::t!('try147_, p::attr(&b, S::network_address)), &p::t!('try147_, p::attr(&a, S::network_address))));
            if p::t!('try147_, p::truthy(&t151_)) {
                p::t!('try147_, p::ge_v(&p::t!('try147_, p::attr(&b, S::broadcast_address)), &p::t!('try147_, p::attr(&a, S::broadcast_address))))
            } else {
                t151_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r148_ {
        Ok(()) => {}
        Err(e149_) => {
            if e149_.is(T::AttributeError) {
                {
                    let e = p::raised(p::construct(
                        T::TypeError,
                        Args::from([{
                            let mut s152_ = String::new();
                            s152_.push_str("Unable to test subnet containment between ");
                            p::piece(&mut s152_, &a, ' ', "")?;
                            s152_.push_str(" and ");
                            p::piece(&mut s152_, &b, ' ', "")?;
                            Val::str(s152_)
                        }]),
                    )?)
                    .during(&e149_);
                    return Err(e);
                }
            } else {
                return Err(e149_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork__is_subnet_of_146__v(a: &mut [Val]) -> R {
    _BaseNetwork__is_subnet_of_146(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork__is_subnet_of_146__D: p::FnDef = p::FnDef {
    name: "_is_subnet_of",
    qualname: "_BaseNetwork._is_subnet_of",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn _BaseNetwork_subnet_of_153(mut self_: Val, mut other: Val) -> R {
    return Ok(p::call_method(&self_, S::_is_subnet_of, Args::from([self_.clone(), other.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_subnet_of_153__v(a: &mut [Val]) -> R {
    _BaseNetwork_subnet_of_153(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork_subnet_of_153__D: p::FnDef = p::FnDef {
    name: "subnet_of",
    qualname: "_BaseNetwork.subnet_of",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork_supernet_of_154(mut self_: Val, mut other: Val) -> R {
    return Ok(p::call_method(&self_, S::_is_subnet_of, Args::from([other.clone(), self_.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_supernet_of_154__v(a: &mut [Val]) -> R {
    _BaseNetwork_supernet_of_154(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseNetwork_supernet_of_154__D: p::FnDef = p::FnDef {
    name: "supernet_of",
    qualname: "_BaseNetwork.supernet_of",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_reserved_155(mut self_: Val) -> R {
    return Ok({
        let t156_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_reserved)?;
        if p::truthy(&t156_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_reserved)? } else { t156_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_reserved_155__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_reserved_155(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_reserved_155__D: p::FnDef = p::FnDef {
    name: "is_reserved",
    qualname: "_BaseNetwork.is_reserved",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_link_local_157(mut self_: Val) -> R {
    return Ok({
        let t158_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_link_local)?;
        if p::truthy(&t158_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_link_local)? } else { t158_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_link_local_157__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_link_local_157(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_link_local_157__D: p::FnDef = p::FnDef {
    name: "is_link_local",
    qualname: "_BaseNetwork.is_link_local",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_private_159(mut self_: Val) -> R {
    return Ok(Val::Bool(
        ('any161_: {
            let mut it162_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks)?)?;
            while let Some(t163_) = it162_.next()? {
                let mut priv_network = Val::Unbound;
                priv_network = t163_;
                if (p::contains(&priv_network, &p::attr(&self_, S::network_address)?)?
                    && p::contains(&priv_network, &p::attr(&self_, S::broadcast_address)?)?)
                {
                    break 'any161_ true;
                }
            }
            false
        } && 'any165_: {
            let mut it166_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks_exceptions)?)?;
            while let Some(t167_) = it166_.next()? {
                let mut network = Val::Unbound;
                network = t167_;
                if !(!p::contains(&network, &p::attr(&self_, S::network_address)?)?
                    && !p::contains(&network, &p::attr(&self_, S::broadcast_address)?)?)
                {
                    break 'any165_ false;
                }
            }
            true
        }),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_private_159__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_private_159(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_private_159__D: p::FnDef = p::FnDef {
    name: "is_private",
    qualname: "_BaseNetwork.is_private",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_global_168(mut self_: Val) -> R {
    return Ok(Val::Bool(!p::truthy(&p::attr(&self_, S::is_private)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_global_168__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_global_168(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_global_168__D: p::FnDef = p::FnDef {
    name: "is_global",
    qualname: "_BaseNetwork.is_global",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_unspecified_169(mut self_: Val) -> R {
    return Ok({
        let t170_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_unspecified)?;
        if p::truthy(&t170_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_unspecified)? } else { t170_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_unspecified_169__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_unspecified_169(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_unspecified_169__D: p::FnDef = p::FnDef {
    name: "is_unspecified",
    qualname: "_BaseNetwork.is_unspecified",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseNetwork_is_loopback_171(mut self_: Val) -> R {
    return Ok({
        let t172_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_loopback)?;
        if p::truthy(&t172_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_loopback)? } else { t172_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseNetwork_is_loopback_171__v(a: &mut [Val]) -> R {
    _BaseNetwork_is_loopback_171(std::mem::take(&mut a[0]))
}
static _BaseNetwork_is_loopback_171__D: p::FnDef = p::FnDef {
    name: "is_loopback",
    qualname: "_BaseNetwork.is_loopback",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV4__explode_shorthand_ip_string_174(mut self_: Val) -> R {
    return Ok(Val::Str(p::str(&self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__explode_shorthand_ip_string_174__v(a: &mut [Val]) -> R {
    _BaseV4__explode_shorthand_ip_string_174(std::mem::take(&mut a[0]))
}
static _BaseV4__explode_shorthand_ip_string_174__D: p::FnDef = p::FnDef {
    name: "_explode_shorthand_ip_string",
    qualname: "_BaseV4._explode_shorthand_ip_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV4__make_netmask_175(mut cls: Val, mut arg: Val) -> R {
    let mut prefixlen = Val::Unbound;
    let mut netmask = Val::Unbound;
    if !p::contains(&p::attr(&cls, S::_netmask_cache)?, &arg)? {
        if p::is_a(&arg, T::Int) {
            prefixlen = arg.clone();
            if !({
                let t176_ = 0i64;
                let t177_ = prefixlen.clone();
                if !p::le(t176_, &t177_)? { false } else { p::le(&t177_, &p::attr(&cls, S::_max_prefixlen)?)? }
            }) {
                p::call_method(&cls, S::_report_invalid_netmask, Args::from([prefixlen.clone()]))?;
            }
        } else {
            let r179_: R<()> = 'try178_: {
                prefixlen =
                    p::t!('try178_, p::call_method(&cls, S::_prefix_from_prefix_string, Args::from([arg.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r179_ {
                Ok(()) => {}
                Err(e180_) => {
                    if e180_.matches(&__g(4)?)? {
                        prefixlen = p::call_method(&cls, S::_prefix_from_ip_string, Args::from([arg.clone()]))?;
                    } else {
                        return Err(e180_);
                    }
                }
            }
        }
        netmask = p::call(
            &__g(11)?,
            Args::from([p::call_method(&cls, S::_ip_int_from_prefix, Args::from([prefixlen.clone()]))?]),
        )?;
        let t181_ = Val::tuple([netmask.clone(), prefixlen.clone()]);
        p::setitem(&p::attr(&cls, S::_netmask_cache)?, &arg, t181_)?;
    }
    return Ok(p::getitem(&p::attr(&cls, S::_netmask_cache)?, &arg)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__make_netmask_175__v(a: &mut [Val]) -> R {
    _BaseV4__make_netmask_175(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV4__make_netmask_175__D: p::FnDef = p::FnDef {
    name: "_make_netmask",
    qualname: "_BaseV4._make_netmask",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::arg, p::Kind::Normal)],
};
pub fn _BaseV4__ip_int_from_string_182(mut cls: Val, mut ip_str: Val) -> R {
    let mut octets = Val::Unbound;
    let mut exc = Val::Unbound;
    if !p::truthy(&ip_str)? {
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([__k(43)]))?);
            return Err(e);
        }
    }
    octets = p::call_method(&ip_str, S::split, Args::from([__k(44)]))?;
    if p::ne(p::len(&octets)?, 4i64)? {
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&__k(45), &ip_str)?]))?);
            return Err(e);
        }
    }
    let r184_: R<()> = 'try183_: {
        return Ok(
            p::t!('try183_, p::call_method(&__k(46), S::from_bytes, Args::from([p::t!('try183_, p::call(&__k(47), Args::from([p::t!('try183_, p::attr(&cls, S::_parse_octet)), octets.clone()]))), __k(17)]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r184_ {
        Ok(()) => {}
        Err(e185_) => {
            if e185_.is(T::ValueError) {
                exc = e185_.val();
                {
                    let e = p::raised_from(
                        p::call(
                            &__g(3)?,
                            Args::from([p::modulo(&__k(48), &Val::tuple([exc.clone(), ip_str.clone()]))?]),
                        )?,
                        Val::None,
                    )
                    .during(&e185_);
                    return Err(e);
                }
            } else {
                return Err(e185_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__ip_int_from_string_182__v(a: &mut [Val]) -> R {
    _BaseV4__ip_int_from_string_182(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV4__ip_int_from_string_182__D: p::FnDef = p::FnDef {
    name: "_ip_int_from_string",
    qualname: "_BaseV4._ip_int_from_string",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_str, p::Kind::Normal)],
};
pub fn _BaseV4__parse_octet_186(mut cls: Val, mut octet_str: Val) -> R {
    let mut msg = Val::Unbound;
    let mut octet_int = Val::Unbound;
    if !p::truthy(&octet_str)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(49)]))?);
            return Err(e);
        }
    }
    if !(p::truthy(&p::call_method(&octet_str, S::isascii, Args::default())?)?
        && p::truthy(&p::call_method(&octet_str, S::isdigit, Args::default())?)?)
    {
        msg = __k(50);
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&msg, &octet_str)?]))?);
            return Err(e);
        }
    }
    if p::gt(p::len(&octet_str)?, 3i64)? {
        msg = __k(51);
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&msg, &octet_str)?]))?);
            return Err(e);
        }
    }
    if (!p::eq_str(&octet_str, "0")? && p::eq_str(&p::at(&octet_str, 0i64)?, "0")?) {
        msg = __k(52);
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&msg, &octet_str)?]))?);
            return Err(e);
        }
    }
    octet_int = p::construct(T::Int, Args::from([octet_str.clone(), Val::Int(10i64)]))?;
    if p::gt(&octet_int, 255i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(53), &octet_int)?]))?);
            return Err(e);
        }
    }
    return Ok(octet_int.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__parse_octet_186__v(a: &mut [Val]) -> R {
    _BaseV4__parse_octet_186(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV4__parse_octet_186__D: p::FnDef = p::FnDef {
    name: "_parse_octet",
    qualname: "_BaseV4._parse_octet",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::octet_str, p::Kind::Normal)],
};
pub fn _BaseV4__string_from_ip_int_187(mut cls: Val, mut ip_int: Val) -> R {
    return Ok(p::strs::join(
        ".",
        &p::call(
            &__k(47),
            Args::from([__k(54), p::call_method(&ip_int, S::to_bytes, Args::from([Val::Int(4i64), __k(17)]))?]),
        )?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__string_from_ip_int_187__v(a: &mut [Val]) -> R {
    _BaseV4__string_from_ip_int_187(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV4__string_from_ip_int_187__D: p::FnDef = p::FnDef {
    name: "_string_from_ip_int",
    qualname: "_BaseV4._string_from_ip_int",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_int, p::Kind::Normal)],
};
pub fn _BaseV4__reverse_pointer_188(mut self_: Val) -> R {
    let mut reverse_octets = Val::Unbound;
    reverse_octets = p::slice(
        &p::call_method(&Val::Str(p::str(&self_)?), S::split, Args::from([__k(44)]))?,
        &Val::None,
        &Val::None,
        &Val::Int((-1i64)),
    )?;
    return Ok(p::add(&p::strs::join(".", &reverse_octets)?, &__k(55))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4__reverse_pointer_188__v(a: &mut [Val]) -> R {
    _BaseV4__reverse_pointer_188(std::mem::take(&mut a[0]))
}
static _BaseV4__reverse_pointer_188__D: p::FnDef = p::FnDef {
    name: "_reverse_pointer",
    qualname: "_BaseV4._reverse_pointer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV4_max_prefixlen_189(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_max_prefixlen)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4_max_prefixlen_189__v(a: &mut [Val]) -> R {
    _BaseV4_max_prefixlen_189(std::mem::take(&mut a[0]))
}
static _BaseV4_max_prefixlen_189__D: p::FnDef = p::FnDef {
    name: "max_prefixlen",
    qualname: "_BaseV4.max_prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV4_version_190(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_version)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV4_version_190__v(a: &mut [Val]) -> R {
    _BaseV4_version_190(std::mem::take(&mut a[0]))
}
static _BaseV4_version_190__D: p::FnDef =
    p::FnDef { name: "version", qualname: "_BaseV4.version", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv4Address___init___191(mut self_: Val, mut address: Val) -> R {
    let mut addr_str = Val::Unbound;
    if p::is_a(&address, T::Int) {
        p::call_method(&self_, S::_check_int_address, Args::from([address.clone()]))?;
        let t192_ = address.clone();
        p::set_attr(&self_, S::_ip, t192_)?;
        return Ok(Val::None);
    }
    if p::is_a(&address, T::Bytes) {
        p::call_method(&self_, S::_check_packed_address, Args::from([address.clone(), Val::Int(4i64)]))?;
        let t193_ = p::call_method(&__k(46), S::from_bytes, Args::from([address.clone()]))?;
        p::set_attr(&self_, S::_ip, t193_)?;
        return Ok(Val::None);
    }
    addr_str = Val::Str(p::str(&address)?);
    if p::contains(&addr_str, &__k(4))? {
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([{
                    let mut s194_ = String::new();
                    s194_.push_str("Unexpected '/' in ");
                    p::piece(&mut s194_, &address, 'r', "")?;
                    Val::str(s194_)
                }]),
            )?);
            return Err(e);
        }
    }
    let t195_ = p::call_method(&self_, S::_ip_int_from_string, Args::from([addr_str.clone()]))?;
    p::set_attr(&self_, S::_ip, t195_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address___init___191__v(a: &mut [Val]) -> R {
    IPv4Address___init___191(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv4Address___init___191__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv4Address.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn IPv4Address_packed_196(mut self_: Val) -> R {
    return Ok(v4_int_to_packed(p::attr(&self_, S::_ip)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_packed_196__v(a: &mut [Val]) -> R {
    IPv4Address_packed_196(std::mem::take(&mut a[0]))
}
static IPv4Address_packed_196__D: p::FnDef =
    p::FnDef { name: "packed", qualname: "IPv4Address.packed", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv4Address_is_reserved_197(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_reserved_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_reserved_197__v(a: &mut [Val]) -> R {
    IPv4Address_is_reserved_197(std::mem::take(&mut a[0]))
}
static IPv4Address_is_reserved_197__D: p::FnDef = p::FnDef {
    name: "is_reserved",
    qualname: "IPv4Address.is_reserved",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_private_198(mut self_: Val) -> R {
    return Ok(Val::Bool(
        ('any200_: {
            let mut it201_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks)?)?;
            while let Some(t202_) = it201_.next()? {
                let mut net = Val::Unbound;
                net = t202_;
                if p::contains(&net, &self_)? {
                    break 'any200_ true;
                }
            }
            false
        } && 'any204_: {
            let mut it205_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks_exceptions)?)?;
            while let Some(t206_) = it205_.next()? {
                let mut net = Val::Unbound;
                net = t206_;
                if !!p::contains(&net, &self_)? {
                    break 'any204_ false;
                }
            }
            true
        }),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_private_198__v(a: &mut [Val]) -> R {
    IPv4Address_is_private_198(std::mem::take(&mut a[0]))
}
static IPv4Address_is_private_198__D: p::FnDef = p::FnDef {
    name: "is_private",
    qualname: "IPv4Address.is_private",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_global_207(mut self_: Val) -> R {
    return Ok(Val::Bool(
        (!p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_public_network)?, &self_)?
            && !p::truthy(&p::attr(&self_, S::is_private)?)?),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_global_207__v(a: &mut [Val]) -> R {
    IPv4Address_is_global_207(std::mem::take(&mut a[0]))
}
static IPv4Address_is_global_207__D: p::FnDef = p::FnDef {
    name: "is_global",
    qualname: "IPv4Address.is_global",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_multicast_208(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_multicast_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_multicast_208__v(a: &mut [Val]) -> R {
    IPv4Address_is_multicast_208(std::mem::take(&mut a[0]))
}
static IPv4Address_is_multicast_208__D: p::FnDef = p::FnDef {
    name: "is_multicast",
    qualname: "IPv4Address.is_multicast",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_unspecified_209(mut self_: Val) -> R {
    return Ok(p::eq_v(&self_, &p::attr(&p::attr(&self_, S::_constants)?, S::_unspecified_address)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_unspecified_209__v(a: &mut [Val]) -> R {
    IPv4Address_is_unspecified_209(std::mem::take(&mut a[0]))
}
static IPv4Address_is_unspecified_209__D: p::FnDef = p::FnDef {
    name: "is_unspecified",
    qualname: "IPv4Address.is_unspecified",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_loopback_210(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_loopback_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_loopback_210__v(a: &mut [Val]) -> R {
    IPv4Address_is_loopback_210(std::mem::take(&mut a[0]))
}
static IPv4Address_is_loopback_210__D: p::FnDef = p::FnDef {
    name: "is_loopback",
    qualname: "IPv4Address.is_loopback",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Address_is_link_local_211(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_linklocal_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Address_is_link_local_211__v(a: &mut [Val]) -> R {
    IPv4Address_is_link_local_211(std::mem::take(&mut a[0]))
}
static IPv4Address_is_link_local_211__D: p::FnDef = p::FnDef {
    name: "is_link_local",
    qualname: "IPv4Address.is_link_local",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface___init___212(mut self_: Val, mut address: Val) -> R {
    let mut addr = Val::Unbound;
    let mut mask = Val::Unbound;
    let t213_ = p::call_method(&self_, S::_split_addr_prefix, Args::from([address.clone()]))?;
    let [t214_, t215_] = p::unpack::<2>(&t213_)?;
    addr = t214_;
    mask = t215_;
    p::call_method(&__g(11)?, S::__init__, Args::from([self_.clone(), addr.clone()]))?;
    let t216_ =
        p::call(&__g(13)?, Args::from([Val::tuple([addr.clone(), mask.clone()])]).with(S::strict, Val::Bool(false)))?;
    p::set_attr(&self_, S::network, t216_)?;
    let t217_ = p::attr(&p::attr(&self_, S::network)?, S::netmask)?;
    p::set_attr(&self_, S::netmask, t217_)?;
    let t218_ = p::attr(&p::attr(&self_, S::network)?, S::_prefixlen)?;
    p::set_attr(&self_, S::_prefixlen, t218_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface___init___212__v(a: &mut [Val]) -> R {
    IPv4Interface___init___212(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv4Interface___init___212__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv4Interface.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn IPv4Interface_hostmask_219(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::network)?, S::hostmask)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface_hostmask_219__v(a: &mut [Val]) -> R {
    IPv4Interface_hostmask_219(std::mem::take(&mut a[0]))
}
static IPv4Interface_hostmask_219__D: p::FnDef = p::FnDef {
    name: "hostmask",
    qualname: "IPv4Interface.hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface___str___220(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(27),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::_prefixlen)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface___str___220__v(a: &mut [Val]) -> R {
    IPv4Interface___str___220(std::mem::take(&mut a[0]))
}
static IPv4Interface___str___220__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "IPv4Interface.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface___eq___221(mut self_: Val, mut other: Val) -> R {
    let mut address_equal = Val::Unbound;
    address_equal = p::call_method(&__g(11)?, S::__eq__, Args::from([self_.clone(), other.clone()]))?;
    if (p::same(&address_equal, &Val::NotImplemented) || !p::truthy(&address_equal)?) {
        return Ok(address_equal.clone());
    }
    let r223_: R<()> = 'try222_: {
        return Ok(
            p::t!('try222_, p::eq_v(&p::t!('try222_, p::attr(&self_, S::network)), &p::t!('try222_, p::attr(&other, S::network)))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r223_ {
        Ok(()) => {}
        Err(e224_) => {
            if e224_.is(T::AttributeError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e224_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface___eq___221__v(a: &mut [Val]) -> R {
    IPv4Interface___eq___221(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv4Interface___eq___221__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "IPv4Interface.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn IPv4Interface___lt___225(mut self_: Val, mut other: Val) -> R {
    let mut address_less = Val::Unbound;
    address_less = p::call_method(&__g(11)?, S::__lt__, Args::from([self_.clone(), other.clone()]))?;
    if p::same(&address_less, &Val::NotImplemented) {
        return Ok(Val::NotImplemented);
    }
    let r227_: R<()> = 'try226_: {
        return Ok({
            let t230_ = p::t!('try226_, p::lt_v(&p::t!('try226_, p::attr(&self_, S::network)), &p::t!('try226_, p::attr(&other, S::network))));
            if !p::t!('try226_, p::truthy(&t230_)) {
                {
                    let t229_ = p::t!('try226_, p::eq_v(&p::t!('try226_, p::attr(&self_, S::network)), &p::t!('try226_, p::attr(&other, S::network))));
                    if p::t!('try226_, p::truthy(&t229_)) { address_less.clone() } else { t229_ }
                }
            } else {
                t230_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r227_ {
        Ok(()) => {}
        Err(e228_) => {
            if e228_.is(T::AttributeError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e228_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface___lt___225__v(a: &mut [Val]) -> R {
    IPv4Interface___lt___225(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv4Interface___lt___225__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "IPv4Interface.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn IPv4Interface___hash___231(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&Val::tuple([
        p::attr(&self_, S::_ip)?,
        p::attr(&self_, S::_prefixlen)?,
        p::builtins::to_int(&p::attr(&p::attr(&self_, S::network)?, S::network_address)?)?,
    ]))?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface___hash___231__v(a: &mut [Val]) -> R {
    IPv4Interface___hash___231(std::mem::take(&mut a[0]))
}
static IPv4Interface___hash___231__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "IPv4Interface.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface_ip_232(mut self_: Val) -> R {
    return Ok(p::call(&__g(11)?, Args::from([p::attr(&self_, S::_ip)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface_ip_232__v(a: &mut [Val]) -> R {
    IPv4Interface_ip_232(std::mem::take(&mut a[0]))
}
static IPv4Interface_ip_232__D: p::FnDef =
    p::FnDef { name: "ip", qualname: "IPv4Interface.ip", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv4Interface_with_prefixlen_233(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::_prefixlen)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface_with_prefixlen_233__v(a: &mut [Val]) -> R {
    IPv4Interface_with_prefixlen_233(std::mem::take(&mut a[0]))
}
static IPv4Interface_with_prefixlen_233__D: p::FnDef = p::FnDef {
    name: "with_prefixlen",
    qualname: "IPv4Interface.with_prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface_with_netmask_234(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::netmask)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface_with_netmask_234__v(a: &mut [Val]) -> R {
    IPv4Interface_with_netmask_234(std::mem::take(&mut a[0]))
}
static IPv4Interface_with_netmask_234__D: p::FnDef = p::FnDef {
    name: "with_netmask",
    qualname: "IPv4Interface.with_netmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv4Interface_with_hostmask_235(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::hostmask)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Interface_with_hostmask_235__v(a: &mut [Val]) -> R {
    IPv4Interface_with_hostmask_235(std::mem::take(&mut a[0]))
}
static IPv4Interface_with_hostmask_235__D: p::FnDef = p::FnDef {
    name: "with_hostmask",
    qualname: "IPv4Interface.with_hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static IPv4Network___init___lambda_247__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "IPv4Network.__init__.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn IPv4Network___init___236(mut self_: Val, mut address: Val, mut strict: Val) -> R {
    let mut addr = Val::Unbound;
    let mut mask = Val::Unbound;
    let mut packed = Val::Unbound;
    let t237_ = p::call_method(&self_, S::_split_addr_prefix, Args::from([address.clone()]))?;
    let [t238_, t239_] = p::unpack::<2>(&t237_)?;
    addr = t238_;
    mask = t239_;
    let t240_ = p::call(&__g(11)?, Args::from([addr.clone()]))?;
    p::set_attr(&self_, S::network_address, t240_)?;
    let t241_ = p::call_method(&self_, S::_make_netmask, Args::from([mask.clone()]))?;
    let [t242_, t243_] = p::unpack::<2>(&t241_)?;
    p::set_attr(&self_, S::netmask, t242_)?;
    p::set_attr(&self_, S::_prefixlen, t243_)?;
    packed = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
    if p::ne(&p::bitand(&packed, &p::builtins::to_int(&p::attr(&self_, S::netmask)?)?)?, &packed)? {
        if p::truthy(&strict)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(57), &self_)?]))?);
                return Err(e);
            }
        } else {
            let t244_ = p::call(
                &__g(11)?,
                Args::from([p::bitand(&packed, &p::builtins::to_int(&p::attr(&self_, S::netmask)?)?)?]),
            )?;
            p::set_attr(&self_, S::network_address, t244_)?;
        }
    }
    if p::eq(&p::attr(&self_, S::_prefixlen)?, &p::sub(&p::attr(&self_, S::_max_prefixlen)?, 1i64)?)? {
        let t245_ = p::attr(&self_, S::__iter__)?;
        p::set_attr(&self_, S::hosts, t245_)?;
    } else {
        if p::eq(&p::attr(&self_, S::_prefixlen)?, &p::attr(&self_, S::_max_prefixlen)?)? {
            let t246_ = {
                let addr = addr.clone();
                p::Func::closure(
                    &IPv4Network___init___lambda_247__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut addr = addr.clone();
                        Ok(Val::list(vec![p::call(&__g(11)?, Args::from([addr.clone()]))?]))
                    },
                    vec![],
                )
            };
            p::set_attr(&self_, S::hosts, t246_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Network___init___236__v(a: &mut [Val]) -> R {
    IPv4Network___init___236(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static IPv4Network___init___236__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv4Network.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn IPv4Network_is_global_248(mut self_: Val) -> R {
    return Ok(Val::Bool(
        (!(p::contains(&p::call(&__g(13)?, Args::from([__k(58)]))?, &p::attr(&self_, S::network_address)?)?
            && p::contains(&p::call(&__g(13)?, Args::from([__k(58)]))?, &p::attr(&self_, S::broadcast_address)?)?)
            && !p::truthy(&p::attr(&self_, S::is_private)?)?),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv4Network_is_global_248__v(a: &mut [Val]) -> R {
    IPv4Network_is_global_248(std::mem::take(&mut a[0]))
}
static IPv4Network_is_global_248__D: p::FnDef = p::FnDef {
    name: "is_global",
    qualname: "IPv4Network.is_global",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV6__make_netmask_251(mut cls: Val, mut arg: Val) -> R {
    let mut prefixlen = Val::Unbound;
    let mut netmask = Val::Unbound;
    if !p::contains(&p::attr(&cls, S::_netmask_cache)?, &arg)? {
        if p::is_a(&arg, T::Int) {
            prefixlen = arg.clone();
            if !({
                let t252_ = 0i64;
                let t253_ = prefixlen.clone();
                if !p::le(t252_, &t253_)? { false } else { p::le(&t253_, &p::attr(&cls, S::_max_prefixlen)?)? }
            }) {
                p::call_method(&cls, S::_report_invalid_netmask, Args::from([prefixlen.clone()]))?;
            }
        } else {
            prefixlen = p::call_method(&cls, S::_prefix_from_prefix_string, Args::from([arg.clone()]))?;
        }
        netmask = p::call(
            &__g(16)?,
            Args::from([p::call_method(&cls, S::_ip_int_from_prefix, Args::from([prefixlen.clone()]))?]),
        )?;
        let t254_ = Val::tuple([netmask.clone(), prefixlen.clone()]);
        p::setitem(&p::attr(&cls, S::_netmask_cache)?, &arg, t254_)?;
    }
    return Ok(p::getitem(&p::attr(&cls, S::_netmask_cache)?, &arg)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__make_netmask_251__v(a: &mut [Val]) -> R {
    _BaseV6__make_netmask_251(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV6__make_netmask_251__D: p::FnDef = p::FnDef {
    name: "_make_netmask",
    qualname: "_BaseV6._make_netmask",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::arg, p::Kind::Normal)],
};
pub fn _BaseV6__ip_int_from_string_255(mut cls: Val, mut ip_str: Val) -> R {
    let mut shorten = Val::Unbound;
    let mut _max_parts = Val::Unbound;
    let mut parts = Val::Unbound;
    let mut _min_parts = Val::Unbound;
    let mut msg = Val::Unbound;
    let mut ipv4_int = Val::Unbound;
    let mut exc = Val::Unbound;
    let mut skip_index = Val::Unbound;
    let mut i = Val::Unbound;
    let mut parts_hi = Val::Unbound;
    let mut parts_lo = Val::Unbound;
    let mut parts_skipped = Val::Unbound;
    let mut ip_int = Val::Unbound;
    if !p::truthy(&ip_str)? {
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([__k(43)]))?);
            return Err(e);
        }
    }
    if p::gt(p::len(&ip_str)?, 45i64)? {
        shorten = ip_str.clone();
        if p::gt(p::len(&shorten)?, 100i64)? {
            shorten = {
                let mut s256_ = String::new();
                p::piece(&mut s256_, &p::slice(&ip_str, &Val::None, &Val::Int(45i64), &Val::None)?, ' ', "")?;
                s256_.push_str("(");
                p::piece(&mut s256_, &p::sub(p::len(&ip_str)?, 90i64)?, ' ', "")?;
                s256_.push_str(" chars elided)");
                p::piece(&mut s256_, &p::slice(&ip_str, &Val::Int((-45i64)), &Val::None, &Val::None)?, ' ', "")?;
                Val::str(s256_)
            };
        }
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([{
                    let mut s257_ = String::new();
                    s257_.push_str("At most 45 characters expected in ");
                    p::piece(&mut s257_, &shorten, 'r', "")?;
                    Val::str(s257_)
                }]),
            )?);
            return Err(e);
        }
    }
    _max_parts = p::add(&p::attr(&cls, S::_HEXTET_COUNT)?, 1i64)?;
    parts = p::call_method(&ip_str, S::split, Args::from([__k(78)]).with(S::maxsplit, _max_parts.clone()))?;
    _min_parts = Val::Int(3i64);
    if p::lt(p::len(&parts)?, &_min_parts)? {
        msg = p::modulo(&__k(79), &Val::tuple([_min_parts.clone(), ip_str.clone()]))?;
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([msg.clone()]))?);
            return Err(e);
        }
    }
    if p::contains(&p::at(&parts, (-1i64))?, &__k(44))? {
        let r259_: R<()> = 'try258_: {
            ipv4_int = p::t!('try258_, p::attr(&p::t!('try258_, p::call(&p::t!('try258_, __g(11)), Args::from([p::t!('try258_, p::call_method(&parts, S::pop, Args::default()))]))), S::_ip));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r259_ {
            Ok(()) => {}
            Err(e260_) => {
                if e260_.matches(&__g(3)?)? {
                    exc = e260_.val();
                    {
                        let e = p::raised_from(
                            p::call(
                                &__g(3)?,
                                Args::from([p::modulo(&__k(48), &Val::tuple([exc.clone(), ip_str.clone()]))?]),
                            )?,
                            Val::None,
                        )
                        .during(&e260_);
                        return Err(e);
                    }
                } else {
                    return Err(e260_);
                }
            }
        }
        p::call_method(
            &parts,
            S::append,
            Args::from([p::modulo(&__k(80), &p::bitand(&p::shr(&ipv4_int, 16i64)?, 65535i64)?)?]),
        )?;
        p::call_method(&parts, S::append, Args::from([p::modulo(&__k(80), &p::bitand(&ipv4_int, 65535i64)?)?]))?;
    }
    if p::gt(p::len(&parts)?, &_max_parts)? {
        msg = p::modulo(&__k(81), &Val::tuple([p::sub(&_max_parts, 1i64)?, ip_str.clone()]))?;
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([msg.clone()]))?);
            return Err(e);
        }
    }
    skip_index = Val::None;
    let mut it261_ = p::range_iter(&[Val::Int(1i64), p::sub(p::len(&parts)?, 1i64)?])?;
    'l263_: while let Some(t262_) = it261_.next()? {
        i = t262_;
        if !p::truthy(&p::getitem(&parts, &i)?)? {
            if !skip_index.is_none() {
                msg = p::modulo(&__k(82), &ip_str)?;
                {
                    let e = p::raised(p::call(&__g(3)?, Args::from([msg.clone()]))?);
                    return Err(e);
                }
            }
            skip_index = i.clone();
        }
    }
    if !skip_index.is_none() {
        parts_hi = skip_index.clone();
        parts_lo = p::sub(&p::sub(p::len(&parts)?, &skip_index)?, 1i64)?;
        if !p::truthy(&p::at(&parts, 0i64)?)? {
            p::augment(p::Op::Sub, Val::Int(1i64), &mut parts_hi)?;
            if p::truthy(&parts_hi)? {
                msg = __k(83);
                {
                    let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&msg, &ip_str)?]))?);
                    return Err(e);
                }
            }
        }
        if !p::truthy(&p::at(&parts, (-1i64))?)? {
            p::augment(p::Op::Sub, Val::Int(1i64), &mut parts_lo)?;
            if p::truthy(&parts_lo)? {
                msg = __k(84);
                {
                    let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&msg, &ip_str)?]))?);
                    return Err(e);
                }
            }
        }
        parts_skipped = p::sub(&p::attr(&cls, S::_HEXTET_COUNT)?, &p::add(&parts_hi, &parts_lo)?)?;
        if p::lt(&parts_skipped, 1i64)? {
            msg = __k(85);
            {
                let e = p::raised(p::call(
                    &__g(3)?,
                    Args::from([p::modulo(
                        &msg,
                        &Val::tuple([p::sub(&p::attr(&cls, S::_HEXTET_COUNT)?, 1i64)?, ip_str.clone()]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    } else {
        if p::ne(p::len(&parts)?, &p::attr(&cls, S::_HEXTET_COUNT)?)? {
            msg = __k(86);
            {
                let e = p::raised(p::call(
                    &__g(3)?,
                    Args::from([p::modulo(&msg, &Val::tuple([p::attr(&cls, S::_HEXTET_COUNT)?, ip_str.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        if !p::truthy(&p::at(&parts, 0i64)?)? {
            msg = __k(83);
            {
                let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&msg, &ip_str)?]))?);
                return Err(e);
            }
        }
        if !p::truthy(&p::at(&parts, (-1i64))?)? {
            msg = __k(84);
            {
                let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&msg, &ip_str)?]))?);
                return Err(e);
            }
        }
        parts_hi = Val::Int(p::len(&parts)?);
        parts_lo = Val::Int(0i64);
        parts_skipped = Val::Int(0i64);
    }
    let r265_: R<()> = 'try264_: {
        ip_int = Val::Int(0i64);
        let mut it267_ = p::t!('try264_, p::range_iter(&[parts_hi.clone()]));
        'l269_: while let Some(t268_) = p::t!('try264_, it267_.next()) {
            i = t268_;
            p::t!('try264_, p::augment(p::Op::Shl, Val::Int(16i64), &mut ip_int));
            p::t!('try264_, p::augment(p::Op::Or, p::t!('try264_, p::call_method(&cls, S::_parse_hextet, Args::from([p::t!('try264_, p::getitem(&parts, &i))]))), &mut ip_int));
        }
        p::t!('try264_, p::augment(p::Op::Shl, p::t!('try264_, p::mul(16i64, &parts_skipped)), &mut ip_int));
        let mut it270_ = p::t!('try264_, p::range_iter(&[p::t!('try264_, p::neg(&parts_lo)), Val::Int(0i64)]));
        'l272_: while let Some(t271_) = p::t!('try264_, it270_.next()) {
            i = t271_;
            p::t!('try264_, p::augment(p::Op::Shl, Val::Int(16i64), &mut ip_int));
            p::t!('try264_, p::augment(p::Op::Or, p::t!('try264_, p::call_method(&cls, S::_parse_hextet, Args::from([p::t!('try264_, p::getitem(&parts, &i))]))), &mut ip_int));
        }
        return Ok(ip_int.clone());
        #[allow(unreachable_code)]
        Ok(())
    };
    match r265_ {
        Ok(()) => {}
        Err(e266_) => {
            if e266_.is(T::ValueError) {
                exc = e266_.val();
                {
                    let e = p::raised_from(
                        p::call(
                            &__g(3)?,
                            Args::from([p::modulo(&__k(48), &Val::tuple([exc.clone(), ip_str.clone()]))?]),
                        )?,
                        Val::None,
                    )
                    .during(&e266_);
                    return Err(e);
                }
            } else {
                return Err(e266_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__ip_int_from_string_255__v(a: &mut [Val]) -> R {
    _BaseV6__ip_int_from_string_255(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV6__ip_int_from_string_255__D: p::FnDef = p::FnDef {
    name: "_ip_int_from_string",
    qualname: "_BaseV6._ip_int_from_string",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_str, p::Kind::Normal)],
};
pub fn _BaseV6__parse_hextet_273(mut cls: Val, mut hextet_str: Val) -> R {
    let mut msg = Val::Unbound;
    if !p::truthy(&p::call_method(&p::attr(&cls, S::_HEX_DIGITS)?, S::issuperset, Args::from([hextet_str.clone()]))?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(87), &hextet_str)?]))?);
            return Err(e);
        }
    }
    if p::gt(p::len(&hextet_str)?, 4i64)? {
        msg = __k(88);
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&msg, &hextet_str)?]))?);
            return Err(e);
        }
    }
    return Ok(p::construct(T::Int, Args::from([hextet_str.clone(), Val::Int(16i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__parse_hextet_273__v(a: &mut [Val]) -> R {
    _BaseV6__parse_hextet_273(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV6__parse_hextet_273__D: p::FnDef = p::FnDef {
    name: "_parse_hextet",
    qualname: "_BaseV6._parse_hextet",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::hextet_str, p::Kind::Normal)],
};
pub fn _BaseV6__compress_hextets_274(mut cls: Val, mut hextets: Val) -> R {
    let mut best_doublecolon_start = Val::Unbound;
    let mut best_doublecolon_len = Val::Unbound;
    let mut doublecolon_start = Val::Unbound;
    let mut doublecolon_len = Val::Unbound;
    let mut index = Val::Unbound;
    let mut hextet = Val::Unbound;
    let mut best_doublecolon_end = Val::Unbound;
    best_doublecolon_start = Val::Int((-1i64));
    best_doublecolon_len = Val::Int(0i64);
    doublecolon_start = Val::Int((-1i64));
    doublecolon_len = Val::Int(0i64);
    let mut it275_ = p::builtins::enumerate(&hextets, &Val::Unbound)?;
    'l277_: while let Some(t276_) = it275_.next()? {
        let [t278_, t279_] = p::unpack::<2>(&t276_)?;
        index = t278_;
        hextet = t279_;
        if p::eq_str(&hextet, "0")? {
            p::augment(p::Op::Add, Val::Int(1i64), &mut doublecolon_len)?;
            if p::eq(&doublecolon_start, (-1i64))? {
                doublecolon_start = index.clone();
            }
            if p::gt(&doublecolon_len, &best_doublecolon_len)? {
                best_doublecolon_len = doublecolon_len.clone();
                best_doublecolon_start = doublecolon_start.clone();
            }
        } else {
            doublecolon_len = Val::Int(0i64);
            doublecolon_start = Val::Int((-1i64));
        }
    }
    if p::gt(&best_doublecolon_len, 1i64)? {
        best_doublecolon_end = p::add(&best_doublecolon_start, &best_doublecolon_len)?;
        if p::eq(&best_doublecolon_end, p::len(&hextets)?)? {
            p::augment(p::Op::Add, Val::list(vec![__k(89)]), &mut hextets)?;
        }
        let t280_ = Val::list(vec![__k(89)]);
        p::setitem(
            &hextets,
            &p::construct(
                T::Slice,
                Args::from([best_doublecolon_start.clone(), best_doublecolon_end.clone(), Val::None]),
            )?,
            t280_,
        )?;
        if p::eq(&best_doublecolon_start, 0i64)? {
            hextets = p::add(&Val::list(vec![__k(89)]), &hextets)?;
        }
    }
    return Ok(hextets.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__compress_hextets_274__v(a: &mut [Val]) -> R {
    _BaseV6__compress_hextets_274(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV6__compress_hextets_274__D: p::FnDef = p::FnDef {
    name: "_compress_hextets",
    qualname: "_BaseV6._compress_hextets",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::hextets, p::Kind::Normal)],
};
pub fn _BaseV6__string_from_ip_int_281(mut cls: Val, mut ip_int: Val) -> R {
    let mut hex_str = Val::Unbound;
    let mut hextets = Val::Unbound;
    if ip_int.is_none() {
        ip_int = p::builtins::to_int(&p::attr(&cls, S::_ip)?)?;
    }
    if p::gt(&ip_int, &p::attr(&cls, S::_ALL_ONES)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(90)]))?);
            return Err(e);
        }
    }
    hex_str = p::modulo(&__k(91), &ip_int)?;
    hextets = {
        let mut v282_: Vec<Val> = vec![];
        let mut it283_ = p::range_iter(&[Val::Int(0i64), Val::Int(32i64), Val::Int(4i64)])?;
        while let Some(t284_) = it283_.next()? {
            let mut x = Val::Unbound;
            x = t284_;
            v282_.push(p::modulo(
                &__k(80),
                &p::construct(
                    T::Int,
                    Args::from([p::slice(&hex_str, &x, &p::add(&x, 4i64)?, &Val::None)?, Val::Int(16i64)]),
                )?,
            )?);
        }
        Val::list(v282_)
    };
    hextets = p::call_method(&cls, S::_compress_hextets, Args::from([hextets.clone()]))?;
    return Ok(p::strs::join(":", &hextets)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__string_from_ip_int_281__v(a: &mut [Val]) -> R {
    _BaseV6__string_from_ip_int_281(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _BaseV6__string_from_ip_int_281__D: p::FnDef = p::FnDef {
    name: "_string_from_ip_int",
    qualname: "_BaseV6._string_from_ip_int",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::ip_int, p::Kind::Normal)],
};
pub fn _BaseV6__explode_shorthand_ip_string_285(mut self_: Val) -> R {
    let mut ip_str = Val::Unbound;
    let mut ip_int = Val::Unbound;
    let mut hex_str = Val::Unbound;
    let mut parts = Val::Unbound;
    if p::isinstance(&self_, &__g(18)?)? {
        ip_str = Val::Str(p::str(&p::attr(&self_, S::network_address)?)?);
    } else {
        if p::isinstance(&self_, &__g(17)?)? {
            ip_str = Val::Str(p::str(&p::attr(&self_, S::ip)?)?);
        } else {
            ip_str = Val::Str(p::str(&self_)?);
        }
    }
    ip_int = p::call_method(&self_, S::_ip_int_from_string, Args::from([ip_str.clone()]))?;
    hex_str = p::modulo(&__k(91), &ip_int)?;
    parts = {
        let mut v286_: Vec<Val> = vec![];
        let mut it287_ = p::range_iter(&[Val::Int(0i64), Val::Int(32i64), Val::Int(4i64)])?;
        while let Some(t288_) = it287_.next()? {
            let mut x = Val::Unbound;
            x = t288_;
            v286_.push(p::slice(&hex_str, &x, &p::add(&x, 4i64)?, &Val::None)?);
        }
        Val::list(v286_)
    };
    if p::isinstance(&self_, &Val::tuple([__g(8)?, __g(17)?]))? {
        return Ok(p::modulo(&__k(27), &Val::tuple([p::strs::join(":", &parts)?, p::attr(&self_, S::_prefixlen)?]))?);
    }
    return Ok(p::strs::join(":", &parts)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__explode_shorthand_ip_string_285__v(a: &mut [Val]) -> R {
    _BaseV6__explode_shorthand_ip_string_285(std::mem::take(&mut a[0]))
}
static _BaseV6__explode_shorthand_ip_string_285__D: p::FnDef = p::FnDef {
    name: "_explode_shorthand_ip_string",
    qualname: "_BaseV6._explode_shorthand_ip_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV6__reverse_pointer_289(mut self_: Val) -> R {
    let mut reverse_chars = Val::Unbound;
    reverse_chars = p::call_method(
        &p::slice(&p::attr(&self_, S::exploded)?, &Val::None, &Val::None, &Val::Int((-1i64)))?,
        S::replace,
        Args::from([__k(78), __k(89)]),
    )?;
    return Ok(p::add(&p::strs::join(".", &reverse_chars)?, &__k(92))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__reverse_pointer_289__v(a: &mut [Val]) -> R {
    _BaseV6__reverse_pointer_289(std::mem::take(&mut a[0]))
}
static _BaseV6__reverse_pointer_289__D: p::FnDef = p::FnDef {
    name: "_reverse_pointer",
    qualname: "_BaseV6._reverse_pointer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV6__split_scope_id_290(mut ip_str: Val) -> R {
    let mut addr = Val::Unbound;
    let mut sep = Val::Unbound;
    let mut scope_id = Val::Unbound;
    let t291_ = p::call_method(&ip_str, S::partition, Args::from([__k(93)]))?;
    let [t292_, t293_, t294_] = p::unpack::<3>(&t291_)?;
    addr = t292_;
    sep = t293_;
    scope_id = t294_;
    if !p::truthy(&sep)? {
        scope_id = Val::None;
    } else {
        if (!p::truthy(&scope_id)? || p::contains(&scope_id, &__k(93))?) {
            {
                let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&__k(94), &ip_str)?]))?);
                return Err(e);
            }
        }
    }
    return Ok(Val::tuple([addr.clone(), scope_id.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6__split_scope_id_290__v(a: &mut [Val]) -> R {
    _BaseV6__split_scope_id_290(std::mem::take(&mut a[0]))
}
static _BaseV6__split_scope_id_290__D: p::FnDef = p::FnDef {
    name: "_split_scope_id",
    qualname: "_BaseV6._split_scope_id",
    module: __NAME,
    params: &[(S::ip_str, p::Kind::Normal)],
};
pub fn _BaseV6_max_prefixlen_295(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_max_prefixlen)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6_max_prefixlen_295__v(a: &mut [Val]) -> R {
    _BaseV6_max_prefixlen_295(std::mem::take(&mut a[0]))
}
static _BaseV6_max_prefixlen_295__D: p::FnDef = p::FnDef {
    name: "max_prefixlen",
    qualname: "_BaseV6.max_prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _BaseV6_version_296(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_version)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _BaseV6_version_296__v(a: &mut [Val]) -> R {
    _BaseV6_version_296(std::mem::take(&mut a[0]))
}
static _BaseV6_version_296__D: p::FnDef =
    p::FnDef { name: "version", qualname: "_BaseV6.version", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv6Address___init___297(mut self_: Val, mut address: Val) -> R {
    let mut addr_str = Val::Unbound;
    if p::is_a(&address, T::Int) {
        p::call_method(&self_, S::_check_int_address, Args::from([address.clone()]))?;
        let t298_ = address.clone();
        p::set_attr(&self_, S::_ip, t298_)?;
        let t299_ = Val::None;
        p::set_attr(&self_, S::_scope_id, t299_)?;
        return Ok(Val::None);
    }
    if p::is_a(&address, T::Bytes) {
        p::call_method(&self_, S::_check_packed_address, Args::from([address.clone(), Val::Int(16i64)]))?;
        let t300_ = p::call_method(&__k(46), S::from_bytes, Args::from([address.clone(), __k(17)]))?;
        p::set_attr(&self_, S::_ip, t300_)?;
        let t301_ = Val::None;
        p::set_attr(&self_, S::_scope_id, t301_)?;
        return Ok(Val::None);
    }
    addr_str = Val::Str(p::str(&address)?);
    if p::contains(&addr_str, &__k(4))? {
        {
            let e = p::raised(p::call(
                &__g(3)?,
                Args::from([{
                    let mut s302_ = String::new();
                    s302_.push_str("Unexpected '/' in ");
                    p::piece(&mut s302_, &address, 'r', "")?;
                    Val::str(s302_)
                }]),
            )?);
            return Err(e);
        }
    }
    let t303_ = p::call_method(&self_, S::_split_scope_id, Args::from([addr_str.clone()]))?;
    let [t304_, t305_] = p::unpack::<2>(&t303_)?;
    addr_str = t304_;
    p::set_attr(&self_, S::_scope_id, t305_)?;
    let t306_ = p::call_method(&self_, S::_ip_int_from_string, Args::from([addr_str.clone()]))?;
    p::set_attr(&self_, S::_ip, t306_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address___init___297__v(a: &mut [Val]) -> R {
    IPv6Address___init___297(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv6Address___init___297__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv6Address.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn IPv6Address__explode_shorthand_ip_string_307(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    let mut prefix_len = Val::Unbound;
    let mut raw_exploded_str = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if ipv4_mapped.is_none() {
        return Ok(p::super_call(&__g(16)?, &self_, S::_explode_shorthand_ip_string, Args::default())?);
    }
    prefix_len = Val::Int(30i64);
    raw_exploded_str = p::super_call(&__g(16)?, &self_, S::_explode_shorthand_ip_string, Args::default())?;
    return Ok({
        let mut s308_ = String::new();
        p::piece(&mut s308_, &p::slice(&raw_exploded_str, &Val::None, &prefix_len, &Val::None)?, ' ', "")?;
        p::piece(&mut s308_, &ipv4_mapped, 's', "")?;
        Val::str(s308_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address__explode_shorthand_ip_string_307__v(a: &mut [Val]) -> R {
    IPv6Address__explode_shorthand_ip_string_307(std::mem::take(&mut a[0]))
}
static IPv6Address__explode_shorthand_ip_string_307__D: p::FnDef = p::FnDef {
    name: "_explode_shorthand_ip_string",
    qualname: "IPv6Address._explode_shorthand_ip_string",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address__reverse_pointer_309(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    let mut prefix_len = Val::Unbound;
    let mut raw_exploded_str = Val::Unbound;
    let mut ipv4_int = Val::Unbound;
    let mut reverse_chars = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if ipv4_mapped.is_none() {
        return Ok(p::super_call(&__g(16)?, &self_, S::_reverse_pointer, Args::default())?);
    }
    prefix_len = Val::Int(30i64);
    raw_exploded_str = p::slice(
        &p::super_call(&__g(16)?, &self_, S::_explode_shorthand_ip_string, Args::default())?,
        &Val::None,
        &prefix_len,
        &Val::None,
    )?;
    ipv4_int = p::attr(&ipv4_mapped, S::_ip)?;
    reverse_chars = p::call_method(
        &p::slice(
            &{
                let mut s310_ = String::new();
                p::piece(&mut s310_, &raw_exploded_str, ' ', "")?;
                p::piece(&mut s310_, &ipv4_int, ' ', "008x")?;
                Val::str(s310_)
            },
            &Val::None,
            &Val::None,
            &Val::Int((-1i64)),
        )?,
        S::replace,
        Args::from([__k(78), __k(89)]),
    )?;
    return Ok(p::add(&p::strs::join(".", &reverse_chars)?, &__k(92))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address__reverse_pointer_309__v(a: &mut [Val]) -> R {
    IPv6Address__reverse_pointer_309(std::mem::take(&mut a[0]))
}
static IPv6Address__reverse_pointer_309__D: p::FnDef = p::FnDef {
    name: "_reverse_pointer",
    qualname: "IPv6Address._reverse_pointer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address__ipv4_mapped_ipv6_to_str_311(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    let mut high_order_bits = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if ipv4_mapped.is_none() {
        {
            let e = p::raised(p::call(&__g(3)?, Args::from([p::modulo(&__k(96), &Val::Str(p::str(&self_)?))?]))?);
            return Err(e);
        }
    }
    high_order_bits = p::shr(&p::attr(&self_, S::_ip)?, 32i64)?;
    return Ok(p::modulo(
        &__k(97),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([high_order_bits.clone()]))?,
            Val::Str(p::str(&ipv4_mapped)?),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address__ipv4_mapped_ipv6_to_str_311__v(a: &mut [Val]) -> R {
    IPv6Address__ipv4_mapped_ipv6_to_str_311(std::mem::take(&mut a[0]))
}
static IPv6Address__ipv4_mapped_ipv6_to_str_311__D: p::FnDef = p::FnDef {
    name: "_ipv4_mapped_ipv6_to_str",
    qualname: "IPv6Address._ipv4_mapped_ipv6_to_str",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address___str___312(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    let mut ip_str = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if ipv4_mapped.is_none() {
        ip_str = p::super_call(&__g(16)?, &self_, S::__str__, Args::default())?;
    } else {
        ip_str = p::call_method(&self_, S::_ipv4_mapped_ipv6_to_str, Args::default())?;
    }
    return Ok((if p::truthy(&p::attr(&self_, S::_scope_id)?)? {
        p::add(&p::add(&ip_str, &__k(93))?, &p::attr(&self_, S::_scope_id)?)?
    } else {
        ip_str.clone()
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address___str___312__v(a: &mut [Val]) -> R {
    IPv6Address___str___312(std::mem::take(&mut a[0]))
}
static IPv6Address___str___312__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "IPv6Address.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address___hash___313(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&Val::tuple([p::attr(&self_, S::_ip)?, p::attr(&self_, S::_scope_id)?]))?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address___hash___313__v(a: &mut [Val]) -> R {
    IPv6Address___hash___313(std::mem::take(&mut a[0]))
}
static IPv6Address___hash___313__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "IPv6Address.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address___eq___314(mut self_: Val, mut other: Val) -> R {
    let mut address_equal = Val::Unbound;
    address_equal = p::super_call(&__g(16)?, &self_, S::__eq__, Args::from([other.clone()]))?;
    if p::same(&address_equal, &Val::NotImplemented) {
        return Ok(Val::NotImplemented);
    }
    if !p::truthy(&address_equal)? {
        return Ok(Val::Bool(false));
    }
    return Ok(p::eq_v(&p::attr(&self_, S::_scope_id)?, &p::attr_or(&other, S::_scope_id, Val::None)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address___eq___314__v(a: &mut [Val]) -> R {
    IPv6Address___eq___314(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv6Address___eq___314__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "IPv6Address.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn IPv6Address___reduce___315(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::__class__)?, Val::tuple([Val::Str(p::str(&self_)?)])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address___reduce___315__v(a: &mut [Val]) -> R {
    IPv6Address___reduce___315(std::mem::take(&mut a[0]))
}
static IPv6Address___reduce___315__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "IPv6Address.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_scope_id_316(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_scope_id)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_scope_id_316__v(a: &mut [Val]) -> R {
    IPv6Address_scope_id_316(std::mem::take(&mut a[0]))
}
static IPv6Address_scope_id_316__D: p::FnDef = p::FnDef {
    name: "scope_id",
    qualname: "IPv6Address.scope_id",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_packed_317(mut self_: Val) -> R {
    return Ok(v6_int_to_packed(p::attr(&self_, S::_ip)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_packed_317__v(a: &mut [Val]) -> R {
    IPv6Address_packed_317(std::mem::take(&mut a[0]))
}
static IPv6Address_packed_317__D: p::FnDef =
    p::FnDef { name: "packed", qualname: "IPv6Address.packed", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv6Address_is_multicast_318(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_multicast)?);
    }
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_multicast_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_multicast_318__v(a: &mut [Val]) -> R {
    IPv6Address_is_multicast_318(std::mem::take(&mut a[0]))
}
static IPv6Address_is_multicast_318__D: p::FnDef = p::FnDef {
    name: "is_multicast",
    qualname: "IPv6Address.is_multicast",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_reserved_319(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_reserved)?);
    }
    return Ok(Val::Bool('any321_: {
        let mut it322_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_reserved_networks)?)?;
        while let Some(t323_) = it322_.next()? {
            let mut x = Val::Unbound;
            x = t323_;
            if p::contains(&x, &self_)? {
                break 'any321_ true;
            }
        }
        false
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_reserved_319__v(a: &mut [Val]) -> R {
    IPv6Address_is_reserved_319(std::mem::take(&mut a[0]))
}
static IPv6Address_is_reserved_319__D: p::FnDef = p::FnDef {
    name: "is_reserved",
    qualname: "IPv6Address.is_reserved",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_link_local_324(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_link_local)?);
    }
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_linklocal_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_link_local_324__v(a: &mut [Val]) -> R {
    IPv6Address_is_link_local_324(std::mem::take(&mut a[0]))
}
static IPv6Address_is_link_local_324__D: p::FnDef = p::FnDef {
    name: "is_link_local",
    qualname: "IPv6Address.is_link_local",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_site_local_325(mut self_: Val) -> R {
    return Ok(Val::Bool(p::contains(&p::attr(&p::attr(&self_, S::_constants)?, S::_sitelocal_network)?, &self_)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_site_local_325__v(a: &mut [Val]) -> R {
    IPv6Address_is_site_local_325(std::mem::take(&mut a[0]))
}
static IPv6Address_is_site_local_325__D: p::FnDef = p::FnDef {
    name: "is_site_local",
    qualname: "IPv6Address.is_site_local",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_private_326(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_private)?);
    }
    return Ok(Val::Bool(
        ('any328_: {
            let mut it329_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks)?)?;
            while let Some(t330_) = it329_.next()? {
                let mut net = Val::Unbound;
                net = t330_;
                if p::contains(&net, &self_)? {
                    break 'any328_ true;
                }
            }
            false
        } && 'any332_: {
            let mut it333_ = p::iter(&p::attr(&p::attr(&self_, S::_constants)?, S::_private_networks_exceptions)?)?;
            while let Some(t334_) = it333_.next()? {
                let mut net = Val::Unbound;
                net = t334_;
                if !!p::contains(&net, &self_)? {
                    break 'any332_ false;
                }
            }
            true
        }),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_private_326__v(a: &mut [Val]) -> R {
    IPv6Address_is_private_326(std::mem::take(&mut a[0]))
}
static IPv6Address_is_private_326__D: p::FnDef = p::FnDef {
    name: "is_private",
    qualname: "IPv6Address.is_private",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_global_335(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_global)?);
    }
    return Ok(Val::Bool(!p::truthy(&p::attr(&self_, S::is_private)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_global_335__v(a: &mut [Val]) -> R {
    IPv6Address_is_global_335(std::mem::take(&mut a[0]))
}
static IPv6Address_is_global_335__D: p::FnDef = p::FnDef {
    name: "is_global",
    qualname: "IPv6Address.is_global",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_unspecified_336(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_unspecified)?);
    }
    return Ok(p::eq_v(&p::attr(&self_, S::_ip)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_unspecified_336__v(a: &mut [Val]) -> R {
    IPv6Address_is_unspecified_336(std::mem::take(&mut a[0]))
}
static IPv6Address_is_unspecified_336__D: p::FnDef = p::FnDef {
    name: "is_unspecified",
    qualname: "IPv6Address.is_unspecified",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_is_loopback_337(mut self_: Val) -> R {
    let mut ipv4_mapped = Val::Unbound;
    ipv4_mapped = p::attr(&self_, S::ipv4_mapped)?;
    if !ipv4_mapped.is_none() {
        return Ok(p::attr(&ipv4_mapped, S::is_loopback)?);
    }
    return Ok(p::eq_v(&p::attr(&self_, S::_ip)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_is_loopback_337__v(a: &mut [Val]) -> R {
    IPv6Address_is_loopback_337(std::mem::take(&mut a[0]))
}
static IPv6Address_is_loopback_337__D: p::FnDef = p::FnDef {
    name: "is_loopback",
    qualname: "IPv6Address.is_loopback",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_ipv4_mapped_338(mut self_: Val) -> R {
    if p::ne(&p::shr(&p::attr(&self_, S::_ip)?, 32i64)?, 65535i64)? {
        return Ok(Val::None);
    }
    return Ok(p::call(&__g(11)?, Args::from([p::bitand(&p::attr(&self_, S::_ip)?, 4294967295i64)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_ipv4_mapped_338__v(a: &mut [Val]) -> R {
    IPv6Address_ipv4_mapped_338(std::mem::take(&mut a[0]))
}
static IPv6Address_ipv4_mapped_338__D: p::FnDef = p::FnDef {
    name: "ipv4_mapped",
    qualname: "IPv6Address.ipv4_mapped",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Address_teredo_339(mut self_: Val) -> R {
    if p::ne(&p::shr(&p::attr(&self_, S::_ip)?, 96i64)?, 536936448i64)? {
        return Ok(Val::None);
    }
    return Ok(Val::tuple([
        p::call(&__g(11)?, Args::from([p::bitand(&p::shr(&p::attr(&self_, S::_ip)?, 64i64)?, 4294967295i64)?]))?,
        p::call(&__g(11)?, Args::from([p::bitand(&p::invert(&p::attr(&self_, S::_ip)?)?, 4294967295i64)?]))?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_teredo_339__v(a: &mut [Val]) -> R {
    IPv6Address_teredo_339(std::mem::take(&mut a[0]))
}
static IPv6Address_teredo_339__D: p::FnDef =
    p::FnDef { name: "teredo", qualname: "IPv6Address.teredo", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv6Address_sixtofour_340(mut self_: Val) -> R {
    if p::ne(&p::shr(&p::attr(&self_, S::_ip)?, 112i64)?, 8194i64)? {
        return Ok(Val::None);
    }
    return Ok(p::call(
        &__g(11)?,
        Args::from([p::bitand(&p::shr(&p::attr(&self_, S::_ip)?, 80i64)?, 4294967295i64)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Address_sixtofour_340__v(a: &mut [Val]) -> R {
    IPv6Address_sixtofour_340(std::mem::take(&mut a[0]))
}
static IPv6Address_sixtofour_340__D: p::FnDef = p::FnDef {
    name: "sixtofour",
    qualname: "IPv6Address.sixtofour",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface___init___341(mut self_: Val, mut address: Val) -> R {
    let mut addr = Val::Unbound;
    let mut mask = Val::Unbound;
    let t342_ = p::call_method(&self_, S::_split_addr_prefix, Args::from([address.clone()]))?;
    let [t343_, t344_] = p::unpack::<2>(&t342_)?;
    addr = t343_;
    mask = t344_;
    p::call_method(&__g(16)?, S::__init__, Args::from([self_.clone(), addr.clone()]))?;
    let t345_ =
        p::call(&__g(18)?, Args::from([Val::tuple([addr.clone(), mask.clone()])]).with(S::strict, Val::Bool(false)))?;
    p::set_attr(&self_, S::network, t345_)?;
    let t346_ = p::attr(&p::attr(&self_, S::network)?, S::netmask)?;
    p::set_attr(&self_, S::netmask, t346_)?;
    let t347_ = p::attr(&p::attr(&self_, S::network)?, S::_prefixlen)?;
    p::set_attr(&self_, S::_prefixlen, t347_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface___init___341__v(a: &mut [Val]) -> R {
    IPv6Interface___init___341(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv6Interface___init___341__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv6Interface.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal)],
};
pub fn IPv6Interface_hostmask_348(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::network)?, S::hostmask)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_hostmask_348__v(a: &mut [Val]) -> R {
    IPv6Interface_hostmask_348(std::mem::take(&mut a[0]))
}
static IPv6Interface_hostmask_348__D: p::FnDef = p::FnDef {
    name: "hostmask",
    qualname: "IPv6Interface.hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface___str___349(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(27),
        &Val::tuple([p::super_call(&__g(17)?, &self_, S::__str__, Args::default())?, p::attr(&self_, S::_prefixlen)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface___str___349__v(a: &mut [Val]) -> R {
    IPv6Interface___str___349(std::mem::take(&mut a[0]))
}
static IPv6Interface___str___349__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "IPv6Interface.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface___eq___350(mut self_: Val, mut other: Val) -> R {
    let mut address_equal = Val::Unbound;
    address_equal = p::call_method(&__g(16)?, S::__eq__, Args::from([self_.clone(), other.clone()]))?;
    if (p::same(&address_equal, &Val::NotImplemented) || !p::truthy(&address_equal)?) {
        return Ok(address_equal.clone());
    }
    let r352_: R<()> = 'try351_: {
        return Ok(
            p::t!('try351_, p::eq_v(&p::t!('try351_, p::attr(&self_, S::network)), &p::t!('try351_, p::attr(&other, S::network)))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r352_ {
        Ok(()) => {}
        Err(e353_) => {
            if e353_.is(T::AttributeError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e353_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface___eq___350__v(a: &mut [Val]) -> R {
    IPv6Interface___eq___350(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv6Interface___eq___350__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "IPv6Interface.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn IPv6Interface___lt___354(mut self_: Val, mut other: Val) -> R {
    let mut address_less = Val::Unbound;
    address_less = p::call_method(&__g(16)?, S::__lt__, Args::from([self_.clone(), other.clone()]))?;
    if p::same(&address_less, &Val::NotImplemented) {
        return Ok(address_less.clone());
    }
    let r356_: R<()> = 'try355_: {
        return Ok({
            let t359_ = p::t!('try355_, p::lt_v(&p::t!('try355_, p::attr(&self_, S::network)), &p::t!('try355_, p::attr(&other, S::network))));
            if !p::t!('try355_, p::truthy(&t359_)) {
                {
                    let t358_ = p::t!('try355_, p::eq_v(&p::t!('try355_, p::attr(&self_, S::network)), &p::t!('try355_, p::attr(&other, S::network))));
                    if p::t!('try355_, p::truthy(&t358_)) { address_less.clone() } else { t358_ }
                }
            } else {
                t359_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r356_ {
        Ok(()) => {}
        Err(e357_) => {
            if e357_.is(T::AttributeError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e357_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface___lt___354__v(a: &mut [Val]) -> R {
    IPv6Interface___lt___354(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IPv6Interface___lt___354__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "IPv6Interface.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn IPv6Interface___hash___360(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&Val::tuple([
        p::attr(&self_, S::_ip)?,
        p::attr(&self_, S::_prefixlen)?,
        p::builtins::to_int(&p::attr(&p::attr(&self_, S::network)?, S::network_address)?)?,
    ]))?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface___hash___360__v(a: &mut [Val]) -> R {
    IPv6Interface___hash___360(std::mem::take(&mut a[0]))
}
static IPv6Interface___hash___360__D: p::FnDef = p::FnDef {
    name: "__hash__",
    qualname: "IPv6Interface.__hash__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface_ip_361(mut self_: Val) -> R {
    return Ok(p::call(&__g(16)?, Args::from([p::attr(&self_, S::_ip)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_ip_361__v(a: &mut [Val]) -> R {
    IPv6Interface_ip_361(std::mem::take(&mut a[0]))
}
static IPv6Interface_ip_361__D: p::FnDef =
    p::FnDef { name: "ip", qualname: "IPv6Interface.ip", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv6Interface_with_prefixlen_362(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::_prefixlen)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_with_prefixlen_362__v(a: &mut [Val]) -> R {
    IPv6Interface_with_prefixlen_362(std::mem::take(&mut a[0]))
}
static IPv6Interface_with_prefixlen_362__D: p::FnDef = p::FnDef {
    name: "with_prefixlen",
    qualname: "IPv6Interface.with_prefixlen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface_with_netmask_363(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::netmask)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_with_netmask_363__v(a: &mut [Val]) -> R {
    IPv6Interface_with_netmask_363(std::mem::take(&mut a[0]))
}
static IPv6Interface_with_netmask_363__D: p::FnDef = p::FnDef {
    name: "with_netmask",
    qualname: "IPv6Interface.with_netmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface_with_hostmask_364(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(30),
        &Val::tuple([
            p::call_method(&self_, S::_string_from_ip_int, Args::from([p::attr(&self_, S::_ip)?]))?,
            p::attr(&self_, S::hostmask)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_with_hostmask_364__v(a: &mut [Val]) -> R {
    IPv6Interface_with_hostmask_364(std::mem::take(&mut a[0]))
}
static IPv6Interface_with_hostmask_364__D: p::FnDef = p::FnDef {
    name: "with_hostmask",
    qualname: "IPv6Interface.with_hostmask",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface_is_unspecified_365(mut self_: Val) -> R {
    return Ok({
        let t366_ = p::eq_v(&p::attr(&self_, S::_ip)?, 0i64)?;
        if p::truthy(&t366_)? { p::attr(&p::attr(&self_, S::network)?, S::is_unspecified)? } else { t366_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_is_unspecified_365__v(a: &mut [Val]) -> R {
    IPv6Interface_is_unspecified_365(std::mem::take(&mut a[0]))
}
static IPv6Interface_is_unspecified_365__D: p::FnDef = p::FnDef {
    name: "is_unspecified",
    qualname: "IPv6Interface.is_unspecified",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn IPv6Interface_is_loopback_367(mut self_: Val) -> R {
    return Ok({
        let t368_ = p::super_attr(&__g(17)?, &self_, S::is_loopback)?;
        if p::truthy(&t368_)? { p::attr(&p::attr(&self_, S::network)?, S::is_loopback)? } else { t368_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Interface_is_loopback_367__v(a: &mut [Val]) -> R {
    IPv6Interface_is_loopback_367(std::mem::take(&mut a[0]))
}
static IPv6Interface_is_loopback_367__D: p::FnDef = p::FnDef {
    name: "is_loopback",
    qualname: "IPv6Interface.is_loopback",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static IPv6Network___init___lambda_380__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "IPv6Network.__init__.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn IPv6Network___init___369(mut self_: Val, mut address: Val, mut strict: Val) -> R {
    let mut addr = Val::Unbound;
    let mut mask = Val::Unbound;
    let mut packed = Val::Unbound;
    let t370_ = p::call_method(&self_, S::_split_addr_prefix, Args::from([address.clone()]))?;
    let [t371_, t372_] = p::unpack::<2>(&t370_)?;
    addr = t371_;
    mask = t372_;
    let t373_ = p::call(&__g(16)?, Args::from([addr.clone()]))?;
    p::set_attr(&self_, S::network_address, t373_)?;
    let t374_ = p::call_method(&self_, S::_make_netmask, Args::from([mask.clone()]))?;
    let [t375_, t376_] = p::unpack::<2>(&t374_)?;
    p::set_attr(&self_, S::netmask, t375_)?;
    p::set_attr(&self_, S::_prefixlen, t376_)?;
    packed = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
    if p::ne(&p::bitand(&packed, &p::builtins::to_int(&p::attr(&self_, S::netmask)?)?)?, &packed)? {
        if p::truthy(&strict)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(57), &self_)?]))?);
                return Err(e);
            }
        } else {
            let t377_ = p::call(
                &__g(16)?,
                Args::from([p::bitand(&packed, &p::builtins::to_int(&p::attr(&self_, S::netmask)?)?)?]),
            )?;
            p::set_attr(&self_, S::network_address, t377_)?;
        }
    }
    if p::eq(&p::attr(&self_, S::_prefixlen)?, &p::sub(&p::attr(&self_, S::_max_prefixlen)?, 1i64)?)? {
        let t378_ = p::attr(&self_, S::__iter__)?;
        p::set_attr(&self_, S::hosts, t378_)?;
    } else {
        if p::eq(&p::attr(&self_, S::_prefixlen)?, &p::attr(&self_, S::_max_prefixlen)?)? {
            let t379_ = {
                let addr = addr.clone();
                p::Func::closure(
                    &IPv6Network___init___lambda_380__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut addr = addr.clone();
                        Ok(Val::list(vec![p::call(&__g(16)?, Args::from([addr.clone()]))?]))
                    },
                    vec![],
                )
            };
            p::set_attr(&self_, S::hosts, t379_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Network___init___369__v(a: &mut [Val]) -> R {
    IPv6Network___init___369(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static IPv6Network___init___369__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "IPv6Network.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::address, p::Kind::Normal), (S::strict, p::Kind::Normal)],
};
pub fn IPv6Network_hosts_381(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut network = Val::Unbound;
        let mut broadcast = Val::Unbound;
        let mut x = Val::Unbound;
        network = p::builtins::to_int(&p::attr(&self_, S::network_address)?)?;
        broadcast = p::builtins::to_int(&p::attr(&self_, S::broadcast_address)?)?;
        let mut it382_ = p::range_iter(&[p::add(&network, 1i64)?, p::add(&broadcast, 1i64)?])?;
        'l384_: while let Some(t383_) = it382_.next()? {
            x = t383_;
            y__.give(p::call_method(&self_, S::_address_class, Args::from([x.clone()]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn IPv6Network_hosts_381__v(a: &mut [Val]) -> R {
    IPv6Network_hosts_381(std::mem::take(&mut a[0]))
}
static IPv6Network_hosts_381__D: p::FnDef =
    p::FnDef { name: "hosts", qualname: "IPv6Network.hosts", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn IPv6Network_is_site_local_385(mut self_: Val) -> R {
    return Ok({
        let t386_ = p::attr(&p::attr(&self_, S::network_address)?, S::is_site_local)?;
        if p::truthy(&t386_)? { p::attr(&p::attr(&self_, S::broadcast_address)?, S::is_site_local)? } else { t386_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IPv6Network_is_site_local_385__v(a: &mut [Val]) -> R {
    IPv6Network_is_site_local_385(std::mem::take(&mut a[0]))
}
static IPv6Network_is_site_local_385__D: p::FnDef = p::FnDef {
    name: "is_site_local",
    qualname: "IPv6Network.is_site_local",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
