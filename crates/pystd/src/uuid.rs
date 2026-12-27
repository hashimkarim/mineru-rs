//! `uuid`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "uuid";
fn __part0() -> R<()> {
    __set(0, __k(0));
    if p::contains(&__k(2), &__k(1))? {
        let t1_ = Val::Bool(false);
        __set(1, t1_.clone());
        __set(2, t1_);
    } else {
        __set(3, p::os::platform::system(Args::default())?);
        __set(1, p::eq_v(&__g(3)?, &__k(3))?);
        __set(2, p::eq_v(&__g(3)?, &__k(4))?);
    }
    __set(4, __k(5));
    __set(5, Val::Bool(false));
    if p::truthy(&__g(1)?)? {
        __set(4, __k(6));
        __set(5, Val::Bool(true));
    }
    let t2_ = Val::list(vec![__k(7), __k(8), __k(9), __k(10)]);
    let [t3_, t4_, t5_, t6_] = p::unpack::<4>(&t2_)?;
    __set(6, t3_);
    __set(7, t4_);
    __set(8, t5_);
    __set(9, t6_);
    __set(10, __k(11));
    __set(11, __k(12));
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::safe, Val::Int(0i64));
        ns.set(S::r#unsafe, Val::Int((-1i64)));
        ns.set(S::unknown, Val::None);
        let made = p::build_class("SafeUUID", "SafeUUID", __NAME, vec![__k(13)], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(14));
        ns.set(
            S::__init__,
            p::Func::plain(
                &UUID___init___7__D,
                UUID___init___7__v,
                vec![
                    Val::Unbound,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    p::attr(&__g(12)?, S::unknown)?,
                ],
            ),
        );
        ns.set(S::__getstate__, p::Func::plain(&UUID___getstate___31__D, UUID___getstate___31__v, vec![]));
        ns.set(S::__setstate__, p::Func::plain(&UUID___setstate___34__D, UUID___setstate___34__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&UUID___eq___35__D, UUID___eq___35__v, vec![]));
        ns.set(S::__lt__, p::Func::plain(&UUID___lt___36__D, UUID___lt___36__v, vec![]));
        ns.set(S::__gt__, p::Func::plain(&UUID___gt___37__D, UUID___gt___37__v, vec![]));
        ns.set(S::__le__, p::Func::plain(&UUID___le___38__D, UUID___le___38__v, vec![]));
        ns.set(S::__ge__, p::Func::plain(&UUID___ge___39__D, UUID___ge___39__v, vec![]));
        ns.set(S::__hash__, p::Func::plain(&UUID___hash___40__D, UUID___hash___40__v, vec![]));
        ns.set(S::__int__, p::Func::plain(&UUID___int___41__D, UUID___int___41__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&UUID___repr___42__D, UUID___repr___42__v, vec![]));
        ns.set(S::__setattr__, p::Func::plain(&UUID___setattr___43__D, UUID___setattr___43__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&UUID___str___44__D, UUID___str___44__v, vec![]));
        ns.set(
            S::bytes,
            p::functools::property(Args::from([p::Func::plain(&UUID_bytes_45__D, UUID_bytes_45__v, vec![])]))?,
        );
        ns.set(
            S::bytes_le,
            p::functools::property(Args::from([p::Func::plain(&UUID_bytes_le_46__D, UUID_bytes_le_46__v, vec![])]))?,
        );
        ns.set(
            S::fields,
            p::functools::property(Args::from([p::Func::plain(&UUID_fields_47__D, UUID_fields_47__v, vec![])]))?,
        );
        ns.set(
            S::time_low,
            p::functools::property(Args::from([p::Func::plain(&UUID_time_low_48__D, UUID_time_low_48__v, vec![])]))?,
        );
        ns.set(
            S::time_mid,
            p::functools::property(Args::from([p::Func::plain(&UUID_time_mid_49__D, UUID_time_mid_49__v, vec![])]))?,
        );
        ns.set(
            S::time_hi_version,
            p::functools::property(Args::from([p::Func::plain(
                &UUID_time_hi_version_50__D,
                UUID_time_hi_version_50__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::clock_seq_hi_variant,
            p::functools::property(Args::from([p::Func::plain(
                &UUID_clock_seq_hi_variant_51__D,
                UUID_clock_seq_hi_variant_51__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::clock_seq_low,
            p::functools::property(Args::from([p::Func::plain(
                &UUID_clock_seq_low_52__D,
                UUID_clock_seq_low_52__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::time,
            p::functools::property(Args::from([p::Func::plain(&UUID_time_53__D, UUID_time_53__v, vec![])]))?,
        );
        ns.set(
            S::clock_seq,
            p::functools::property(Args::from([p::Func::plain(&UUID_clock_seq_54__D, UUID_clock_seq_54__v, vec![])]))?,
        );
        ns.set(
            S::node,
            p::functools::property(Args::from([p::Func::plain(&UUID_node_55__D, UUID_node_55__v, vec![])]))?,
        );
        ns.set(S::hex, p::functools::property(Args::from([p::Func::plain(&UUID_hex_56__D, UUID_hex_56__v, vec![])]))?);
        ns.set(S::urn, p::functools::property(Args::from([p::Func::plain(&UUID_urn_57__D, UUID_urn_57__v, vec![])]))?);
        ns.set(
            S::variant,
            p::functools::property(Args::from([p::Func::plain(&UUID_variant_58__D, UUID_variant_58__v, vec![])]))?,
        );
        ns.set(
            S::version,
            p::functools::property(Args::from([p::Func::plain(&UUID_version_59__D, UUID_version_59__v, vec![])]))?,
        );
        let made = p::build_class("UUID", "UUID", __NAME, vec![], ns)?;
        made
    });
    let r117_: R<()> = 'try116_: {
        __set(14, __k(78));
        __set(15, p::t!('try116_, p::attr_or(&p::t!('try116_, __g(14)), S::generate_time_safe, Val::None)));
        __set(16, p::t!('try116_, p::attr_or(&p::t!('try116_, __g(14)), S::UuidCreate, Val::None)));
        __set(17, p::t!('try116_, p::attr(&p::t!('try116_, __g(14)), S::has_uuid_generate_time_safe)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r117_ {
        Ok(()) => {}
        Err(e118_) => {
            if e118_.is(T::ImportError) {
                __set(14, Val::None);
                __set(15, Val::None);
                __set(16, Val::None);
                __set(17, Val::None);
            } else {
                return Err(e118_);
            }
        }
    }
    if p::truthy(&__g(2)?)? {
        __set(18, Val::list(vec![_ip_getnode__f(), _ifconfig_getnode__f()]));
    } else {
        if p::eq_str(&__k(1), "darwin")? {
            __set(18, Val::list(vec![_ifconfig_getnode__f(), _arp_getnode__f(), _netstat_getnode__f()]));
        } else {
            if p::eq_str(&__k(1), "win32")? {
                __set(18, Val::list(vec![]));
            } else {
                if p::truthy(&__g(1)?)? {
                    __set(18, Val::list(vec![_netstat_getnode__f()]));
                } else {
                    __set(
                        18,
                        Val::list(vec![
                            _ifconfig_getnode__f(),
                            _ip_getnode__f(),
                            _arp_getnode__f(),
                            _netstat_getnode__f(),
                            _lanscan_getnode__f(),
                        ]),
                    );
                }
            }
        }
    }
    if p::eq_str(&__k(80), "posix")? {
        __set(19, p::add(&Val::list(vec![_unix_getnode__f()]), &__g(18)?)?);
    } else {
        if p::eq_str(&__k(80), "nt")? {
            __set(19, p::add(&Val::list(vec![_windll_getnode__f()]), &__g(18)?)?);
        } else {
            __set(19, __g(18)?);
        }
    }
    __set(20, Val::None);
    __set(21, Val::None);
    __set(22, p::call(&__g(13)?, Args::from([__k(103)]))?);
    __set(23, p::call(&__g(13)?, Args::from([__k(104)]))?);
    __set(24, p::call(&__g(13)?, Args::from([__k(105)]))?);
    __set(25, p::call(&__g(13)?, Args::from([__k(106)]))?);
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
pub fn g____author__() -> R {
    __g(0)
}
pub fn g___AIX() -> R {
    __g(1)
}
pub fn g___LINUX() -> R {
    __g(2)
}
pub fn g___platform_system() -> R {
    __g(3)
}
pub fn g___MAC_DELIM() -> R {
    __g(4)
}
pub fn g___MAC_OMITS_LEADING_ZEROES() -> R {
    __g(5)
}
pub fn g__RESERVED_NCS() -> R {
    __g(6)
}
pub fn g__RFC_4122() -> R {
    __g(7)
}
pub fn g__RESERVED_MICROSOFT() -> R {
    __g(8)
}
pub fn g__RESERVED_FUTURE() -> R {
    __g(9)
}
pub fn g__int_() -> R {
    __g(10)
}
pub fn g__bytes_() -> R {
    __g(11)
}
pub fn g__SafeUUID() -> R {
    __g(12)
}
pub fn g__UUID() -> R {
    __g(13)
}
pub fn g___uuid() -> R {
    __g(14)
}
pub fn g___generate_time_safe() -> R {
    __g(15)
}
pub fn g___UuidCreate() -> R {
    __g(16)
}
pub fn g___has_uuid_generate_time_safe() -> R {
    __g(17)
}
pub fn g___OS_GETTERS() -> R {
    __g(18)
}
pub fn g___GETTERS() -> R {
    __g(19)
}
pub fn g___node() -> R {
    __g(20)
}
pub fn g___last_timestamp() -> R {
    __g(21)
}
pub fn g__NAMESPACE_DNS() -> R {
    __g(22)
}
pub fn g__NAMESPACE_URL() -> R {
    __g(23)
}
pub fn g__NAMESPACE_OID() -> R {
    __g(24)
}
pub fn g__NAMESPACE_X500() -> R {
    __g(25)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "sys" => p::os::sys::module(),
        "Enum" => __k(13),
        "_simple_enum" => __k(107),
        "platform" => p::os::platform::module(),
        "_get_command_stdout" => _get_command_stdout__f(),
        "_is_universal" => _is_universal__f(),
        "_find_mac_near_keyword" => _find_mac_near_keyword__f(),
        "_parse_mac" => _parse_mac__f(),
        "_find_mac_under_heading" => _find_mac_under_heading__f(),
        "_ifconfig_getnode" => _ifconfig_getnode__f(),
        "_ip_getnode" => _ip_getnode__f(),
        "_arp_getnode" => _arp_getnode__f(),
        "_lanscan_getnode" => _lanscan_getnode__f(),
        "_netstat_getnode" => _netstat_getnode__f(),
        "_ipconfig_getnode" => _ipconfig_getnode__f(),
        "_netbios_getnode" => _netbios_getnode__f(),
        "_load_system_functions" => _load_system_functions__f(),
        "_unix_getnode" => _unix_getnode__f(),
        "_windll_getnode" => _windll_getnode__f(),
        "_random_getnode" => _random_getnode__f(),
        "getnode" => getnode__f(),
        "uuid1" => uuid1__f(),
        "uuid3" => uuid3__f(),
        "uuid4" => uuid4__f(),
        "uuid5" => uuid5__f(),
        "main" => main__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(48); static __K: p::Globals = p::Globals::new(108); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Ka-Ping Yee <ping@zesty.ca>"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::tuple([Val::str("win32"), Val::str("darwin"), Val::str("emscripten"), Val::str("wasi")]),
    || Val::str("AIX"),
    || Val::str("Linux"),
    || Val::bytes(b":"),
    || Val::bytes(b"."),
    || Val::str("reserved for NCS compatibility"),
    || Val::str("specified in RFC 4122"),
    || Val::str("reserved for Microsoft compatibility"),
    || Val::str("reserved for future definition"),
    || p::tval(T::Int),
    || p::tval(T::Bytes),
    || p::native_attr(&p::enums::module(), S::Enum),
    || Val::tuple([Val::str("int"), Val::str("is_safe"), Val::str("__weakref__")]),
    || Val::str("one of the hex, bytes, bytes_le, fields, or int arguments must be given"),
    || Val::str("urn:"),
    || Val::str(""),
    || Val::str("uuid:"),
    || Val::str("{}"),
    || Val::str("-"),
    || Val::str("badly formed hexadecimal UUID string"),
    || Val::str("bytes_le is not a 16-char string"),
    || Val::str("bytes is not a 16-char string"),
    || Val::str("fields is not a 6-tuple"),
    || Val::str("field 1 out of range (need a 32-bit value)"),
    || Val::str("field 2 out of range (need a 16-bit value)"),
    || Val::str("field 3 out of range (need a 16-bit value)"),
    || Val::str("field 4 out of range (need an 8-bit value)"),
    || Val::str("field 5 out of range (need an 8-bit value)"),
    || Val::str("field 6 out of range (need a 48-bit value)"),
    || Val::str("int is out of range (need a 128-bit value)"),
    || Val::str("illegal version number"),
    || p::tval(T::Object),
    || Val::str("int"),
    || Val::str("is_safe"),
    || Val::str("%s(%r)"),
    || Val::str("UUID objects are immutable"),
    || Val::str("%032x"),
    || Val::str("%s-%s-%s-%s-%s"),
    || p::tval(T::Property),
    || Val::str("urn:uuid:"),
    || p::native_attr(&p::os::module(), S::environ),
    || Val::str("PATH"),
    || p::native_attr(&p::os::module(), S::defpath),
    || p::native_attr(&p::os::module(), S::pathsep),
    || Val::str("/sbin"),
    || Val::str("/usr/sbin"),
    || Val::str("C"),
    || Val::str("LC_ALL"),
    || Val::tuple([Val::str("")]),
    || p::stub("subprocess.Popen"),
    || p::stub("subprocess.PIPE"),
    || p::stub("subprocess.DEVNULL"),
    || p::stub("subprocess.SubprocessError"),
    || Val::bytes(b""),
    || Val::bytes(b"0"),
    || Val::bytes(b"hwaddr"),
    || Val::bytes(b"ether"),
    || Val::bytes(b"address:"),
    || Val::bytes(b"lladdr"),
    || Val::tuple([Val::str(""), Val::str("-a"), Val::str("-av")]),
    || Val::str("ifconfig"),
    || Val::str("ip"),
    || Val::str("link"),
    || Val::bytes(b"link/ether"),
    || p::stub("socket"),
    || p::stub("socket.gethostbyname"),
    || p::stub("socket.gethostname"),
    || Val::str("arp"),
    || Val::str("-an"),
    || Val::str("(%s)"),
    || Val::str("lanscan"),
    || Val::str("-ai"),
    || Val::bytes(b"lan0"),
    || Val::str("netstat"),
    || Val::str("-ian"),
    || Val::bytes(b"Address"),
    || p::stub("_uuid"),
    || p::stub("random.getrandbits"),
    || p::native_attr(&p::os::module(), S::name),
    || Val::str("_random_getnode() returned invalid value: {}"),
    || Val::str("utf-8"),
    || Val::str("uuid1"),
    || Val::str("uuid3"),
    || Val::str("uuid4"),
    || Val::str("uuid5"),
    || Val::tuple([Val::str("uuid3"), Val::str("uuid5")]),
    || Val::str("@dns"),
    || Val::str("@url"),
    || Val::str("@oid"),
    || Val::str("@x500"),
    || p::stub("argparse.ArgumentParser"),
    || Val::str("Generates a uuid using the selected uuid function."),
    || Val::str("-u"),
    || Val::str("--uuid"),
    || Val::str("The function to use to generate the uuid. By default uuid4 function is used."),
    || Val::str("-n"),
    || Val::str("--namespace"),
    || {
        Val::str(
            "The namespace is a UUID, or '@ns' where 'ns' is a well-known predefined UUID addressed by namespace name. Such as @dns, @url, @oid, and @x500. Only required for uuid3/uuid5 functions.",
        )
    },
    || Val::str("-N"),
    || Val::str("--name"),
    || Val::str("The name used as part of generating the uuid. Only required for uuid3/uuid5 functions."),
    || Val::str("6ba7b810-9dad-11d1-80b4-00c04fd430c8"),
    || Val::str("6ba7b811-9dad-11d1-80b4-00c04fd430c8"),
    || Val::str("6ba7b812-9dad-11d1-80b4-00c04fd430c8"),
    || Val::str("6ba7b814-9dad-11d1-80b4-00c04fd430c8"),
    || p::native_attr(&p::enums::module(), S::_simple_enum),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__author__",
    "_AIX",
    "_LINUX",
    "_platform_system",
    "_MAC_DELIM",
    "_MAC_OMITS_LEADING_ZEROES",
    "RESERVED_NCS",
    "RFC_4122",
    "RESERVED_MICROSOFT",
    "RESERVED_FUTURE",
    "int_",
    "bytes_",
    "SafeUUID",
    "UUID",
    "_uuid",
    "_generate_time_safe",
    "_UuidCreate",
    "_has_uuid_generate_time_safe",
    "_OS_GETTERS",
    "_GETTERS",
    "_node",
    "_last_timestamp",
    "NAMESPACE_DNS",
    "NAMESPACE_URL",
    "NAMESPACE_OID",
    "NAMESPACE_X500",
    "_get_command_stdout",
    "_is_universal",
    "_find_mac_near_keyword",
    "_parse_mac",
    "_find_mac_under_heading",
    "_ifconfig_getnode",
    "_ip_getnode",
    "_arp_getnode",
    "_lanscan_getnode",
    "_netstat_getnode",
    "_ipconfig_getnode",
    "_netbios_getnode",
    "_load_system_functions",
    "_unix_getnode",
    "_windll_getnode",
    "_random_getnode",
    "getnode",
    "uuid1",
    "uuid3",
    "uuid4",
    "uuid5",
    "main",
];
pub fn UUID___init___7(
    mut self_: Val,
    mut hex: Val,
    mut bytes: Val,
    mut bytes_le: Val,
    mut fields: Val,
    mut int: Val,
    mut version: Val,
    mut is_safe: Val,
) -> R {
    let mut time_low = Val::Unbound;
    let mut time_mid = Val::Unbound;
    let mut time_hi_version = Val::Unbound;
    let mut clock_seq_hi_variant = Val::Unbound;
    let mut clock_seq_low = Val::Unbound;
    let mut node = Val::Unbound;
    let mut clock_seq = Val::Unbound;
    if p::ne(
        &p::call_method(
            &Val::list(vec![hex.clone(), bytes.clone(), bytes_le.clone(), fields.clone(), int.clone()]),
            S::count,
            Args::from([Val::None]),
        )?,
        4i64,
    )? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(15)]))?);
            return Err(e);
        }
    }
    if !hex.is_none() {
        hex = p::call_method(
            &p::call_method(&hex, S::replace, Args::from([__k(16), __k(17)]))?,
            S::replace,
            Args::from([__k(18), __k(17)]),
        )?;
        hex = p::call_method(
            &p::call_method(&hex, S::strip, Args::from([__k(19)]))?,
            S::replace,
            Args::from([__k(20), __k(17)]),
        )?;
        if p::ne(p::len(&hex)?, 32i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(21)]))?);
                return Err(e);
            }
        }
        int = p::call(&__g(10)?, Args::from([hex.clone(), Val::Int(16i64)]))?;
    }
    if !bytes_le.is_none() {
        if p::ne(p::len(&bytes_le)?, 16i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(22)]))?);
                return Err(e);
            }
        }
        bytes = p::add(
            &p::add(
                &p::add(
                    &p::slice(&bytes_le, &Val::Int(3i64), &Val::None, &Val::Int((-1i64)))?,
                    &p::slice(&bytes_le, &Val::Int(5i64), &Val::Int(3i64), &Val::Int((-1i64)))?,
                )?,
                &p::slice(&bytes_le, &Val::Int(7i64), &Val::Int(5i64), &Val::Int((-1i64)))?,
            )?,
            &p::slice(&bytes_le, &Val::Int(8i64), &Val::None, &Val::None)?,
        )?;
    }
    if !bytes.is_none() {
        if p::ne(p::len(&bytes)?, 16i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(23)]))?);
                return Err(e);
            }
        }
        if !p::isinstance(&bytes, &__g(11)?)? {
            return Err(p::raised(
                p::construct(T::AssertionError, Args::from([Val::Str(p::repr(&bytes)?)])).unwrap_or_else(|e| e.val()),
            ));
        }
        int = p::call_method(&__g(10)?, S::from_bytes, Args::from([bytes.clone()]))?;
    }
    if !fields.is_none() {
        if p::ne(p::len(&fields)?, 6i64)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(24)]))?);
                return Err(e);
            }
        }
        let t8_ = fields.clone();
        let [t9_, t10_, t11_, t12_, t13_, t14_] = p::unpack::<6>(&t8_)?;
        time_low = t9_;
        time_mid = t10_;
        time_hi_version = t11_;
        clock_seq_hi_variant = t12_;
        clock_seq_low = t13_;
        node = t14_;
        if !({
            let t15_ = 0i64;
            let t16_ = time_low.clone();
            if !p::le(t15_, &t16_)? { false } else { p::lt(&t16_, 4294967296i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(25)]))?);
                return Err(e);
            }
        }
        if !({
            let t17_ = 0i64;
            let t18_ = time_mid.clone();
            if !p::le(t17_, &t18_)? { false } else { p::lt(&t18_, 65536i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(26)]))?);
                return Err(e);
            }
        }
        if !({
            let t19_ = 0i64;
            let t20_ = time_hi_version.clone();
            if !p::le(t19_, &t20_)? { false } else { p::lt(&t20_, 65536i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(27)]))?);
                return Err(e);
            }
        }
        if !({
            let t21_ = 0i64;
            let t22_ = clock_seq_hi_variant.clone();
            if !p::le(t21_, &t22_)? { false } else { p::lt(&t22_, 256i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(28)]))?);
                return Err(e);
            }
        }
        if !({
            let t23_ = 0i64;
            let t24_ = clock_seq_low.clone();
            if !p::le(t23_, &t24_)? { false } else { p::lt(&t24_, 256i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(29)]))?);
                return Err(e);
            }
        }
        if !({
            let t25_ = 0i64;
            let t26_ = node.clone();
            if !p::le(t25_, &t26_)? { false } else { p::lt(&t26_, 281474976710656i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(30)]))?);
                return Err(e);
            }
        }
        clock_seq = p::bitor(&p::shl(&clock_seq_hi_variant, 8i64)?, &clock_seq_low)?;
        int = p::bitor(
            &p::bitor(
                &p::bitor(
                    &p::bitor(&p::shl(&time_low, 96i64)?, &p::shl(&time_mid, 80i64)?)?,
                    &p::shl(&time_hi_version, 64i64)?,
                )?,
                &p::shl(&clock_seq, 48i64)?,
            )?,
            &node,
        )?;
    }
    if !int.is_none() {
        if !({
            let t27_ = 0i64;
            let t28_ = int.clone();
            if !p::le(t27_, &t28_)? { false } else { p::lt(&t28_, &p::shl(1i64, 128i64)?)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(31)]))?);
                return Err(e);
            }
        }
    }
    if !version.is_none() {
        if !({
            let t29_ = 1i64;
            let t30_ = version.clone();
            if !p::le(t29_, &t30_)? { false } else { p::le(&t30_, 5i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(32)]))?);
                return Err(e);
            }
        }
        p::augment(p::Op::And, p::invert(&p::shl(49152i64, 48i64)?)?, &mut int)?;
        p::augment(p::Op::Or, p::shl(32768i64, 48i64)?, &mut int)?;
        p::augment(p::Op::And, p::invert(&p::shl(61440i64, 64i64)?)?, &mut int)?;
        p::augment(p::Op::Or, p::shl(&version, 76i64)?, &mut int)?;
    }
    p::call_method(&__k(33), S::__setattr__, Args::from([self_.clone(), __k(34), int.clone()]))?;
    p::call_method(&__k(33), S::__setattr__, Args::from([self_.clone(), __k(35), is_safe.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___init___7__v(a: &mut [Val]) -> R {
    UUID___init___7(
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
static UUID___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "UUID.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::hex, p::Kind::Normal),
        (S::bytes, p::Kind::Normal),
        (S::bytes_le, p::Kind::Normal),
        (S::fields, p::Kind::Normal),
        (S::int, p::Kind::Normal),
        (S::version, p::Kind::Normal),
        (S::is_safe, p::Kind::KeywordOnly),
    ],
};
pub fn UUID___getstate___31(mut self_: Val) -> R {
    let mut d = Val::Unbound;
    d = {
        let mut d32_ = p::Dict::with_capacity(1);
        d32_.insert(__k(34), p::attr(&self_, S::int)?)?;
        Val::dict(d32_)
    };
    if p::ne(&p::attr(&self_, S::is_safe)?, &p::attr(&__g(12)?, S::unknown)?)? {
        let t33_ = p::attr(&p::attr(&self_, S::is_safe)?, S::value)?;
        p::setitem(&d, &__k(35), t33_)?;
    }
    return Ok(d.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___getstate___31__v(a: &mut [Val]) -> R {
    UUID___getstate___31(std::mem::take(&mut a[0]))
}
static UUID___getstate___31__D: p::FnDef = p::FnDef {
    name: "__getstate__",
    qualname: "UUID.__getstate__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn UUID___setstate___34(mut self_: Val, mut state: Val) -> R {
    p::call_method(&__k(33), S::__setattr__, Args::from([self_.clone(), __k(34), p::getitem(&state, &__k(34))?]))?;
    p::call_method(
        &__k(33),
        S::__setattr__,
        Args::from([
            self_.clone(),
            __k(35),
            (if p::contains(&state, &__k(35))? {
                p::call(&__g(12)?, Args::from([p::getitem(&state, &__k(35))?]))?
            } else {
                p::attr(&__g(12)?, S::unknown)?
            }),
        ]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___setstate___34__v(a: &mut [Val]) -> R {
    UUID___setstate___34(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___setstate___34__D: p::FnDef = p::FnDef {
    name: "__setstate__",
    qualname: "UUID.__setstate__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::state, p::Kind::Normal)],
};
pub fn UUID___eq___35(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(13)?)? {
        return Ok(p::eq_v(&p::attr(&self_, S::int)?, &p::attr(&other, S::int)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___eq___35__v(a: &mut [Val]) -> R {
    UUID___eq___35(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___eq___35__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "UUID.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn UUID___lt___36(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(13)?)? {
        return Ok(p::lt_v(&p::attr(&self_, S::int)?, &p::attr(&other, S::int)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___lt___36__v(a: &mut [Val]) -> R {
    UUID___lt___36(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___lt___36__D: p::FnDef = p::FnDef {
    name: "__lt__",
    qualname: "UUID.__lt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn UUID___gt___37(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(13)?)? {
        return Ok(p::gt_v(&p::attr(&self_, S::int)?, &p::attr(&other, S::int)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___gt___37__v(a: &mut [Val]) -> R {
    UUID___gt___37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___gt___37__D: p::FnDef = p::FnDef {
    name: "__gt__",
    qualname: "UUID.__gt__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn UUID___le___38(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(13)?)? {
        return Ok(p::le_v(&p::attr(&self_, S::int)?, &p::attr(&other, S::int)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___le___38__v(a: &mut [Val]) -> R {
    UUID___le___38(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___le___38__D: p::FnDef = p::FnDef {
    name: "__le__",
    qualname: "UUID.__le__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn UUID___ge___39(mut self_: Val, mut other: Val) -> R {
    if p::isinstance(&other, &__g(13)?)? {
        return Ok(p::ge_v(&p::attr(&self_, S::int)?, &p::attr(&other, S::int)?)?);
    }
    return Ok(Val::NotImplemented);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___ge___39__v(a: &mut [Val]) -> R {
    UUID___ge___39(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static UUID___ge___39__D: p::FnDef = p::FnDef {
    name: "__ge__",
    qualname: "UUID.__ge__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn UUID___hash___40(mut self_: Val) -> R {
    return Ok(Val::Int(p::hash_of(&p::attr(&self_, S::int)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___hash___40__v(a: &mut [Val]) -> R {
    UUID___hash___40(std::mem::take(&mut a[0]))
}
static UUID___hash___40__D: p::FnDef =
    p::FnDef { name: "__hash__", qualname: "UUID.__hash__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID___int___41(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::int)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___int___41__v(a: &mut [Val]) -> R {
    UUID___int___41(std::mem::take(&mut a[0]))
}
static UUID___int___41__D: p::FnDef =
    p::FnDef { name: "__int__", qualname: "UUID.__int__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID___repr___42(mut self_: Val) -> R {
    return Ok(p::modulo(
        &__k(36),
        &Val::tuple([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, Val::Str(p::str(&self_)?)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___repr___42__v(a: &mut [Val]) -> R {
    UUID___repr___42(std::mem::take(&mut a[0]))
}
static UUID___repr___42__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "UUID.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID___setattr___43(mut self_: Val, mut name: Val, mut value: Val) -> R {
    {
        let e = p::raised(p::construct(T::TypeError, Args::from([__k(37)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___setattr___43__v(a: &mut [Val]) -> R {
    UUID___setattr___43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static UUID___setattr___43__D: p::FnDef = p::FnDef {
    name: "__setattr__",
    qualname: "UUID.__setattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn UUID___str___44(mut self_: Val) -> R {
    let mut hex = Val::Unbound;
    hex = p::modulo(&__k(38), &p::attr(&self_, S::int)?)?;
    return Ok(p::modulo(
        &__k(39),
        &Val::tuple([
            p::slice(&hex, &Val::None, &Val::Int(8i64), &Val::None)?,
            p::slice(&hex, &Val::Int(8i64), &Val::Int(12i64), &Val::None)?,
            p::slice(&hex, &Val::Int(12i64), &Val::Int(16i64), &Val::None)?,
            p::slice(&hex, &Val::Int(16i64), &Val::Int(20i64), &Val::None)?,
            p::slice(&hex, &Val::Int(20i64), &Val::None, &Val::None)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID___str___44__v(a: &mut [Val]) -> R {
    UUID___str___44(std::mem::take(&mut a[0]))
}
static UUID___str___44__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "UUID.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_bytes_45(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::int)?, S::to_bytes, Args::from([Val::Int(16i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_bytes_45__v(a: &mut [Val]) -> R {
    UUID_bytes_45(std::mem::take(&mut a[0]))
}
static UUID_bytes_45__D: p::FnDef =
    p::FnDef { name: "bytes", qualname: "UUID.bytes", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_bytes_le_46(mut self_: Val) -> R {
    let mut bytes = Val::Unbound;
    bytes = p::attr(&self_, S::bytes)?;
    return Ok(p::add(
        &p::add(
            &p::add(
                &p::slice(&bytes, &Val::Int(3i64), &Val::None, &Val::Int((-1i64)))?,
                &p::slice(&bytes, &Val::Int(5i64), &Val::Int(3i64), &Val::Int((-1i64)))?,
            )?,
            &p::slice(&bytes, &Val::Int(7i64), &Val::Int(5i64), &Val::Int((-1i64)))?,
        )?,
        &p::slice(&bytes, &Val::Int(8i64), &Val::None, &Val::None)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_bytes_le_46__v(a: &mut [Val]) -> R {
    UUID_bytes_le_46(std::mem::take(&mut a[0]))
}
static UUID_bytes_le_46__D: p::FnDef =
    p::FnDef { name: "bytes_le", qualname: "UUID.bytes_le", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_fields_47(mut self_: Val) -> R {
    return Ok(Val::tuple([
        p::attr(&self_, S::time_low)?,
        p::attr(&self_, S::time_mid)?,
        p::attr(&self_, S::time_hi_version)?,
        p::attr(&self_, S::clock_seq_hi_variant)?,
        p::attr(&self_, S::clock_seq_low)?,
        p::attr(&self_, S::node)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_fields_47__v(a: &mut [Val]) -> R {
    UUID_fields_47(std::mem::take(&mut a[0]))
}
static UUID_fields_47__D: p::FnDef =
    p::FnDef { name: "fields", qualname: "UUID.fields", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_time_low_48(mut self_: Val) -> R {
    return Ok(p::shr(&p::attr(&self_, S::int)?, 96i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_time_low_48__v(a: &mut [Val]) -> R {
    UUID_time_low_48(std::mem::take(&mut a[0]))
}
static UUID_time_low_48__D: p::FnDef =
    p::FnDef { name: "time_low", qualname: "UUID.time_low", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_time_mid_49(mut self_: Val) -> R {
    return Ok(p::bitand(&p::shr(&p::attr(&self_, S::int)?, 80i64)?, 65535i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_time_mid_49__v(a: &mut [Val]) -> R {
    UUID_time_mid_49(std::mem::take(&mut a[0]))
}
static UUID_time_mid_49__D: p::FnDef =
    p::FnDef { name: "time_mid", qualname: "UUID.time_mid", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_time_hi_version_50(mut self_: Val) -> R {
    return Ok(p::bitand(&p::shr(&p::attr(&self_, S::int)?, 64i64)?, 65535i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_time_hi_version_50__v(a: &mut [Val]) -> R {
    UUID_time_hi_version_50(std::mem::take(&mut a[0]))
}
static UUID_time_hi_version_50__D: p::FnDef = p::FnDef {
    name: "time_hi_version",
    qualname: "UUID.time_hi_version",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn UUID_clock_seq_hi_variant_51(mut self_: Val) -> R {
    return Ok(p::bitand(&p::shr(&p::attr(&self_, S::int)?, 56i64)?, 255i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_clock_seq_hi_variant_51__v(a: &mut [Val]) -> R {
    UUID_clock_seq_hi_variant_51(std::mem::take(&mut a[0]))
}
static UUID_clock_seq_hi_variant_51__D: p::FnDef = p::FnDef {
    name: "clock_seq_hi_variant",
    qualname: "UUID.clock_seq_hi_variant",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn UUID_clock_seq_low_52(mut self_: Val) -> R {
    return Ok(p::bitand(&p::shr(&p::attr(&self_, S::int)?, 48i64)?, 255i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_clock_seq_low_52__v(a: &mut [Val]) -> R {
    UUID_clock_seq_low_52(std::mem::take(&mut a[0]))
}
static UUID_clock_seq_low_52__D: p::FnDef = p::FnDef {
    name: "clock_seq_low",
    qualname: "UUID.clock_seq_low",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn UUID_time_53(mut self_: Val) -> R {
    return Ok(p::bitor(
        &p::bitor(
            &p::shl(&p::bitand(&p::attr(&self_, S::time_hi_version)?, 4095i64)?, 48i64)?,
            &p::shl(&p::attr(&self_, S::time_mid)?, 32i64)?,
        )?,
        &p::attr(&self_, S::time_low)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_time_53__v(a: &mut [Val]) -> R {
    UUID_time_53(std::mem::take(&mut a[0]))
}
static UUID_time_53__D: p::FnDef =
    p::FnDef { name: "time", qualname: "UUID.time", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_clock_seq_54(mut self_: Val) -> R {
    return Ok(p::bitor(
        &p::shl(&p::bitand(&p::attr(&self_, S::clock_seq_hi_variant)?, 63i64)?, 8i64)?,
        &p::attr(&self_, S::clock_seq_low)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_clock_seq_54__v(a: &mut [Val]) -> R {
    UUID_clock_seq_54(std::mem::take(&mut a[0]))
}
static UUID_clock_seq_54__D: p::FnDef =
    p::FnDef { name: "clock_seq", qualname: "UUID.clock_seq", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_node_55(mut self_: Val) -> R {
    return Ok(p::bitand(&p::attr(&self_, S::int)?, 281474976710655i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_node_55__v(a: &mut [Val]) -> R {
    UUID_node_55(std::mem::take(&mut a[0]))
}
static UUID_node_55__D: p::FnDef =
    p::FnDef { name: "node", qualname: "UUID.node", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_hex_56(mut self_: Val) -> R {
    return Ok(p::modulo(&__k(38), &p::attr(&self_, S::int)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_hex_56__v(a: &mut [Val]) -> R {
    UUID_hex_56(std::mem::take(&mut a[0]))
}
static UUID_hex_56__D: p::FnDef =
    p::FnDef { name: "hex", qualname: "UUID.hex", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_urn_57(mut self_: Val) -> R {
    return Ok(p::add(&__k(41), &Val::Str(p::str(&self_)?))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_urn_57__v(a: &mut [Val]) -> R {
    UUID_urn_57(std::mem::take(&mut a[0]))
}
static UUID_urn_57__D: p::FnDef =
    p::FnDef { name: "urn", qualname: "UUID.urn", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_variant_58(mut self_: Val) -> R {
    if !p::truthy(&p::bitand(&p::attr(&self_, S::int)?, &p::shl(32768i64, 48i64)?)?)? {
        return Ok(__g(6)?);
    } else {
        if !p::truthy(&p::bitand(&p::attr(&self_, S::int)?, 4611686018427387904i64)?)? {
            return Ok(__g(7)?);
        } else {
            if !p::truthy(&p::bitand(&p::attr(&self_, S::int)?, 2305843009213693952i64)?)? {
                return Ok(__g(8)?);
            } else {
                return Ok(__g(9)?);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_variant_58__v(a: &mut [Val]) -> R {
    UUID_variant_58(std::mem::take(&mut a[0]))
}
static UUID_variant_58__D: p::FnDef =
    p::FnDef { name: "variant", qualname: "UUID.variant", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn UUID_version_59(mut self_: Val) -> R {
    if p::eq(&p::attr(&self_, S::variant)?, &__g(7)?)? {
        return Ok(p::builtins::to_int(&p::bitand(&p::shr(&p::attr(&self_, S::int)?, 76i64)?, 15i64)?)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn UUID_version_59__v(a: &mut [Val]) -> R {
    UUID_version_59(std::mem::take(&mut a[0]))
}
static UUID_version_59__D: p::FnDef =
    p::FnDef { name: "version", qualname: "UUID.version", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _get_command_stdout(mut command: Val, mut args: Val) -> R {
    let mut path_dirs = Val::Unbound;
    let mut executable = Val::Unbound;
    let mut env = Val::Unbound;
    let mut proc = Val::Unbound;
    let mut stdout = Val::Unbound;
    let mut stderr = Val::Unbound;
    crate::shutil::__init()?;
    let r61_: R<()> = 'try60_: {
        path_dirs = p::t!('try60_, p::call_method(&p::t!('try60_, p::call_method(&__k(42), S::get, Args::from([__k(43), __k(44)]))), S::split, Args::from([__k(45)])));
        p::t!('try60_, p::call_method(&path_dirs, S::extend, Args::from([Val::list(vec![__k(46), __k(47)])])));
        executable = p::t!('try60_, crate::shutil::which(command.clone(), p::t!('try60_, crate::shutil::__default("which.mode")), p::t!('try60_, p::call_method(&__k(45), S::join, Args::from([path_dirs.clone()])))));
        if executable.is_none() {
            return Ok(Val::None);
        }
        env = p::t!('try60_, p::construct(T::Dict, Args::from([__k(42)])));
        let t63_ = __k(48);
        p::t!('try60_, p::setitem(&env, &__k(49), t63_));
        if p::t!('try60_, p::ne(&args, &__k(50))) {
            command = Val::tuple({
                let mut v64_: Vec<Val> = vec![];
                v64_.push(executable.clone());
                p::t!('try60_, p::extend_vec(&mut v64_, &args));
                v64_
            });
        } else {
            command = Val::tuple([executable.clone()]);
        }
        proc = p::t!('try60_, p::call(&__k(51), Args::from([command.clone()]).with(S::stdout, __k(52)).with(S::stderr, __k(53)).with(S::env, env.clone())));
        if !p::t!('try60_, p::truthy(&proc)) {
            return Ok(Val::None);
        }
        let t65_ = p::t!('try60_, p::call_method(&proc, S::communicate, Args::default()));
        let [t66_, t67_] = p::t!('try60_, p::unpack::<2>(&t65_));
        stdout = t66_;
        stderr = t67_;
        return Ok(p::t!('try60_, p::io::BytesIO(Args::from([stdout.clone()]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r61_ {
        Ok(()) => {}
        Err(e62_) => {
            if (e62_.is(T::OSError) || e62_.matches(&__k(54))?) {
                return Ok(Val::None);
            } else {
                return Err(e62_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_command_stdout__v(a: &mut [Val]) -> R {
    _get_command_stdout(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _get_command_stdout__D: p::FnDef = p::FnDef {
    name: "_get_command_stdout",
    qualname: "_get_command_stdout",
    module: __NAME,
    params: &[(S::command, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn _get_command_stdout__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&_get_command_stdout__D, _get_command_stdout__v, vec![]))
}
pub fn _is_universal(mut mac: Val) -> R {
    return Ok(Val::Bool(!p::truthy(&p::bitand(&mac, 2199023255552i64)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_universal__v(a: &mut [Val]) -> R {
    _is_universal(std::mem::take(&mut a[0]))
}
static _is_universal__D: p::FnDef =
    p::FnDef { name: "_is_universal", qualname: "_is_universal", module: __NAME, params: &[(S::mac, p::Kind::Normal)] };
pub fn _is_universal__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&_is_universal__D, _is_universal__v, vec![]))
}
pub fn _find_mac_near_keyword(mut command: Val, mut args: Val, mut keywords: Val, mut get_word_index: Val) -> R {
    let mut stdout = Val::Unbound;
    let mut first_local_mac = Val::Unbound;
    let mut line = Val::Unbound;
    let mut words = Val::Unbound;
    let mut i = Val::Unbound;
    let mut word = Val::Unbound;
    let mut mac = Val::Unbound;
    stdout = _get_command_stdout(command.clone(), Val::tuple(vec![args.clone()]))?;
    if stdout.is_none() {
        return Ok(Val::None);
    }
    first_local_mac = Val::None;
    let mut it68_ = p::iter(&stdout)?;
    'l70_: while let Some(t69_) = it68_.next()? {
        line = t69_;
        words = p::call_method(
            &p::call_method(&p::call_method(&line, S::lower, Args::default())?, S::rstrip, Args::default())?,
            S::split,
            Args::default(),
        )?;
        let mut it71_ = p::range_iter(&[Val::Int(p::len(&words)?)])?;
        'l73_: while let Some(t72_) = it71_.next()? {
            i = t72_;
            if p::contains(&keywords, &p::getitem(&words, &i)?)? {
                let r75_: R<()> = 'try74_: {
                    word = p::t!('try74_, p::getitem(&words, &p::t!('try74_, p::call(&get_word_index, Args::from([i.clone()])))));
                    mac = p::t!('try74_, p::construct(T::Int, Args::from([p::t!('try74_, p::call_method(&word, S::replace, Args::from([p::t!('try74_, __g(4)), __k(55)]))), Val::Int(16i64)])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r75_ {
                    Ok(()) => {
                        if p::truthy(&_is_universal(mac.clone())?)? {
                            return Ok(mac.clone());
                        }
                        first_local_mac = {
                            let t77_ = first_local_mac.clone();
                            if !p::truthy(&t77_)? { mac.clone() } else { t77_ }
                        };
                    }
                    Err(e76_) => {
                        if (e76_.is(T::ValueError) || e76_.is(T::IndexError)) {
                        } else {
                            return Err(e76_);
                        }
                    }
                }
            }
        }
    }
    return Ok({
        let t78_ = first_local_mac.clone();
        if !p::truthy(&t78_)? { Val::None } else { t78_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _find_mac_near_keyword__v(a: &mut [Val]) -> R {
    _find_mac_near_keyword(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _find_mac_near_keyword__D: p::FnDef = p::FnDef {
    name: "_find_mac_near_keyword",
    qualname: "_find_mac_near_keyword",
    module: __NAME,
    params: &[
        (S::command, p::Kind::Normal),
        (S::args, p::Kind::Normal),
        (S::keywords, p::Kind::Normal),
        (S::get_word_index, p::Kind::Normal),
    ],
};
pub fn _find_mac_near_keyword__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&_find_mac_near_keyword__D, _find_mac_near_keyword__v, vec![]))
}
pub fn _parse_mac(mut word: Val) -> R {
    let mut parts = Val::Unbound;
    let mut hexstr = Val::Unbound;
    parts = p::call_method(&word, S::split, Args::from([__g(4)?]))?;
    if p::ne(p::len(&parts)?, 6i64)? {
        return Ok(Val::None);
    }
    if p::truthy(&__g(5)?)? {
        if !'any80_: {
            let mut it81_ = p::iter(&parts)?;
            while let Some(t82_) = it81_.next()? {
                let mut part = Val::Unbound;
                part = t82_;
                if !({
                    let t83_ = 1i64;
                    let t84_ = p::len(&part)?;
                    if !p::le(t83_, t84_)? { false } else { p::le(t84_, 2i64)? }
                }) {
                    break 'any80_ false;
                }
            }
            true
        } {
            return Ok(Val::None);
        }
        hexstr = p::call_method(
            &__k(55),
            S::join,
            Args::from([Val::list({
                let mut v85_: Vec<Val> = vec![];
                let mut it86_ = p::iter(&parts)?;
                while let Some(t87_) = it86_.next()? {
                    let mut part = Val::Unbound;
                    part = t87_;
                    v85_.push(p::call_method(&part, S::rjust, Args::from([Val::Int(2i64), __k(56)]))?);
                }
                v85_
            })]),
        )?;
    } else {
        if !'any89_: {
            let mut it90_ = p::iter(&parts)?;
            while let Some(t91_) = it90_.next()? {
                let mut part = Val::Unbound;
                part = t91_;
                if !p::eq(p::len(&part)?, 2i64)? {
                    break 'any89_ false;
                }
            }
            true
        } {
            return Ok(Val::None);
        }
        hexstr = p::call_method(&__k(55), S::join, Args::from([parts.clone()]))?;
    }
    let r93_: R<()> = 'try92_: {
        return Ok(p::t!('try92_, p::construct(T::Int, Args::from([hexstr.clone(), Val::Int(16i64)]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r93_ {
        Ok(()) => {}
        Err(e94_) => {
            if e94_.is(T::ValueError) {
                return Ok(Val::None);
            } else {
                return Err(e94_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _parse_mac__v(a: &mut [Val]) -> R {
    _parse_mac(std::mem::take(&mut a[0]))
}
static _parse_mac__D: p::FnDef =
    p::FnDef { name: "_parse_mac", qualname: "_parse_mac", module: __NAME, params: &[(S::word, p::Kind::Normal)] };
pub fn _parse_mac__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_parse_mac__D, _parse_mac__v, vec![]))
}
pub fn _find_mac_under_heading(mut command: Val, mut args: Val, mut heading: Val) -> R {
    let mut stdout = Val::Unbound;
    let mut keywords = Val::Unbound;
    let mut column_index = Val::Unbound;
    let mut first_local_mac = Val::Unbound;
    let mut line = Val::Unbound;
    let mut words = Val::Unbound;
    let mut word = Val::Unbound;
    let mut mac = Val::Unbound;
    stdout = _get_command_stdout(command.clone(), Val::tuple(vec![args.clone()]))?;
    if stdout.is_none() {
        return Ok(Val::None);
    }
    keywords = p::call_method(
        &p::call_method(&p::call_method(&stdout, S::readline, Args::default())?, S::rstrip, Args::default())?,
        S::split,
        Args::default(),
    )?;
    let r96_: R<()> = 'try95_: {
        column_index = p::t!('try95_, p::call_method(&keywords, S::index, Args::from([heading.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r96_ {
        Ok(()) => {}
        Err(e97_) => {
            if e97_.is(T::ValueError) {
                return Ok(Val::None);
            } else {
                return Err(e97_);
            }
        }
    }
    first_local_mac = Val::None;
    let mut it98_ = p::iter(&stdout)?;
    'l100_: while let Some(t99_) = it98_.next()? {
        line = t99_;
        words = p::call_method(&p::call_method(&line, S::rstrip, Args::default())?, S::split, Args::default())?;
        let r102_: R<()> = 'try101_: {
            word = p::t!('try101_, p::getitem(&words, &column_index));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r102_ {
            Ok(()) => {}
            Err(e103_) => {
                if e103_.is(T::IndexError) {
                    continue 'l100_;
                } else {
                    return Err(e103_);
                }
            }
        }
        mac = _parse_mac(word.clone())?;
        if mac.is_none() {
            continue 'l100_;
        }
        if p::truthy(&_is_universal(mac.clone())?)? {
            return Ok(mac.clone());
        }
        if first_local_mac.is_none() {
            first_local_mac = mac.clone();
        }
    }
    return Ok(first_local_mac.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _find_mac_under_heading__v(a: &mut [Val]) -> R {
    _find_mac_under_heading(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _find_mac_under_heading__D: p::FnDef = p::FnDef {
    name: "_find_mac_under_heading",
    qualname: "_find_mac_under_heading",
    module: __NAME,
    params: &[(S::command, p::Kind::Normal), (S::args, p::Kind::Normal), (S::heading, p::Kind::Normal)],
};
pub fn _find_mac_under_heading__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&_find_mac_under_heading__D, _find_mac_under_heading__v, vec![]))
}
pub fn _ifconfig_getnode_lambda_107(mut i: Val) -> R {
    Ok(p::add(&i, 1i64)?)
}
fn _ifconfig_getnode_lambda_107__v(a: &mut [Val]) -> R {
    _ifconfig_getnode_lambda_107(std::mem::take(&mut a[0]))
}
static _ifconfig_getnode_lambda_107__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_ifconfig_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _ifconfig_getnode() -> R {
    let mut keywords = Val::Unbound;
    let mut args = Val::Unbound;
    let mut mac = Val::Unbound;
    keywords = Val::tuple([__k(57), __k(58), __k(59), __k(60)]);
    let mut it104_ = p::iter(&__k(61))?;
    'l106_: while let Some(t105_) = it104_.next()? {
        args = t105_;
        mac = _find_mac_near_keyword(
            __k(62),
            args.clone(),
            keywords.clone(),
            p::Func::plain(&_ifconfig_getnode_lambda_107__D, _ifconfig_getnode_lambda_107__v, vec![]),
        )?;
        if p::truthy(&mac)? {
            return Ok(mac.clone());
        }
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ifconfig_getnode__v(a: &mut [Val]) -> R {
    _ifconfig_getnode()
}
static _ifconfig_getnode__D: p::FnDef =
    p::FnDef { name: "_ifconfig_getnode", qualname: "_ifconfig_getnode", module: __NAME, params: &[] };
pub fn _ifconfig_getnode__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&_ifconfig_getnode__D, _ifconfig_getnode__v, vec![]))
}
pub fn _ip_getnode_lambda_108(mut i: Val) -> R {
    Ok(p::add(&i, 1i64)?)
}
fn _ip_getnode_lambda_108__v(a: &mut [Val]) -> R {
    _ip_getnode_lambda_108(std::mem::take(&mut a[0]))
}
static _ip_getnode_lambda_108__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_ip_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _ip_getnode() -> R {
    let mut mac = Val::Unbound;
    mac = _find_mac_near_keyword(
        __k(63),
        __k(64),
        Val::list(vec![__k(65)]),
        p::Func::plain(&_ip_getnode_lambda_108__D, _ip_getnode_lambda_108__v, vec![]),
    )?;
    if p::truthy(&mac)? {
        return Ok(mac.clone());
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ip_getnode__v(a: &mut [Val]) -> R {
    _ip_getnode()
}
static _ip_getnode__D: p::FnDef =
    p::FnDef { name: "_ip_getnode", qualname: "_ip_getnode", module: __NAME, params: &[] };
pub fn _ip_getnode__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_ip_getnode__D, _ip_getnode__v, vec![]))
}
pub fn _arp_getnode_lambda_112(mut i: Val) -> R {
    Ok(Val::Int((-1i64)))
}
fn _arp_getnode_lambda_112__v(a: &mut [Val]) -> R {
    _arp_getnode_lambda_112(std::mem::take(&mut a[0]))
}
static _arp_getnode_lambda_112__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_arp_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _arp_getnode_lambda_113(mut i: Val) -> R {
    Ok(p::add(&i, 1i64)?)
}
fn _arp_getnode_lambda_113__v(a: &mut [Val]) -> R {
    _arp_getnode_lambda_113(std::mem::take(&mut a[0]))
}
static _arp_getnode_lambda_113__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_arp_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _arp_getnode_lambda_114(mut i: Val) -> R {
    Ok(p::add(&i, 2i64)?)
}
fn _arp_getnode_lambda_114__v(a: &mut [Val]) -> R {
    _arp_getnode_lambda_114(std::mem::take(&mut a[0]))
}
static _arp_getnode_lambda_114__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_arp_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _arp_getnode() -> R {
    let mut ip_addr = Val::Unbound;
    let mut mac = Val::Unbound;
    if !p::has_attr(&__k(66), S::gethostbyname)? {
        return Ok(Val::None);
    }
    let r110_: R<()> = 'try109_: {
        ip_addr = p::t!('try109_, p::call(&__k(67), Args::from([p::t!('try109_, p::call(&__k(68), Args::default()))])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r110_ {
        Ok(()) => {}
        Err(e111_) => {
            if e111_.is(T::OSError) {
                return Ok(Val::None);
            } else {
                return Err(e111_);
            }
        }
    }
    mac = _find_mac_near_keyword(
        __k(69),
        __k(70),
        Val::list(vec![p::os::fsencode(Args::from([ip_addr.clone()]))?]),
        p::Func::plain(&_arp_getnode_lambda_112__D, _arp_getnode_lambda_112__v, vec![]),
    )?;
    if p::truthy(&mac)? {
        return Ok(mac.clone());
    }
    mac = _find_mac_near_keyword(
        __k(69),
        __k(70),
        Val::list(vec![p::os::fsencode(Args::from([ip_addr.clone()]))?]),
        p::Func::plain(&_arp_getnode_lambda_113__D, _arp_getnode_lambda_113__v, vec![]),
    )?;
    if p::truthy(&mac)? {
        return Ok(mac.clone());
    }
    mac = _find_mac_near_keyword(
        __k(69),
        __k(70),
        Val::list(vec![p::os::fsencode(Args::from([p::modulo(&__k(71), &ip_addr)?]))?]),
        p::Func::plain(&_arp_getnode_lambda_114__D, _arp_getnode_lambda_114__v, vec![]),
    )?;
    if p::truthy(&mac)? {
        return Ok(mac.clone());
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _arp_getnode__v(a: &mut [Val]) -> R {
    _arp_getnode()
}
static _arp_getnode__D: p::FnDef =
    p::FnDef { name: "_arp_getnode", qualname: "_arp_getnode", module: __NAME, params: &[] };
pub fn _arp_getnode__f() -> Val {
    p::cached(&__G, 33, || p::Func::plain(&_arp_getnode__D, _arp_getnode__v, vec![]))
}
pub fn _lanscan_getnode_lambda_115(mut i: Val) -> R {
    Ok(Val::Int(0i64))
}
fn _lanscan_getnode_lambda_115__v(a: &mut [Val]) -> R {
    _lanscan_getnode_lambda_115(std::mem::take(&mut a[0]))
}
static _lanscan_getnode_lambda_115__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "_lanscan_getnode.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::i, p::Kind::Normal)],
};
pub fn _lanscan_getnode() -> R {
    return Ok(_find_mac_near_keyword(
        __k(72),
        __k(73),
        Val::list(vec![__k(74)]),
        p::Func::plain(&_lanscan_getnode_lambda_115__D, _lanscan_getnode_lambda_115__v, vec![]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _lanscan_getnode__v(a: &mut [Val]) -> R {
    _lanscan_getnode()
}
static _lanscan_getnode__D: p::FnDef =
    p::FnDef { name: "_lanscan_getnode", qualname: "_lanscan_getnode", module: __NAME, params: &[] };
pub fn _lanscan_getnode__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&_lanscan_getnode__D, _lanscan_getnode__v, vec![]))
}
pub fn _netstat_getnode() -> R {
    return Ok(_find_mac_under_heading(__k(75), __k(76), __k(77))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _netstat_getnode__v(a: &mut [Val]) -> R {
    _netstat_getnode()
}
static _netstat_getnode__D: p::FnDef =
    p::FnDef { name: "_netstat_getnode", qualname: "_netstat_getnode", module: __NAME, params: &[] };
pub fn _netstat_getnode__f() -> Val {
    p::cached(&__G, 35, || p::Func::plain(&_netstat_getnode__D, _netstat_getnode__v, vec![]))
}
pub fn _ipconfig_getnode() -> R {
    return Ok(_windll_getnode()?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ipconfig_getnode__v(a: &mut [Val]) -> R {
    _ipconfig_getnode()
}
static _ipconfig_getnode__D: p::FnDef =
    p::FnDef { name: "_ipconfig_getnode", qualname: "_ipconfig_getnode", module: __NAME, params: &[] };
pub fn _ipconfig_getnode__f() -> Val {
    p::cached(&__G, 36, || p::Func::plain(&_ipconfig_getnode__D, _ipconfig_getnode__v, vec![]))
}
pub fn _netbios_getnode() -> R {
    return Ok(_windll_getnode()?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _netbios_getnode__v(a: &mut [Val]) -> R {
    _netbios_getnode()
}
static _netbios_getnode__D: p::FnDef =
    p::FnDef { name: "_netbios_getnode", qualname: "_netbios_getnode", module: __NAME, params: &[] };
pub fn _netbios_getnode__f() -> Val {
    p::cached(&__G, 37, || p::Func::plain(&_netbios_getnode__D, _netbios_getnode__v, vec![]))
}
pub fn _load_system_functions() -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _load_system_functions__v(a: &mut [Val]) -> R {
    _load_system_functions()
}
static _load_system_functions__D: p::FnDef =
    p::FnDef { name: "_load_system_functions", qualname: "_load_system_functions", module: __NAME, params: &[] };
pub fn _load_system_functions__f() -> Val {
    p::cached(&__G, 38, || p::Func::plain(&_load_system_functions__D, _load_system_functions__v, vec![]))
}
pub fn _unix_getnode() -> R {
    let mut uuid_time = Val::Unbound;
    let mut __ = Val::Unbound;
    if p::truthy(&__g(15)?)? {
        let t119_ = p::call(&__g(15)?, Args::default())?;
        let [t120_, t121_] = p::unpack::<2>(&t119_)?;
        uuid_time = t120_;
        __ = t121_;
        return Ok(p::attr(&p::call(&__g(13)?, Args::default().with(S::bytes, uuid_time.clone()))?, S::node)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unix_getnode__v(a: &mut [Val]) -> R {
    _unix_getnode()
}
static _unix_getnode__D: p::FnDef =
    p::FnDef { name: "_unix_getnode", qualname: "_unix_getnode", module: __NAME, params: &[] };
pub fn _unix_getnode__f() -> Val {
    p::cached(&__G, 39, || p::Func::plain(&_unix_getnode__D, _unix_getnode__v, vec![]))
}
pub fn _windll_getnode() -> R {
    let mut uuid_bytes = Val::Unbound;
    if p::truthy(&__g(16)?)? {
        uuid_bytes = p::call(&__g(16)?, Args::default())?;
        return Ok(p::attr(&p::call(&__g(13)?, Args::default().with(S::bytes_le, uuid_bytes.clone()))?, S::node)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _windll_getnode__v(a: &mut [Val]) -> R {
    _windll_getnode()
}
static _windll_getnode__D: p::FnDef =
    p::FnDef { name: "_windll_getnode", qualname: "_windll_getnode", module: __NAME, params: &[] };
pub fn _windll_getnode__f() -> Val {
    p::cached(&__G, 40, || p::Func::plain(&_windll_getnode__D, _windll_getnode__v, vec![]))
}
pub fn _random_getnode() -> R {
    return Ok(p::bitor(&p::call(&__k(79), Args::from([Val::Int(48i64)]))?, 1099511627776i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _random_getnode__v(a: &mut [Val]) -> R {
    _random_getnode()
}
static _random_getnode__D: p::FnDef =
    p::FnDef { name: "_random_getnode", qualname: "_random_getnode", module: __NAME, params: &[] };
pub fn _random_getnode__f() -> Val {
    p::cached(&__G, 41, || p::Func::plain(&_random_getnode__D, _random_getnode__v, vec![]))
}
pub fn getnode() -> R {
    let mut getter = Val::Unbound;
    if !__g(20)?.is_none() {
        return Ok(__g(20)?);
    }
    let mut it122_ = p::iter(&p::add(&__g(19)?, &Val::list(vec![_random_getnode__f()]))?)?;
    'l124_: while let Some(t123_) = it122_.next()? {
        getter = t123_;
        let r126_: R<()> = 'try125_: {
            __set(20, p::t!('try125_, p::call(&getter, Args::default())));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r126_ {
            Ok(()) => {}
            Err(e127_) => {
                continue 'l124_;
            }
        }
        if (!__g(20)?.is_none()
            && ({
                let t128_ = 0i64;
                let t129_ = __g(20)?;
                if !p::le(t128_, &t129_)? { false } else { p::lt(&t129_, 281474976710656i64)? }
            }))
        {
            return Ok(__g(20)?);
        }
    }
    if !false {
        return Err(p::raised(
            p::construct(T::AssertionError, Args::from([p::call_method(&__k(81), S::format, Args::from([__g(20)?]))?]))
                .unwrap_or_else(|e| e.val()),
        ));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getnode__v(a: &mut [Val]) -> R {
    getnode()
}
static getnode__D: p::FnDef = p::FnDef { name: "getnode", qualname: "getnode", module: __NAME, params: &[] };
pub fn getnode__f() -> Val {
    p::cached(&__G, 42, || p::Func::plain(&getnode__D, getnode__v, vec![]))
}
pub fn uuid1(mut node: Val, mut clock_seq: Val) -> R {
    let mut uuid_time = Val::Unbound;
    let mut safely_generated = Val::Unbound;
    let mut is_safe = Val::Unbound;
    let mut nanoseconds = Val::Unbound;
    let mut timestamp = Val::Unbound;
    let mut time_low = Val::Unbound;
    let mut time_mid = Val::Unbound;
    let mut time_hi_version = Val::Unbound;
    let mut clock_seq_low = Val::Unbound;
    let mut clock_seq_hi_variant = Val::Unbound;
    if (!__g(15)?.is_none()
        && ({
            let t130_ = node.clone();
            let t131_ = clock_seq.clone();
            if !p::same(&t130_, &t131_) { false } else { t131_.is_none() }
        }))
    {
        let t132_ = p::call(&__g(15)?, Args::default())?;
        let [t133_, t134_] = p::unpack::<2>(&t132_)?;
        uuid_time = t133_;
        safely_generated = t134_;
        let r136_: R<()> = 'try135_: {
            is_safe = p::t!('try135_, p::call(&p::t!('try135_, __g(12)), Args::from([safely_generated.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r136_ {
            Ok(()) => {}
            Err(e137_) => {
                if e137_.is(T::ValueError) {
                    is_safe = p::attr(&__g(12)?, S::unknown)?;
                } else {
                    return Err(e137_);
                }
            }
        }
        return Ok(p::call(
            &__g(13)?,
            Args::default().with(S::bytes, uuid_time.clone()).with(S::is_safe, is_safe.clone()),
        )?);
    }
    nanoseconds = p::time::time_ns(Args::default())?;
    timestamp = p::add(&p::floordiv(&nanoseconds, 100i64)?, 122192928000000000i64)?;
    if (!__g(21)?.is_none() && p::le(&timestamp, &__g(21)?)?) {
        timestamp = p::add(&__g(21)?, 1i64)?;
    }
    __set(21, timestamp.clone());
    if clock_seq.is_none() {
        clock_seq = p::call(&__k(79), Args::from([Val::Int(14i64)]))?;
    }
    time_low = p::bitand(&timestamp, 4294967295i64)?;
    time_mid = p::bitand(&p::shr(&timestamp, 32i64)?, 65535i64)?;
    time_hi_version = p::bitand(&p::shr(&timestamp, 48i64)?, 4095i64)?;
    clock_seq_low = p::bitand(&clock_seq, 255i64)?;
    clock_seq_hi_variant = p::bitand(&p::shr(&clock_seq, 8i64)?, 63i64)?;
    if node.is_none() {
        node = getnode()?;
    }
    return Ok(p::call(
        &__g(13)?,
        Args::default()
            .with(
                S::fields,
                Val::tuple([
                    time_low.clone(),
                    time_mid.clone(),
                    time_hi_version.clone(),
                    clock_seq_hi_variant.clone(),
                    clock_seq_low.clone(),
                    node.clone(),
                ]),
            )
            .with(S::version, Val::Int(1i64)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn uuid1__v(a: &mut [Val]) -> R {
    uuid1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static uuid1__D: p::FnDef = p::FnDef {
    name: "uuid1",
    qualname: "uuid1",
    module: __NAME,
    params: &[(S::node, p::Kind::Normal), (S::clock_seq, p::Kind::Normal)],
};
pub fn uuid1__f() -> Val {
    p::cached(&__G, 43, || p::Func::plain(&uuid1__D, uuid1__v, vec![Val::None, Val::None]))
}
pub fn uuid3(mut namespace: Val, mut name: Val) -> R {
    let mut digest = Val::Unbound;
    if p::is_a(&name, T::Str) {
        name = p::construct(T::Bytes, Args::from([name.clone(), __k(82)]))?;
    }
    digest = p::call_method(
        &p::hashlib::md5(
            Args::from([p::add(&p::attr(&namespace, S::bytes)?, &name)?]).with(S::usedforsecurity, Val::Bool(false)),
        )?,
        S::digest,
        Args::default(),
    )?;
    return Ok(p::call(
        &__g(13)?,
        Args::default()
            .with(S::bytes, p::slice(&digest, &Val::None, &Val::Int(16i64), &Val::None)?)
            .with(S::version, Val::Int(3i64)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn uuid3__v(a: &mut [Val]) -> R {
    uuid3(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static uuid3__D: p::FnDef = p::FnDef {
    name: "uuid3",
    qualname: "uuid3",
    module: __NAME,
    params: &[(S::namespace, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn uuid3__f() -> Val {
    p::cached(&__G, 44, || p::Func::plain(&uuid3__D, uuid3__v, vec![]))
}
pub fn uuid4() -> R {
    return Ok(p::call(
        &__g(13)?,
        Args::default().with(S::bytes, p::os::urandom(Args::from([Val::Int(16i64)]))?).with(S::version, Val::Int(4i64)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn uuid4__v(a: &mut [Val]) -> R {
    uuid4()
}
static uuid4__D: p::FnDef = p::FnDef { name: "uuid4", qualname: "uuid4", module: __NAME, params: &[] };
pub fn uuid4__f() -> Val {
    p::cached(&__G, 45, || p::Func::plain(&uuid4__D, uuid4__v, vec![]))
}
pub fn uuid5(mut namespace: Val, mut name: Val) -> R {
    let mut hash = Val::Unbound;
    if p::is_a(&name, T::Str) {
        name = p::construct(T::Bytes, Args::from([name.clone(), __k(82)]))?;
    }
    hash = p::call_method(
        &p::hashlib::sha1(Args::from([p::add(&p::attr(&namespace, S::bytes)?, &name)?]))?,
        S::digest,
        Args::default(),
    )?;
    return Ok(p::call(
        &__g(13)?,
        Args::default()
            .with(S::bytes, p::slice(&hash, &Val::None, &Val::Int(16i64), &Val::None)?)
            .with(S::version, Val::Int(5i64)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn uuid5__v(a: &mut [Val]) -> R {
    uuid5(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static uuid5__D: p::FnDef = p::FnDef {
    name: "uuid5",
    qualname: "uuid5",
    module: __NAME,
    params: &[(S::namespace, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn uuid5__f() -> Val {
    p::cached(&__G, 46, || p::Func::plain(&uuid5__D, uuid5__v, vec![]))
}
pub fn main() -> R {
    let mut uuid_funcs = Val::Unbound;
    let mut uuid_namespace_funcs = Val::Unbound;
    let mut namespaces = Val::Unbound;
    let mut parser = Val::Unbound;
    let mut args = Val::Unbound;
    let mut uuid_func = Val::Unbound;
    let mut namespace = Val::Unbound;
    let mut name = Val::Unbound;
    uuid_funcs = {
        let mut d138_ = p::Dict::with_capacity(4);
        d138_.insert(__k(83), uuid1__f())?;
        d138_.insert(__k(84), uuid3__f())?;
        d138_.insert(__k(85), uuid4__f())?;
        d138_.insert(__k(86), uuid5__f())?;
        Val::dict(d138_)
    };
    uuid_namespace_funcs = __k(87);
    namespaces = {
        let mut d139_ = p::Dict::with_capacity(4);
        d139_.insert(__k(88), __g(22)?)?;
        d139_.insert(__k(89), __g(23)?)?;
        d139_.insert(__k(90), __g(24)?)?;
        d139_.insert(__k(91), __g(25)?)?;
        Val::dict(d139_)
    };
    parser = p::call(&__k(92), Args::default().with(S::description, __k(93)))?;
    p::call_method(
        &parser,
        S::add_argument,
        Args::from([__k(94), __k(95)])
            .with(S::choices, p::call_method(&uuid_funcs, S::keys, Args::default())?)
            .with(S::default, __k(85))
            .with(S::help, __k(96)),
    )?;
    p::call_method(&parser, S::add_argument, Args::from([__k(97), __k(98)]).with(S::help, __k(99)))?;
    p::call_method(&parser, S::add_argument, Args::from([__k(100), __k(101)]).with(S::help, __k(102)))?;
    args = p::call_method(&parser, S::parse_args, Args::default())?;
    uuid_func = p::getitem(&uuid_funcs, &p::attr(&args, S::uuid)?)?;
    namespace = p::attr(&args, S::namespace)?;
    name = p::attr(&args, S::name)?;
    if p::contains(&uuid_namespace_funcs, &p::attr(&args, S::uuid)?)? {
        if (!p::truthy(&namespace)? || !p::truthy(&name)?) {
            p::call_method(
                &parser,
                S::error,
                Args::from([{
                    let mut s140_ = String::new();
                    s140_.push_str("Incorrect number of arguments. ");
                    p::piece(&mut s140_, &p::attr(&args, S::uuid)?, ' ', "")?;
                    s140_.push_str(" requires a namespace and a name. Run 'python -m uuid -h' for more information.");
                    Val::str(s140_)
                }]),
            )?;
        }
        namespace = (if p::contains(&namespaces, &namespace)? {
            p::getitem(&namespaces, &namespace)?
        } else {
            p::call(&__g(13)?, Args::from([namespace.clone()]))?
        });
        p::builtins::print(Args::from([p::call(&uuid_func, Args::from([namespace.clone(), name.clone()]))?]))?;
    } else {
        p::builtins::print(Args::from([p::call(&uuid_func, Args::default())?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn main__v(a: &mut [Val]) -> R {
    main()
}
static main__D: p::FnDef = p::FnDef { name: "main", qualname: "main", module: __NAME, params: &[] };
pub fn main__f() -> Val {
    p::cached(&__G, 47, || p::Func::plain(&main__D, main__v, vec![]))
}
