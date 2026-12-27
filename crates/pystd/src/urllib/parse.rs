//! `urllib.parse`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "urllib.parse";
fn __part0() -> R<()> {
    crate::ipaddress::__init()?;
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
        ]),
    );
    __set(
        1,
        Val::list(vec![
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
            __k(37),
            __k(38),
            __k(39),
            __k(40),
        ]),
    );
    __set(
        2,
        Val::list(vec![
            __k(21),
            __k(22),
            __k(23),
            __k(24),
            __k(25),
            __k(41),
            __k(26),
            __k(27),
            __k(28),
            __k(31),
            __k(29),
            __k(30),
            __k(42),
            __k(32),
            __k(33),
            __k(34),
            __k(35),
            __k(43),
            __k(37),
            __k(38),
            __k(36),
            __k(44),
            __k(45),
            __k(46),
            __k(39),
            __k(40),
            __k(47),
        ]),
    );
    __set(
        3,
        Val::list(vec![
            __k(21),
            __k(22),
            __k(48),
            __k(32),
            __k(23),
            __k(26),
            __k(29),
            __k(30),
            __k(33),
            __k(34),
            __k(35),
            __k(49),
            __k(50),
            __k(31),
            __k(36),
            __k(51),
        ]),
    );
    __set(4, Val::list(vec![__k(24), __k(48), __k(52), __k(53), __k(41), __k(27), __k(26), __k(42), __k(49), __k(50)]));
    __set(
        5,
        Val::list(vec![
            __k(21),
            __k(23),
            __k(27),
            __k(26),
            __k(29),
            __k(30),
            __k(31),
            __k(24),
            __k(33),
            __k(34),
            __k(35),
            __k(49),
            __k(50),
        ]),
    );
    __set(
        6,
        Val::list(vec![
            __k(21),
            __k(22),
            __k(48),
            __k(23),
            __k(24),
            __k(53),
            __k(25),
            __k(27),
            __k(29),
            __k(30),
            __k(42),
            __k(28),
            __k(32),
        ]),
    );
    __set(7, __k(54));
    __set(8, __k(55));
    __set(9, Val::list(vec![__k(56), __k(57), __k(58)]));
    __set(10, __k(59));
    __set(11, __k(60));
    __set(41, __g(10)?);
    __set(42, __g(11)?);
    __set(44, __g(10)?);
    __set(45, __g(11)?);
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(
            S::encode,
            p::Func::plain(
                &_ResultMixinStr_encode_7__D,
                _ResultMixinStr_encode_7__v,
                vec![Val::Unbound, __k(59), __k(60)],
            ),
        );
        let made = p::build_class("_ResultMixinStr", "_ResultMixinStr", __NAME, vec![__k(62)], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(
            S::decode,
            p::Func::plain(
                &_ResultMixinBytes_decode_13__D,
                _ResultMixinBytes_decode_13__v,
                vec![Val::Unbound, __k(59), __k(60)],
            ),
        );
        let made = p::build_class("_ResultMixinBytes", "_ResultMixinBytes", __NAME, vec![__k(62)], ns)?;
        made
    });
    __set(14, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(
            S::username,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBase_username_19__D,
                _NetlocResultMixinBase_username_19__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::password,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBase_password_20__D,
                _NetlocResultMixinBase_password_20__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::hostname,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBase_hostname_21__D,
                _NetlocResultMixinBase_hostname_21__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::port,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBase_port_26__D,
                _NetlocResultMixinBase_port_26__v,
                vec![],
            )]))?,
        );
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(68)]))?);
        let made = p::build_class("_NetlocResultMixinBase", "_NetlocResultMixinBase", __NAME, vec![__k(62)], ns)?;
        made
    });
    __set(15, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(
            S::_userinfo,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinStr__userinfo_30__D,
                _NetlocResultMixinStr__userinfo_30__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_hostinfo,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinStr__hostinfo_40__D,
                _NetlocResultMixinStr__hostinfo_40__v,
                vec![],
            )]))?,
        );
        let made =
            p::build_class("_NetlocResultMixinStr", "_NetlocResultMixinStr", __NAME, vec![__g(14)?, __g(12)?], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(
            S::_userinfo,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBytes__userinfo_61__D,
                _NetlocResultMixinBytes__userinfo_61__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::_hostinfo,
            p::functools::property(Args::from([p::Func::plain(
                &_NetlocResultMixinBytes__hostinfo_71__D,
                _NetlocResultMixinBytes__hostinfo_71__v,
                vec![],
            )]))?,
        );
        let made =
            p::build_class("_NetlocResultMixinBytes", "_NetlocResultMixinBytes", __NAME, vec![__g(14)?, __g(13)?], ns)?;
        made
    });
    __set(17, p::collections::namedtuple(Args::from([__k(15), __k(77)]))?);
    __set(18, p::collections::namedtuple(Args::from([__k(17), __k(78)]))?);
    __set(19, p::collections::namedtuple(Args::from([__k(16), __k(79)]))?);
    let t92_ = __k(80);
    p::set_attr(&__g(17)?, S::__doc__, t92_)?;
    let t93_ = __k(81);
    p::set_attr(&p::attr(&__g(17)?, S::url)?, S::__doc__, t93_)?;
    let t94_ = __k(82);
    p::set_attr(&p::attr(&__g(17)?, S::fragment)?, S::__doc__, t94_)?;
    let t95_ = __k(83);
    p::set_attr(&__g(18)?, S::__doc__, t95_)?;
    let t96_ = __k(84);
    p::set_attr(&p::attr(&__g(18)?, S::scheme)?, S::__doc__, t96_)?;
    let t97_ = __k(85);
    p::set_attr(&p::attr(&__g(18)?, S::netloc)?, S::__doc__, t97_)?;
    let t98_ = __k(86);
    p::set_attr(&p::attr(&__g(18)?, S::path)?, S::__doc__, t98_)?;
    let t99_ = __k(87);
    p::set_attr(&p::attr(&__g(18)?, S::query)?, S::__doc__, t99_)?;
    let t100_ = __k(88);
    p::set_attr(&p::attr(&__g(18)?, S::fragment)?, S::__doc__, t100_)?;
    let t101_ = __k(89);
    p::set_attr(&__g(19)?, S::__doc__, t101_)?;
    let t102_ = p::attr(&p::attr(&__g(18)?, S::scheme)?, S::__doc__)?;
    p::set_attr(&p::attr(&__g(19)?, S::scheme)?, S::__doc__, t102_)?;
    let t103_ = p::attr(&p::attr(&__g(18)?, S::netloc)?, S::__doc__)?;
    p::set_attr(&p::attr(&__g(19)?, S::netloc)?, S::__doc__, t103_)?;
    let t104_ = p::attr(&p::attr(&__g(18)?, S::path)?, S::__doc__)?;
    p::set_attr(&p::attr(&__g(19)?, S::path)?, S::__doc__, t104_)?;
    let t105_ = __k(90);
    p::set_attr(&p::attr(&__g(19)?, S::params)?, S::__doc__, t105_)?;
    let t106_ = p::attr(&p::attr(&__g(18)?, S::query)?, S::__doc__)?;
    p::set_attr(&p::attr(&__g(19)?, S::query)?, S::__doc__, t106_)?;
    let t107_ = p::attr(&p::attr(&__g(18)?, S::fragment)?, S::__doc__)?;
    p::set_attr(&p::attr(&__g(19)?, S::fragment)?, S::__doc__, t107_)?;
    __set(20, __g(15)?);
    __set(21, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&DefragResult_geturl_108__D, DefragResult_geturl_108__v, vec![]));
        let made = p::build_class("DefragResult", "DefragResult", __NAME, vec![__g(17)?, __g(12)?], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(22, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&SplitResult_geturl_109__D, SplitResult_geturl_109__v, vec![]));
        let made = p::build_class("SplitResult", "SplitResult", __NAME, vec![__g(18)?, __g(15)?], ns)?;
        made
    });
    __set(23, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&ParseResult_geturl_110__D, ParseResult_geturl_110__v, vec![]));
        let made = p::build_class("ParseResult", "ParseResult", __NAME, vec![__g(19)?, __g(15)?], ns)?;
        made
    });
    __set(24, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&DefragResultBytes_geturl_111__D, DefragResultBytes_geturl_111__v, vec![]));
        let made = p::build_class("DefragResultBytes", "DefragResultBytes", __NAME, vec![__g(17)?, __g(13)?], ns)?;
        made
    });
    __set(25, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&SplitResultBytes_geturl_112__D, SplitResultBytes_geturl_112__v, vec![]));
        let made = p::build_class("SplitResultBytes", "SplitResultBytes", __NAME, vec![__g(18)?, __g(16)?], ns)?;
        made
    });
    __set(26, {
        let mut ns = p::Namespace::default();
        ns.set(S::__slots__, __k(63));
        ns.set(S::geturl, p::Func::plain(&ParseResultBytes_geturl_113__D, ParseResultBytes_geturl_113__v, vec![]));
        let made = p::build_class("ParseResultBytes", "ParseResultBytes", __NAME, vec![__g(19)?, __g(16)?], ns)?;
        made
    });
    __set(27, p::Func::plain(&_fix_result_transcoding_114__D, _fix_result_transcoding_114__v, vec![]));
    p::call(&__g(27)?, Args::default())?;
    __set(27, Val::Unbound);
    __set(
        28,
        p::call1(
            &p::functools::lru_cache(Args::default().with(S::typed, Val::Bool(true)))?,
            p::Func::plain(&urlsplit_155__D, urlsplit_155__v, vec![Val::Unbound, __k(21), Val::Bool(true)]),
        )?,
    );
    __set(29, __k(109));
    __set(30, Val::None);
    __set(31, p::re::compile(Args::from([__k(113)]))?);
    __set(32, p::construct(T::FrozenSet, Args::from([__k(124)]))?);
    __set(33, p::construct(T::Bytes, Args::from([__g(32)?]))?);
    __set(34, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_Quoter___init___265__D, _Quoter___init___265__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&_Quoter___repr___267__D, _Quoter___repr___267__v, vec![]));
        ns.set(S::__missing__, p::Func::plain(&_Quoter___missing___269__D, _Quoter___missing___269__v, vec![]));
        let made = p::build_class("_Quoter", "_Quoter", __NAME, vec![__k(128)], ns)?;
        made
    });
    __set(
        35,
        p::functools::lru_cache(Args::from([p::Func::plain(
            &_byte_quoter_factory_271__D,
            _byte_quoter_factory_271__v,
            vec![],
        )]))?,
    );
    __set(69, quote_plus__f());
    __set(36, Val::None);
    __set(37, Val::None);
    __set(38, Val::None);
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
pub fn g__uses_relative() -> R {
    __g(1)
}
pub fn g__uses_netloc() -> R {
    __g(2)
}
pub fn g__uses_params() -> R {
    __g(3)
}
pub fn g__non_hierarchical() -> R {
    __g(4)
}
pub fn g__uses_query() -> R {
    __g(5)
}
pub fn g__uses_fragment() -> R {
    __g(6)
}
pub fn g__scheme_chars() -> R {
    __g(7)
}
pub fn g___WHATWG_C0_CONTROL_OR_SPACE() -> R {
    __g(8)
}
pub fn g___UNSAFE_URL_BYTES_TO_REMOVE() -> R {
    __g(9)
}
pub fn g___implicit_encoding() -> R {
    __g(10)
}
pub fn g___implicit_errors() -> R {
    __g(11)
}
pub fn g___ResultMixinStr() -> R {
    __g(12)
}
pub fn g___ResultMixinBytes() -> R {
    __g(13)
}
pub fn g___NetlocResultMixinBase() -> R {
    __g(14)
}
pub fn g___NetlocResultMixinStr() -> R {
    __g(15)
}
pub fn g___NetlocResultMixinBytes() -> R {
    __g(16)
}
pub fn g___DefragResultBase() -> R {
    __g(17)
}
pub fn g___SplitResultBase() -> R {
    __g(18)
}
pub fn g___ParseResultBase() -> R {
    __g(19)
}
pub fn g__ResultBase() -> R {
    __g(20)
}
pub fn g__DefragResult() -> R {
    __g(21)
}
pub fn g__SplitResult() -> R {
    __g(22)
}
pub fn g__ParseResult() -> R {
    __g(23)
}
pub fn g__DefragResultBytes() -> R {
    __g(24)
}
pub fn g__SplitResultBytes() -> R {
    __g(25)
}
pub fn g__ParseResultBytes() -> R {
    __g(26)
}
pub fn g___fix_result_transcoding() -> R {
    __g(27)
}
pub fn g__urlsplit() -> R {
    __g(28)
}
pub fn g___hexdig() -> R {
    __g(29)
}
pub fn g___hextobyte() -> R {
    __g(30)
}
pub fn g___asciire() -> R {
    __g(31)
}
pub fn g___ALWAYS_SAFE() -> R {
    __g(32)
}
pub fn g___ALWAYS_SAFE_BYTES() -> R {
    __g(33)
}
pub fn g___Quoter() -> R {
    __g(34)
}
pub fn g___byte_quoter_factory() -> R {
    __g(35)
}
pub fn g___typeprog() -> R {
    __g(36)
}
pub fn g___hostprog() -> R {
    __g(37)
}
pub fn g___portprog() -> R {
    __g(38)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "namedtuple" => __k(156),
        "functools" => p::functools::module(),
        "math" => p::math::module(),
        "re" => p::re::module(),
        "types" => p::weak::types::module(),
        "warnings" => p::weak::warnings::module(),
        "ipaddress" => crate::ipaddress::module(),
        "clear_cache" => clear_cache__f(),
        "_noop" => _noop__f(),
        "_encode_result" => _encode_result__f(),
        "_decode_args" => _decode_args__f(),
        "_coerce_args" => _coerce_args__f(),
        "urlparse" => urlparse__f(),
        "_splitparams" => _splitparams__f(),
        "_splitnetloc" => _splitnetloc__f(),
        "_checknetloc" => _checknetloc__f(),
        "_check_bracketed_netloc" => _check_bracketed_netloc__f(),
        "_check_bracketed_host" => _check_bracketed_host__f(),
        "urlunparse" => urlunparse__f(),
        "urlunsplit" => urlunsplit__f(),
        "urljoin" => urljoin__f(),
        "urldefrag" => urldefrag__f(),
        "unquote_to_bytes" => unquote_to_bytes__f(),
        "_unquote_impl" => _unquote_impl__f(),
        "_generate_unquoted_parts" => _generate_unquoted_parts__f(),
        "unquote" => unquote__f(),
        "parse_qs" => parse_qs__f(),
        "parse_qsl" => parse_qsl__f(),
        "unquote_plus" => unquote_plus__f(),
        "__getattr__" => __getattr____f(),
        "quote" => quote__f(),
        "quote_plus" => quote_plus__f(),
        "quote_from_bytes" => quote_from_bytes__f(),
        "urlencode" => urlencode__f(),
        "to_bytes" => to_bytes__f(),
        "_to_bytes" => _to_bytes__f(),
        "unwrap" => unwrap__f(),
        "splittype" => splittype__f(),
        "_splittype" => _splittype__f(),
        "splithost" => splithost__f(),
        "_splithost" => _splithost__f(),
        "splituser" => splituser__f(),
        "_splituser" => _splituser__f(),
        "splitpasswd" => splitpasswd__f(),
        "_splitpasswd" => _splitpasswd__f(),
        "splitport" => splitport__f(),
        "_splitport" => _splitport__f(),
        "splitnport" => splitnport__f(),
        "_splitnport" => _splitnport__f(),
        "splitquery" => splitquery__f(),
        "_splitquery" => _splitquery__f(),
        "splittag" => splittag__f(),
        "_splittag" => _splittag__f(),
        "splitattr" => splitattr__f(),
        "_splitattr" => _splitattr__f(),
        "splitvalue" => splitvalue__f(),
        "_splitvalue" => _splitvalue__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(94); static __K: p::Globals = p::Globals::new(157); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("urlparse"),
    || Val::str("urlunparse"),
    || Val::str("urljoin"),
    || Val::str("urldefrag"),
    || Val::str("urlsplit"),
    || Val::str("urlunsplit"),
    || Val::str("urlencode"),
    || Val::str("parse_qs"),
    || Val::str("parse_qsl"),
    || Val::str("quote"),
    || Val::str("quote_plus"),
    || Val::str("quote_from_bytes"),
    || Val::str("unquote"),
    || Val::str("unquote_plus"),
    || Val::str("unquote_to_bytes"),
    || Val::str("DefragResult"),
    || Val::str("ParseResult"),
    || Val::str("SplitResult"),
    || Val::str("DefragResultBytes"),
    || Val::str("ParseResultBytes"),
    || Val::str("SplitResultBytes"),
    || Val::str(""),
    || Val::str("ftp"),
    || Val::str("http"),
    || Val::str("gopher"),
    || Val::str("nntp"),
    || Val::str("imap"),
    || Val::str("wais"),
    || Val::str("file"),
    || Val::str("https"),
    || Val::str("shttp"),
    || Val::str("mms"),
    || Val::str("prospero"),
    || Val::str("rtsp"),
    || Val::str("rtsps"),
    || Val::str("rtspu"),
    || Val::str("sftp"),
    || Val::str("svn"),
    || Val::str("svn+ssh"),
    || Val::str("ws"),
    || Val::str("wss"),
    || Val::str("telnet"),
    || Val::str("snews"),
    || Val::str("rsync"),
    || Val::str("nfs"),
    || Val::str("git"),
    || Val::str("git+ssh"),
    || Val::str("itms-services"),
    || Val::str("hdl"),
    || Val::str("sip"),
    || Val::str("sips"),
    || Val::str("tel"),
    || Val::str("mailto"),
    || Val::str("news"),
    || Val::str("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-."),
    || {
        Val::str(
            "\u{0}\u{1}\u{2}\u{3}\u{4}\u{5}\u{6}\u{7}\u{8}\t\n\u{b}\u{c}\r\u{e}\u{f}\u{10}\u{11}\u{12}\u{13}\u{14}\u{15}\u{16}\u{17}\u{18}\u{19}\u{1a}\u{1b}\u{1c}\u{1d}\u{1e}\u{1f} ",
        )
    },
    || Val::str("\t"),
    || Val::str("\r"),
    || Val::str("\n"),
    || Val::str("ascii"),
    || Val::str("strict"),
    || Val::str("Cannot mix str and non-str arguments"),
    || p::tval(T::Object),
    || Val::tuple([]),
    || p::tval(T::Property),
    || Val::bytes(b"%"),
    || Val::str("%"),
    || Val::str("Port out of range 0-65535"),
    || p::native_attr(&p::weak::types::module(), S::GenericAlias),
    || Val::str("@"),
    || Val::str(":"),
    || Val::str("["),
    || Val::str("]"),
    || Val::bytes(b"@"),
    || Val::bytes(b":"),
    || Val::bytes(b"["),
    || Val::bytes(b"]"),
    || Val::str("url fragment"),
    || Val::str("scheme netloc path query fragment"),
    || Val::str("scheme netloc path params query fragment"),
    || {
        Val::str(
            "\nDefragResult(url, fragment)\n\nA 2-tuple that contains the url without fragment identifier and the fragment\nidentifier as a separate argument.\n",
        )
    },
    || Val::str("The URL with no fragment identifier."),
    || {
        Val::str(
            "\nFragment identifier separated from URL, that allows indirect identification of a\nsecondary resource by reference to a primary resource and additional identifying\ninformation.\n",
        )
    },
    || {
        Val::str(
            "\nSplitResult(scheme, netloc, path, query, fragment)\n\nA 5-tuple that contains the different components of a URL. Similar to\nParseResult, but does not split params.\n",
        )
    },
    || Val::str("Specifies URL scheme for the request."),
    || Val::str("\nNetwork location where the request is made to.\n"),
    || Val::str("\nThe hierarchical path, such as the path to a file to download.\n"),
    || {
        Val::str(
            "\nThe query component, that contains non-hierarchical data, that along with data\nin path component, identifies a resource in the scope of URI's scheme and\nnetwork location.\n",
        )
    },
    || {
        Val::str(
            "\nFragment identifier, that allows indirect identification of a secondary resource\nby reference to a primary resource and additional identifying information.\n",
        )
    },
    || {
        Val::str(
            "\nParseResult(scheme, netloc, path, params, query, fragment)\n\nA 6-tuple that contains components of a parsed URL.\n",
        )
    },
    || {
        Val::str(
            "\nParameters for last path element used to dereference the URI in order to provide\naccess to perform some operation on the resource.\n",
        )
    },
    || Val::str("#"),
    || Val::bytes(b"#"),
    || Val::str(";"),
    || Val::str("/"),
    || Val::str("/?#"),
    || Val::str("?"),
    || Val::str("NFKC"),
    || Val::str("/?#@:"),
    || Val::str("netloc '"),
    || Val::str("' contains invalid "),
    || Val::str("characters under NFKC normalization"),
    || Val::str("Invalid IPv6 URL"),
    || Val::str("v"),
    || Val::str("\\Av[a-fA-F0-9]+\\..+\\Z"),
    || Val::str("%s;%s"),
    || Val::str("//"),
    || p::builtins::function(S::filter).unwrap_or_default(),
    || Val::tuple([Val::str("."), Val::str("..")]),
    || Val::str("0123456789ABCDEFabcdef"),
    || Val::bytes(b""),
    || Val::str("utf-8"),
    || p::tval(T::Bytes),
    || Val::str("([\u{0}-\u{7f}]+)"),
    || Val::str("replace"),
    || Val::str("Separator must be of type string or bytes."),
    || Val::str("="),
    || Val::bytes(b"="),
    || Val::bytes(b"+"),
    || Val::bytes(b" "),
    || Val::str("Max number of fields exceeded"),
    || Val::str("bad query field: %r"),
    || Val::str("+"),
    || Val::str(" "),
    || Val::bytes(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-~"),
    || {
        Val::str(
            "Deprecated in 3.11. urllib.parse.Quoter will be removed in Python 3.14. It was not intended to be a public API.",
        )
    },
    || p::tval(T::DeprecationWarning),
    || Val::str("urllib.parse"),
    || p::tval(T::Dict),
    || Val::str("%{:02X}"),
    || Val::str("quote() doesn't support 'encoding' for bytes"),
    || Val::str("quote() doesn't support 'errors' for bytes"),
    || p::native_attr(&p::functools::module(), S::lru_cache),
    || Val::str("quote_from_bytes() expected bytes"),
    || Val::str("ignore"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::tval(T::TypeError),
    || Val::str("not a valid non-string sequence or mapping object"),
    || Val::str("urllib.parse.to_bytes() is deprecated as of 3.8"),
    || Val::str("ASCII"),
    || Val::str("URL "),
    || Val::str(" contains non-ASCII characters"),
    || Val::str("urllib.parse.splittype() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("([^/:]+):(.*)"),
    || p::native_attr(&p::re::module(), S::DOTALL),
    || Val::str("urllib.parse.splithost() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("//([^/#?]*)(.*)"),
    || Val::str("urllib.parse.splituser() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splitpasswd() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splitport() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("(.*):([0-9]*)"),
    || Val::str("urllib.parse.splitnport() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splitquery() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splittag() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splitattr() is deprecated as of 3.8, use urllib.parse.urlparse() instead"),
    || Val::str("urllib.parse.splitvalue() is deprecated as of 3.8, use urllib.parse.parse_qsl() instead"),
    || p::native_attr(&p::collections::module(), S::namedtuple),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "uses_relative",
    "uses_netloc",
    "uses_params",
    "non_hierarchical",
    "uses_query",
    "uses_fragment",
    "scheme_chars",
    "_WHATWG_C0_CONTROL_OR_SPACE",
    "_UNSAFE_URL_BYTES_TO_REMOVE",
    "_implicit_encoding",
    "_implicit_errors",
    "_ResultMixinStr",
    "_ResultMixinBytes",
    "_NetlocResultMixinBase",
    "_NetlocResultMixinStr",
    "_NetlocResultMixinBytes",
    "_DefragResultBase",
    "_SplitResultBase",
    "_ParseResultBase",
    "ResultBase",
    "DefragResult",
    "SplitResult",
    "ParseResult",
    "DefragResultBytes",
    "SplitResultBytes",
    "ParseResultBytes",
    "_fix_result_transcoding",
    "urlsplit",
    "_hexdig",
    "_hextobyte",
    "_asciire",
    "_ALWAYS_SAFE",
    "_ALWAYS_SAFE_BYTES",
    "_Quoter",
    "_byte_quoter_factory",
    "_typeprog",
    "_hostprog",
    "_portprog",
    "clear_cache",
    "_noop",
    "_encode_result.encoding",
    "_encode_result.errors",
    "_encode_result",
    "_decode_args.encoding",
    "_decode_args.errors",
    "_decode_args",
    "_coerce_args",
    "urlparse",
    "_splitparams",
    "_splitnetloc",
    "_checknetloc",
    "_check_bracketed_netloc",
    "_check_bracketed_host",
    "urlunparse",
    "urlunsplit",
    "urljoin",
    "urldefrag",
    "unquote_to_bytes",
    "_unquote_impl",
    "_generate_unquoted_parts",
    "unquote",
    "parse_qs",
    "parse_qsl",
    "unquote_plus",
    "__getattr__",
    "quote",
    "quote_plus",
    "quote_from_bytes",
    "urlencode.quote_via",
    "urlencode",
    "to_bytes",
    "_to_bytes",
    "unwrap",
    "splittype",
    "_splittype",
    "splithost",
    "_splithost",
    "splituser",
    "_splituser",
    "splitpasswd",
    "_splitpasswd",
    "splitport",
    "_splitport",
    "splitnport",
    "_splitnport",
    "splitquery",
    "_splitquery",
    "splittag",
    "_splittag",
    "splitattr",
    "_splitattr",
    "splitvalue",
    "_splitvalue",
];
pub fn clear_cache() -> R {
    p::call_method(&__g(28)?, S::cache_clear, Args::default())?;
    p::call_method(&__g(35)?, S::cache_clear, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn clear_cache__v(a: &mut [Val]) -> R {
    clear_cache()
}
static clear_cache__D: p::FnDef =
    p::FnDef { name: "clear_cache", qualname: "clear_cache", module: __NAME, params: &[] };
pub fn clear_cache__f() -> Val {
    p::cached(&__G, 39, || p::Func::plain(&clear_cache__D, clear_cache__v, vec![]))
}
pub fn _noop(mut obj: Val) -> R {
    return Ok(obj.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _noop__v(a: &mut [Val]) -> R {
    _noop(std::mem::take(&mut a[0]))
}
static _noop__D: p::FnDef =
    p::FnDef { name: "_noop", qualname: "_noop", module: __NAME, params: &[(S::obj, p::Kind::Normal)] };
pub fn _noop__f() -> Val {
    p::cached(&__G, 40, || p::Func::plain(&_noop__D, _noop__v, vec![]))
}
pub fn _encode_result(mut obj: Val, mut encoding: Val, mut errors: Val) -> R {
    return Ok(p::call_method(&obj, S::encode, Args::from([encoding.clone(), errors.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _encode_result__v(a: &mut [Val]) -> R {
    _encode_result(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _encode_result__D: p::FnDef = p::FnDef {
    name: "_encode_result",
    qualname: "_encode_result",
    module: __NAME,
    params: &[(S::obj, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn _encode_result__f() -> Val {
    p::cached(&__G, 43, || {
        p::Func::plain(
            &_encode_result__D,
            _encode_result__v,
            vec![Val::Unbound, __g(41).unwrap_or_default(), __g(42).unwrap_or_default()],
        )
    })
}
pub fn _decode_args(mut args: Val, mut encoding: Val, mut errors: Val) -> R {
    return Ok(Val::tuple({
        let mut v1_: Vec<Val> = vec![];
        let mut it2_ = p::iter(&args)?;
        while let Some(t3_) = it2_.next()? {
            let mut x = Val::Unbound;
            x = t3_;
            v1_.push(
                (if p::truthy(&x)? {
                    p::call_method(&x, S::decode, Args::from([encoding.clone(), errors.clone()]))?
                } else {
                    __k(21)
                }),
            );
        }
        v1_
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _decode_args__v(a: &mut [Val]) -> R {
    _decode_args(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _decode_args__D: p::FnDef = p::FnDef {
    name: "_decode_args",
    qualname: "_decode_args",
    module: __NAME,
    params: &[(S::args, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn _decode_args__f() -> Val {
    p::cached(&__G, 46, || {
        p::Func::plain(
            &_decode_args__D,
            _decode_args__v,
            vec![Val::Unbound, __g(44).unwrap_or_default(), __g(45).unwrap_or_default()],
        )
    })
}
pub fn _coerce_args(mut args: Val) -> R {
    let mut str_input = Val::Unbound;
    let mut arg = Val::Unbound;
    str_input = Val::Bool(p::is_a(&p::at(&args, 0i64)?, T::Str));
    let mut it4_ = p::iter(&p::slice(&args, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    'l6_: while let Some(t5_) = it4_.next()? {
        arg = t5_;
        if (p::truthy(&arg)? && p::ne(&Val::Bool(p::is_a(&arg, T::Str)), &str_input)?) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(61)]))?);
                return Err(e);
            }
        }
    }
    if p::truthy(&str_input)? {
        return Ok(p::add(&args, &Val::tuple([_noop__f()]))?);
    }
    return Ok(p::add(&_decode_args(args.clone(), __g(44)?, __g(45)?)?, &Val::tuple([_encode_result__f()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _coerce_args__v(a: &mut [Val]) -> R {
    _coerce_args(std::mem::take(&mut a[0]))
}
static _coerce_args__D: p::FnDef =
    p::FnDef { name: "_coerce_args", qualname: "_coerce_args", module: __NAME, params: &[(S::args, p::Kind::Rest)] };
pub fn _coerce_args__f() -> Val {
    p::cached(&__G, 47, || p::Func::plain(&_coerce_args__D, _coerce_args__v, vec![]))
}
static _ResultMixinStr_encode_genexpr_9__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "_ResultMixinStr.encode.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn _ResultMixinStr_encode_7(mut self_: Val, mut encoding: Val, mut errors: Val) -> R {
    return Ok(p::call_method(&self_, S::_encoded_counterpart, {
        let mut a8_ = Args::default();
        a8_.extend(&p::call1(
            &{
                let encoding = encoding.clone();
                let errors = errors.clone();
                p::Func::closure(
                    &_ResultMixinStr_encode_genexpr_9__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut encoding = encoding.clone();
                        let mut errors = errors.clone();
                        let mut arg0__ = std::mem::take(&mut a__[0]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut x = Val::Unbound;
                            let mut it10_ = p::iter(&arg0__)?;
                            'l12_: while let Some(t11_) = it10_.next()? {
                                x = t11_;
                                y__.give(p::call_method(
                                    &x,
                                    S::encode,
                                    Args::from([encoding.clone(), errors.clone()]),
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
            p::builtins::iter_value(&self_)?,
        )?)?;
        a8_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ResultMixinStr_encode_7__v(a: &mut [Val]) -> R {
    _ResultMixinStr_encode_7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ResultMixinStr_encode_7__D: p::FnDef = p::FnDef {
    name: "encode",
    qualname: "_ResultMixinStr.encode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
static _ResultMixinBytes_decode_genexpr_15__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "_ResultMixinBytes.decode.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn _ResultMixinBytes_decode_13(mut self_: Val, mut encoding: Val, mut errors: Val) -> R {
    return Ok(p::call_method(&self_, S::_decoded_counterpart, {
        let mut a14_ = Args::default();
        a14_.extend(&p::call1(
            &{
                let encoding = encoding.clone();
                let errors = errors.clone();
                p::Func::closure(
                    &_ResultMixinBytes_decode_genexpr_15__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut encoding = encoding.clone();
                        let mut errors = errors.clone();
                        let mut arg0__ = std::mem::take(&mut a__[0]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut x = Val::Unbound;
                            let mut it16_ = p::iter(&arg0__)?;
                            'l18_: while let Some(t17_) = it16_.next()? {
                                x = t17_;
                                y__.give(p::call_method(
                                    &x,
                                    S::decode,
                                    Args::from([encoding.clone(), errors.clone()]),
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
            p::builtins::iter_value(&self_)?,
        )?)?;
        a14_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ResultMixinBytes_decode_13__v(a: &mut [Val]) -> R {
    _ResultMixinBytes_decode_13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ResultMixinBytes_decode_13__D: p::FnDef = p::FnDef {
    name: "decode",
    qualname: "_ResultMixinBytes.decode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBase_username_19(mut self_: Val) -> R {
    return Ok(p::at(&p::attr(&self_, S::_userinfo)?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBase_username_19__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBase_username_19(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBase_username_19__D: p::FnDef = p::FnDef {
    name: "username",
    qualname: "_NetlocResultMixinBase.username",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBase_password_20(mut self_: Val) -> R {
    return Ok(p::at(&p::attr(&self_, S::_userinfo)?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBase_password_20__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBase_password_20(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBase_password_20__D: p::FnDef = p::FnDef {
    name: "password",
    qualname: "_NetlocResultMixinBase.password",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBase_hostname_21(mut self_: Val) -> R {
    let mut hostname = Val::Unbound;
    let mut separator = Val::Unbound;
    let mut percent = Val::Unbound;
    let mut zone = Val::Unbound;
    hostname = p::at(&p::attr(&self_, S::_hostinfo)?, 0i64)?;
    if !p::truthy(&hostname)? {
        return Ok(Val::None);
    }
    separator = (if p::is_a(&hostname, T::Str) { __k(66) } else { __k(65) });
    let t22_ = p::call_method(&hostname, S::partition, Args::from([separator.clone()]))?;
    let [t23_, t24_, t25_] = p::unpack::<3>(&t22_)?;
    hostname = t23_;
    percent = t24_;
    zone = t25_;
    return Ok(p::add(&p::add(&p::call_method(&hostname, S::lower, Args::default())?, &percent)?, &zone)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBase_hostname_21__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBase_hostname_21(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBase_hostname_21__D: p::FnDef = p::FnDef {
    name: "hostname",
    qualname: "_NetlocResultMixinBase.hostname",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBase_port_26(mut self_: Val) -> R {
    let mut port = Val::Unbound;
    port = p::at(&p::attr(&self_, S::_hostinfo)?, 1i64)?;
    if !port.is_none() {
        if (p::truthy(&p::call_method(&port, S::isdigit, Args::default())?)?
            && p::truthy(&p::call_method(&port, S::isascii, Args::default())?)?)
        {
            port = p::builtins::to_int(&port)?;
        } else {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([{
                        let mut s27_ = String::new();
                        s27_.push_str("Port could not be cast to integer value as ");
                        p::piece(&mut s27_, &port, 'r', "")?;
                        Val::str(s27_)
                    }]),
                )?);
                return Err(e);
            }
        }
        if !({
            let t28_ = 0i64;
            let t29_ = port.clone();
            if !p::le(t28_, &t29_)? { false } else { p::le(&t29_, 65535i64)? }
        }) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(67)]))?);
                return Err(e);
            }
        }
    }
    return Ok(port.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBase_port_26__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBase_port_26(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBase_port_26__D: p::FnDef = p::FnDef {
    name: "port",
    qualname: "_NetlocResultMixinBase.port",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinStr__userinfo_30(mut self_: Val) -> R {
    let mut netloc = Val::Unbound;
    let mut userinfo = Val::Unbound;
    let mut have_info = Val::Unbound;
    let mut hostinfo = Val::Unbound;
    let mut username = Val::Unbound;
    let mut have_password = Val::Unbound;
    let mut password = Val::Unbound;
    netloc = p::attr(&self_, S::netloc)?;
    let t31_ = p::call_method(&netloc, S::rpartition, Args::from([__k(69)]))?;
    let [t32_, t33_, t34_] = p::unpack::<3>(&t31_)?;
    userinfo = t32_;
    have_info = t33_;
    hostinfo = t34_;
    if p::truthy(&have_info)? {
        let t35_ = p::call_method(&userinfo, S::partition, Args::from([__k(70)]))?;
        let [t36_, t37_, t38_] = p::unpack::<3>(&t35_)?;
        username = t36_;
        have_password = t37_;
        password = t38_;
        if !p::truthy(&have_password)? {
            password = Val::None;
        }
    } else {
        let t39_ = Val::None;
        username = t39_.clone();
        password = t39_;
    }
    return Ok(Val::tuple([username.clone(), password.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinStr__userinfo_30__v(a: &mut [Val]) -> R {
    _NetlocResultMixinStr__userinfo_30(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinStr__userinfo_30__D: p::FnDef = p::FnDef {
    name: "_userinfo",
    qualname: "_NetlocResultMixinStr._userinfo",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinStr__hostinfo_40(mut self_: Val) -> R {
    let mut netloc = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut hostinfo = Val::Unbound;
    let mut have_open_br = Val::Unbound;
    let mut bracketed = Val::Unbound;
    let mut hostname = Val::Unbound;
    let mut port = Val::Unbound;
    netloc = p::attr(&self_, S::netloc)?;
    let t41_ = p::call_method(&netloc, S::rpartition, Args::from([__k(69)]))?;
    let [t42_, t43_, t44_] = p::unpack::<3>(&t41_)?;
    __ = t42_;
    __ = t43_;
    hostinfo = t44_;
    let t45_ = p::call_method(&hostinfo, S::partition, Args::from([__k(71)]))?;
    let [t46_, t47_, t48_] = p::unpack::<3>(&t45_)?;
    __ = t46_;
    have_open_br = t47_;
    bracketed = t48_;
    if p::truthy(&have_open_br)? {
        let t49_ = p::call_method(&bracketed, S::partition, Args::from([__k(72)]))?;
        let [t50_, t51_, t52_] = p::unpack::<3>(&t49_)?;
        hostname = t50_;
        __ = t51_;
        port = t52_;
        let t53_ = p::call_method(&port, S::partition, Args::from([__k(70)]))?;
        let [t54_, t55_, t56_] = p::unpack::<3>(&t53_)?;
        __ = t54_;
        __ = t55_;
        port = t56_;
    } else {
        let t57_ = p::call_method(&hostinfo, S::partition, Args::from([__k(70)]))?;
        let [t58_, t59_, t60_] = p::unpack::<3>(&t57_)?;
        hostname = t58_;
        __ = t59_;
        port = t60_;
    }
    if !p::truthy(&port)? {
        port = Val::None;
    }
    return Ok(Val::tuple([hostname.clone(), port.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinStr__hostinfo_40__v(a: &mut [Val]) -> R {
    _NetlocResultMixinStr__hostinfo_40(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinStr__hostinfo_40__D: p::FnDef = p::FnDef {
    name: "_hostinfo",
    qualname: "_NetlocResultMixinStr._hostinfo",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBytes__userinfo_61(mut self_: Val) -> R {
    let mut netloc = Val::Unbound;
    let mut userinfo = Val::Unbound;
    let mut have_info = Val::Unbound;
    let mut hostinfo = Val::Unbound;
    let mut username = Val::Unbound;
    let mut have_password = Val::Unbound;
    let mut password = Val::Unbound;
    netloc = p::attr(&self_, S::netloc)?;
    let t62_ = p::call_method(&netloc, S::rpartition, Args::from([__k(73)]))?;
    let [t63_, t64_, t65_] = p::unpack::<3>(&t62_)?;
    userinfo = t63_;
    have_info = t64_;
    hostinfo = t65_;
    if p::truthy(&have_info)? {
        let t66_ = p::call_method(&userinfo, S::partition, Args::from([__k(74)]))?;
        let [t67_, t68_, t69_] = p::unpack::<3>(&t66_)?;
        username = t67_;
        have_password = t68_;
        password = t69_;
        if !p::truthy(&have_password)? {
            password = Val::None;
        }
    } else {
        let t70_ = Val::None;
        username = t70_.clone();
        password = t70_;
    }
    return Ok(Val::tuple([username.clone(), password.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBytes__userinfo_61__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBytes__userinfo_61(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBytes__userinfo_61__D: p::FnDef = p::FnDef {
    name: "_userinfo",
    qualname: "_NetlocResultMixinBytes._userinfo",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _NetlocResultMixinBytes__hostinfo_71(mut self_: Val) -> R {
    let mut netloc = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut hostinfo = Val::Unbound;
    let mut have_open_br = Val::Unbound;
    let mut bracketed = Val::Unbound;
    let mut hostname = Val::Unbound;
    let mut port = Val::Unbound;
    netloc = p::attr(&self_, S::netloc)?;
    let t72_ = p::call_method(&netloc, S::rpartition, Args::from([__k(73)]))?;
    let [t73_, t74_, t75_] = p::unpack::<3>(&t72_)?;
    __ = t73_;
    __ = t74_;
    hostinfo = t75_;
    let t76_ = p::call_method(&hostinfo, S::partition, Args::from([__k(75)]))?;
    let [t77_, t78_, t79_] = p::unpack::<3>(&t76_)?;
    __ = t77_;
    have_open_br = t78_;
    bracketed = t79_;
    if p::truthy(&have_open_br)? {
        let t80_ = p::call_method(&bracketed, S::partition, Args::from([__k(76)]))?;
        let [t81_, t82_, t83_] = p::unpack::<3>(&t80_)?;
        hostname = t81_;
        __ = t82_;
        port = t83_;
        let t84_ = p::call_method(&port, S::partition, Args::from([__k(74)]))?;
        let [t85_, t86_, t87_] = p::unpack::<3>(&t84_)?;
        __ = t85_;
        __ = t86_;
        port = t87_;
    } else {
        let t88_ = p::call_method(&hostinfo, S::partition, Args::from([__k(74)]))?;
        let [t89_, t90_, t91_] = p::unpack::<3>(&t88_)?;
        hostname = t89_;
        __ = t90_;
        port = t91_;
    }
    if !p::truthy(&port)? {
        port = Val::None;
    }
    return Ok(Val::tuple([hostname.clone(), port.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _NetlocResultMixinBytes__hostinfo_71__v(a: &mut [Val]) -> R {
    _NetlocResultMixinBytes__hostinfo_71(std::mem::take(&mut a[0]))
}
static _NetlocResultMixinBytes__hostinfo_71__D: p::FnDef = p::FnDef {
    name: "_hostinfo",
    qualname: "_NetlocResultMixinBytes._hostinfo",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn DefragResult_geturl_108(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::fragment)?)? {
        return Ok(p::add(&p::add(&p::attr(&self_, S::url)?, &__k(91))?, &p::attr(&self_, S::fragment)?)?);
    } else {
        return Ok(p::attr(&self_, S::url)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DefragResult_geturl_108__v(a: &mut [Val]) -> R {
    DefragResult_geturl_108(std::mem::take(&mut a[0]))
}
static DefragResult_geturl_108__D: p::FnDef = p::FnDef {
    name: "geturl",
    qualname: "DefragResult.geturl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SplitResult_geturl_109(mut self_: Val) -> R {
    return Ok(urlunsplit(self_.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SplitResult_geturl_109__v(a: &mut [Val]) -> R {
    SplitResult_geturl_109(std::mem::take(&mut a[0]))
}
static SplitResult_geturl_109__D: p::FnDef =
    p::FnDef { name: "geturl", qualname: "SplitResult.geturl", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ParseResult_geturl_110(mut self_: Val) -> R {
    return Ok(urlunparse(self_.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParseResult_geturl_110__v(a: &mut [Val]) -> R {
    ParseResult_geturl_110(std::mem::take(&mut a[0]))
}
static ParseResult_geturl_110__D: p::FnDef =
    p::FnDef { name: "geturl", qualname: "ParseResult.geturl", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn DefragResultBytes_geturl_111(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::fragment)?)? {
        return Ok(p::add(&p::add(&p::attr(&self_, S::url)?, &__k(92))?, &p::attr(&self_, S::fragment)?)?);
    } else {
        return Ok(p::attr(&self_, S::url)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DefragResultBytes_geturl_111__v(a: &mut [Val]) -> R {
    DefragResultBytes_geturl_111(std::mem::take(&mut a[0]))
}
static DefragResultBytes_geturl_111__D: p::FnDef = p::FnDef {
    name: "geturl",
    qualname: "DefragResultBytes.geturl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SplitResultBytes_geturl_112(mut self_: Val) -> R {
    return Ok(urlunsplit(self_.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SplitResultBytes_geturl_112__v(a: &mut [Val]) -> R {
    SplitResultBytes_geturl_112(std::mem::take(&mut a[0]))
}
static SplitResultBytes_geturl_112__D: p::FnDef = p::FnDef {
    name: "geturl",
    qualname: "SplitResultBytes.geturl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ParseResultBytes_geturl_113(mut self_: Val) -> R {
    return Ok(urlunparse(self_.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParseResultBytes_geturl_113__v(a: &mut [Val]) -> R {
    ParseResultBytes_geturl_113(std::mem::take(&mut a[0]))
}
static ParseResultBytes_geturl_113__D: p::FnDef = p::FnDef {
    name: "geturl",
    qualname: "ParseResultBytes.geturl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _fix_result_transcoding_114() -> R {
    let mut _result_pairs = Val::Unbound;
    let mut _decoded = Val::Unbound;
    let mut _encoded = Val::Unbound;
    _result_pairs = Val::tuple([
        Val::tuple([__g(21)?, __g(24)?]),
        Val::tuple([__g(22)?, __g(25)?]),
        Val::tuple([__g(23)?, __g(26)?]),
    ]);
    let mut it115_ = p::iter(&_result_pairs)?;
    'l117_: while let Some(t116_) = it115_.next()? {
        let [t118_, t119_] = p::unpack::<2>(&t116_)?;
        _decoded = t118_;
        _encoded = t119_;
        let t120_ = _encoded.clone();
        p::set_attr(&_decoded, S::_encoded_counterpart, t120_)?;
        let t121_ = _decoded.clone();
        p::set_attr(&_encoded, S::_decoded_counterpart, t121_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _fix_result_transcoding_114__v(a: &mut [Val]) -> R {
    _fix_result_transcoding_114()
}
static _fix_result_transcoding_114__D: p::FnDef =
    p::FnDef { name: "_fix_result_transcoding", qualname: "_fix_result_transcoding", module: __NAME, params: &[] };
pub fn urlparse(mut url: Val, mut scheme: Val, mut allow_fragments: Val) -> R {
    let mut _coerce_result = Val::Unbound;
    let mut splitresult = Val::Unbound;
    let mut netloc = Val::Unbound;
    let mut query = Val::Unbound;
    let mut fragment = Val::Unbound;
    let mut params = Val::Unbound;
    let mut result = Val::Unbound;
    let t122_ = _coerce_args(Val::tuple(vec![url.clone(), scheme.clone()]))?;
    let [t123_, t124_, t125_] = p::unpack::<3>(&t122_)?;
    url = t123_;
    scheme = t124_;
    _coerce_result = t125_;
    splitresult = p::call(&__g(28)?, Args::from([url.clone(), scheme.clone(), allow_fragments.clone()]))?;
    let t126_ = splitresult.clone();
    let [t127_, t128_, t129_, t130_, t131_] = p::unpack::<5>(&t126_)?;
    scheme = t127_;
    netloc = t128_;
    url = t129_;
    query = t130_;
    fragment = t131_;
    if (p::contains(&__g(3)?, &scheme)? && p::contains(&url, &__k(93))?) {
        let t132_ = _splitparams(url.clone())?;
        let [t133_, t134_] = p::unpack::<2>(&t132_)?;
        url = t133_;
        params = t134_;
    } else {
        params = __k(21);
    }
    result = p::call(
        &__g(23)?,
        Args::from([scheme.clone(), netloc.clone(), url.clone(), params.clone(), query.clone(), fragment.clone()]),
    )?;
    return Ok(p::call(&_coerce_result, Args::from([result.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urlparse__v(a: &mut [Val]) -> R {
    urlparse(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static urlparse__D: p::FnDef = p::FnDef {
    name: "urlparse",
    qualname: "urlparse",
    module: __NAME,
    params: &[(S::url, p::Kind::Normal), (S::scheme, p::Kind::Normal), (S::allow_fragments, p::Kind::Normal)],
};
pub fn urlparse__f() -> Val {
    p::cached(&__G, 48, || p::Func::plain(&urlparse__D, urlparse__v, vec![Val::Unbound, Val::str(""), Val::Bool(true)]))
}
pub fn _splitparams(mut url: Val) -> R {
    let mut i = Val::Unbound;
    if p::contains(&url, &__k(94))? {
        i = p::call_method(
            &url,
            S::find,
            Args::from([__k(93), p::call_method(&url, S::rfind, Args::from([__k(94)]))?]),
        )?;
        if p::lt(&i, 0i64)? {
            return Ok(Val::tuple([url.clone(), __k(21)]));
        }
    } else {
        i = p::call_method(&url, S::find, Args::from([__k(93)]))?;
    }
    return Ok(Val::tuple([
        p::slice(&url, &Val::None, &i, &Val::None)?,
        p::slice(&url, &p::add(&i, 1i64)?, &Val::None, &Val::None)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitparams__v(a: &mut [Val]) -> R {
    _splitparams(std::mem::take(&mut a[0]))
}
static _splitparams__D: p::FnDef =
    p::FnDef { name: "_splitparams", qualname: "_splitparams", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splitparams__f() -> Val {
    p::cached(&__G, 49, || p::Func::plain(&_splitparams__D, _splitparams__v, vec![]))
}
pub fn _splitnetloc(mut url: Val, mut start: Val) -> R {
    let mut delim = Val::Unbound;
    let mut c = Val::Unbound;
    let mut wdelim = Val::Unbound;
    delim = Val::Int(p::len(&url)?);
    let mut it135_ = p::iter(&__k(95))?;
    'l137_: while let Some(t136_) = it135_.next()? {
        c = t136_;
        wdelim = p::call_method(&url, S::find, Args::from([c.clone(), start.clone()]))?;
        if p::ge(&wdelim, 0i64)? {
            delim = p::builtins::min2(delim.clone(), wdelim.clone())?;
        }
    }
    return Ok(Val::tuple([
        p::slice(&url, &start, &delim, &Val::None)?,
        p::slice(&url, &delim, &Val::None, &Val::None)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitnetloc__v(a: &mut [Val]) -> R {
    _splitnetloc(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _splitnetloc__D: p::FnDef = p::FnDef {
    name: "_splitnetloc",
    qualname: "_splitnetloc",
    module: __NAME,
    params: &[(S::url, p::Kind::Normal), (S::start, p::Kind::Normal)],
};
pub fn _splitnetloc__f() -> Val {
    p::cached(&__G, 50, || p::Func::plain(&_splitnetloc__D, _splitnetloc__v, vec![Val::Unbound, Val::Int(0i64)]))
}
pub fn _checknetloc(mut netloc: Val) -> R {
    let mut n = Val::Unbound;
    let mut netloc2 = Val::Unbound;
    let mut c = Val::Unbound;
    if (!p::truthy(&netloc)? || p::truthy(&p::call_method(&netloc, S::isascii, Args::default())?)?) {
        return Ok(Val::None);
    }
    n = p::call_method(&netloc, S::replace, Args::from([__k(69), __k(21)]))?;
    n = p::call_method(&n, S::replace, Args::from([__k(70), __k(21)]))?;
    n = p::call_method(&n, S::replace, Args::from([__k(91), __k(21)]))?;
    n = p::call_method(&n, S::replace, Args::from([__k(96), __k(21)]))?;
    netloc2 = p::unicodedata::normalize(Args::from([__k(97), n.clone()]))?;
    if p::eq(&n, &netloc2)? {
        return Ok(Val::None);
    }
    let mut it138_ = p::iter(&__k(98))?;
    'l140_: while let Some(t139_) = it138_.next()? {
        c = t139_;
        if p::contains(&netloc2, &c)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::add(&p::add(&p::add(&__k(99), &netloc)?, &__k(100))?, &__k(101))?]),
                )?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _checknetloc__v(a: &mut [Val]) -> R {
    _checknetloc(std::mem::take(&mut a[0]))
}
static _checknetloc__D: p::FnDef = p::FnDef {
    name: "_checknetloc",
    qualname: "_checknetloc",
    module: __NAME,
    params: &[(S::netloc, p::Kind::Normal)],
};
pub fn _checknetloc__f() -> Val {
    p::cached(&__G, 51, || p::Func::plain(&_checknetloc__D, _checknetloc__v, vec![]))
}
pub fn _check_bracketed_netloc(mut netloc: Val) -> R {
    let mut hostname_and_port = Val::Unbound;
    let mut before_bracket = Val::Unbound;
    let mut have_open_br = Val::Unbound;
    let mut bracketed = Val::Unbound;
    let mut hostname = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut port = Val::Unbound;
    hostname_and_port = p::at(&p::call_method(&netloc, S::rpartition, Args::from([__k(69)]))?, 2i64)?;
    let t141_ = p::call_method(&hostname_and_port, S::partition, Args::from([__k(71)]))?;
    let [t142_, t143_, t144_] = p::unpack::<3>(&t141_)?;
    before_bracket = t142_;
    have_open_br = t143_;
    bracketed = t144_;
    if p::truthy(&have_open_br)? {
        if p::truthy(&before_bracket)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(102)]))?);
                return Err(e);
            }
        }
        let t145_ = p::call_method(&bracketed, S::partition, Args::from([__k(72)]))?;
        let [t146_, t147_, t148_] = p::unpack::<3>(&t145_)?;
        hostname = t146_;
        __ = t147_;
        port = t148_;
        if (p::truthy(&port)? && !p::truthy(&p::call_method(&port, S::startswith, Args::from([__k(70)]))?)?) {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(102)]))?);
                return Err(e);
            }
        }
    } else {
        let t149_ = p::call_method(&hostname_and_port, S::partition, Args::from([__k(70)]))?;
        let [t150_, t151_, t152_] = p::unpack::<3>(&t149_)?;
        hostname = t150_;
        __ = t151_;
        port = t152_;
    }
    _check_bracketed_host(hostname.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_bracketed_netloc__v(a: &mut [Val]) -> R {
    _check_bracketed_netloc(std::mem::take(&mut a[0]))
}
static _check_bracketed_netloc__D: p::FnDef = p::FnDef {
    name: "_check_bracketed_netloc",
    qualname: "_check_bracketed_netloc",
    module: __NAME,
    params: &[(S::netloc, p::Kind::Normal)],
};
pub fn _check_bracketed_netloc__f() -> Val {
    p::cached(&__G, 52, || p::Func::plain(&_check_bracketed_netloc__D, _check_bracketed_netloc__v, vec![]))
}
pub fn _check_bracketed_host(mut hostname: Val) -> R {
    let mut ip = Val::Unbound;
    if p::truthy(&p::call_method(&hostname, S::startswith, Args::from([__k(103)]))?)? {
        if !p::truthy(&p::re::match_(Args::from([__k(104), hostname.clone()]))?)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([{
                        let mut s153_ = String::new();
                        s153_.push_str("IPvFuture address is invalid");
                        Val::str(s153_)
                    }]),
                )?);
                return Err(e);
            }
        }
    } else {
        ip = crate::ipaddress::ip_address(hostname.clone())?;
        if p::isinstance(&ip, &crate::ipaddress::g__IPv4Address()?)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([{
                        let mut s154_ = String::new();
                        s154_.push_str("An IPv4 address cannot be in brackets");
                        Val::str(s154_)
                    }]),
                )?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_bracketed_host__v(a: &mut [Val]) -> R {
    _check_bracketed_host(std::mem::take(&mut a[0]))
}
static _check_bracketed_host__D: p::FnDef = p::FnDef {
    name: "_check_bracketed_host",
    qualname: "_check_bracketed_host",
    module: __NAME,
    params: &[(S::hostname, p::Kind::Normal)],
};
pub fn _check_bracketed_host__f() -> Val {
    p::cached(&__G, 53, || p::Func::plain(&_check_bracketed_host__D, _check_bracketed_host__v, vec![]))
}
pub fn urlsplit_155(mut url: Val, mut scheme: Val, mut allow_fragments: Val) -> R {
    let mut _coerce_result = Val::Unbound;
    let mut b = Val::Unbound;
    let mut netloc = Val::Unbound;
    let mut query = Val::Unbound;
    let mut fragment = Val::Unbound;
    let mut i = Val::Unbound;
    let mut c = Val::Unbound;
    let mut v = Val::Unbound;
    let t156_ = _coerce_args(Val::tuple(vec![url.clone(), scheme.clone()]))?;
    let [t157_, t158_, t159_] = p::unpack::<3>(&t156_)?;
    url = t157_;
    scheme = t158_;
    _coerce_result = t159_;
    url = p::call_method(&url, S::lstrip, Args::from([__g(8)?]))?;
    scheme = p::call_method(&scheme, S::strip, Args::from([__g(8)?]))?;
    let mut it160_ = p::iter(&__g(9)?)?;
    'l162_: while let Some(t161_) = it160_.next()? {
        b = t161_;
        url = p::call_method(&url, S::replace, Args::from([b.clone(), __k(21)]))?;
        scheme = p::call_method(&scheme, S::replace, Args::from([b.clone(), __k(21)]))?;
    }
    allow_fragments = Val::Bool(p::truthy(&allow_fragments)?);
    let t163_ = __k(21);
    netloc = t163_.clone();
    query = t163_.clone();
    fragment = t163_;
    i = p::call_method(&url, S::find, Args::from([__k(70)]))?;
    if (p::gt(&i, 0i64)?
        && p::truthy(&p::call_method(&p::at(&url, 0i64)?, S::isascii, Args::default())?)?
        && p::truthy(&p::call_method(&p::at(&url, 0i64)?, S::isalpha, Args::default())?)?)
    {
        let mut it164_ = p::iter(&p::slice(&url, &Val::None, &i, &Val::None)?)?;
        'e167_: {
            'l166_: while let Some(t165_) = it164_.next()? {
                c = t165_;
                if !p::contains(&__g(7)?, &c)? {
                    break 'e167_;
                }
            }
            let t168_ = p::call_method(&p::slice(&url, &Val::None, &i, &Val::None)?, S::lower, Args::default())?;
            let t169_ = p::slice(&url, &p::add(&i, 1i64)?, &Val::None, &Val::None)?;
            scheme = t168_;
            url = t169_;
        }
    }
    if p::eq_str(&p::slice(&url, &Val::None, &Val::Int(2i64), &Val::None)?, "//")? {
        let t170_ = _splitnetloc(url.clone(), Val::Int(2i64))?;
        let [t171_, t172_] = p::unpack::<2>(&t170_)?;
        netloc = t171_;
        url = t172_;
        if ((p::contains(&netloc, &__k(71))? && !p::contains(&netloc, &__k(72))?)
            || (p::contains(&netloc, &__k(72))? && !p::contains(&netloc, &__k(71))?))
        {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(102)]))?);
                return Err(e);
            }
        }
        if (p::contains(&netloc, &__k(71))? && p::contains(&netloc, &__k(72))?) {
            _check_bracketed_netloc(netloc.clone())?;
        }
    }
    if (p::truthy(&allow_fragments)? && p::contains(&url, &__k(91))?) {
        let t173_ = p::call_method(&url, S::split, Args::from([__k(91), Val::Int(1i64)]))?;
        let [t174_, t175_] = p::unpack::<2>(&t173_)?;
        url = t174_;
        fragment = t175_;
    }
    if p::contains(&url, &__k(96))? {
        let t176_ = p::call_method(&url, S::split, Args::from([__k(96), Val::Int(1i64)]))?;
        let [t177_, t178_] = p::unpack::<2>(&t176_)?;
        url = t177_;
        query = t178_;
    }
    _checknetloc(netloc.clone())?;
    v = p::call(&__g(22)?, Args::from([scheme.clone(), netloc.clone(), url.clone(), query.clone(), fragment.clone()]))?;
    return Ok(p::call(&_coerce_result, Args::from([v.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urlsplit_155__v(a: &mut [Val]) -> R {
    urlsplit_155(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static urlsplit_155__D: p::FnDef = p::FnDef {
    name: "urlsplit",
    qualname: "urlsplit",
    module: __NAME,
    params: &[(S::url, p::Kind::Normal), (S::scheme, p::Kind::Normal), (S::allow_fragments, p::Kind::Normal)],
};
pub fn urlunparse(mut components: Val) -> R {
    let mut scheme = Val::Unbound;
    let mut netloc = Val::Unbound;
    let mut url = Val::Unbound;
    let mut params = Val::Unbound;
    let mut query = Val::Unbound;
    let mut fragment = Val::Unbound;
    let mut _coerce_result = Val::Unbound;
    let t179_ = p::call(&_coerce_args__f(), {
        let mut a180_ = Args::default();
        a180_.extend(&components)?;
        a180_
    })?;
    let [t181_, t182_, t183_, t184_, t185_, t186_, t187_] = p::unpack::<7>(&t179_)?;
    scheme = t181_;
    netloc = t182_;
    url = t183_;
    params = t184_;
    query = t185_;
    fragment = t186_;
    _coerce_result = t187_;
    if p::truthy(&params)? {
        url = p::modulo(&__k(105), &Val::tuple([url.clone(), params.clone()]))?;
    }
    return Ok(p::call(
        &_coerce_result,
        Args::from([urlunsplit(Val::tuple([
            scheme.clone(),
            netloc.clone(),
            url.clone(),
            query.clone(),
            fragment.clone(),
        ]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urlunparse__v(a: &mut [Val]) -> R {
    urlunparse(std::mem::take(&mut a[0]))
}
static urlunparse__D: p::FnDef = p::FnDef {
    name: "urlunparse",
    qualname: "urlunparse",
    module: __NAME,
    params: &[(S::components, p::Kind::Normal)],
};
pub fn urlunparse__f() -> Val {
    p::cached(&__G, 54, || p::Func::plain(&urlunparse__D, urlunparse__v, vec![]))
}
pub fn urlunsplit(mut components: Val) -> R {
    let mut scheme = Val::Unbound;
    let mut netloc = Val::Unbound;
    let mut url = Val::Unbound;
    let mut query = Val::Unbound;
    let mut fragment = Val::Unbound;
    let mut _coerce_result = Val::Unbound;
    let t188_ = p::call(&_coerce_args__f(), {
        let mut a189_ = Args::default();
        a189_.extend(&components)?;
        a189_
    })?;
    let [t190_, t191_, t192_, t193_, t194_, t195_] = p::unpack::<6>(&t188_)?;
    scheme = t190_;
    netloc = t191_;
    url = t192_;
    query = t193_;
    fragment = t194_;
    _coerce_result = t195_;
    if p::truthy(&netloc)? {
        if (p::truthy(&url)? && !p::eq_str(&p::slice(&url, &Val::None, &Val::Int(1i64), &Val::None)?, "/")?) {
            url = p::add(&__k(94), &url)?;
        }
        url = p::add(&p::add(&__k(106), &netloc)?, &url)?;
    } else {
        if p::eq_str(&p::slice(&url, &Val::None, &Val::Int(2i64), &Val::None)?, "//")? {
            url = p::add(&__k(106), &url)?;
        } else {
            if (p::truthy(&scheme)?
                && p::contains(&__g(2)?, &scheme)?
                && (!p::truthy(&url)? || p::eq_str(&p::slice(&url, &Val::None, &Val::Int(1i64), &Val::None)?, "/")?))
            {
                url = p::add(&__k(106), &url)?;
            }
        }
    }
    if p::truthy(&scheme)? {
        url = p::add(&p::add(&scheme, &__k(70))?, &url)?;
    }
    if p::truthy(&query)? {
        url = p::add(&p::add(&url, &__k(96))?, &query)?;
    }
    if p::truthy(&fragment)? {
        url = p::add(&p::add(&url, &__k(91))?, &fragment)?;
    }
    return Ok(p::call(&_coerce_result, Args::from([url.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urlunsplit__v(a: &mut [Val]) -> R {
    urlunsplit(std::mem::take(&mut a[0]))
}
static urlunsplit__D: p::FnDef = p::FnDef {
    name: "urlunsplit",
    qualname: "urlunsplit",
    module: __NAME,
    params: &[(S::components, p::Kind::Normal)],
};
pub fn urlunsplit__f() -> Val {
    p::cached(&__G, 55, || p::Func::plain(&urlunsplit__D, urlunsplit__v, vec![]))
}
pub fn urljoin(mut base: Val, mut url: Val, mut allow_fragments: Val) -> R {
    let mut _coerce_result = Val::Unbound;
    let mut bscheme = Val::Unbound;
    let mut bnetloc = Val::Unbound;
    let mut bpath = Val::Unbound;
    let mut bparams = Val::Unbound;
    let mut bquery = Val::Unbound;
    let mut bfragment = Val::Unbound;
    let mut scheme = Val::Unbound;
    let mut netloc = Val::Unbound;
    let mut path = Val::Unbound;
    let mut params = Val::Unbound;
    let mut query = Val::Unbound;
    let mut fragment = Val::Unbound;
    let mut base_parts = Val::Unbound;
    let mut segments = Val::Unbound;
    let mut resolved_path = Val::Unbound;
    let mut seg = Val::Unbound;
    if !p::truthy(&base)? {
        return Ok(url.clone());
    }
    if !p::truthy(&url)? {
        return Ok(base.clone());
    }
    let t196_ = _coerce_args(Val::tuple(vec![base.clone(), url.clone()]))?;
    let [t197_, t198_, t199_] = p::unpack::<3>(&t196_)?;
    base = t197_;
    url = t198_;
    _coerce_result = t199_;
    let t200_ = urlparse(base.clone(), __k(21), allow_fragments.clone())?;
    let [t201_, t202_, t203_, t204_, t205_, t206_] = p::unpack::<6>(&t200_)?;
    bscheme = t201_;
    bnetloc = t202_;
    bpath = t203_;
    bparams = t204_;
    bquery = t205_;
    bfragment = t206_;
    let t207_ = urlparse(url.clone(), bscheme.clone(), allow_fragments.clone())?;
    let [t208_, t209_, t210_, t211_, t212_, t213_] = p::unpack::<6>(&t207_)?;
    scheme = t208_;
    netloc = t209_;
    path = t210_;
    params = t211_;
    query = t212_;
    fragment = t213_;
    if (p::ne(&scheme, &bscheme)? || !p::contains(&__g(1)?, &scheme)?) {
        return Ok(p::call(&_coerce_result, Args::from([url.clone()]))?);
    }
    if p::contains(&__g(2)?, &scheme)? {
        if p::truthy(&netloc)? {
            return Ok(p::call(
                &_coerce_result,
                Args::from([urlunparse(Val::tuple([
                    scheme.clone(),
                    netloc.clone(),
                    path.clone(),
                    params.clone(),
                    query.clone(),
                    fragment.clone(),
                ]))?]),
            )?);
        }
        netloc = bnetloc.clone();
    }
    if (!p::truthy(&path)? && !p::truthy(&params)?) {
        path = bpath.clone();
        params = bparams.clone();
        if !p::truthy(&query)? {
            query = bquery.clone();
        }
        return Ok(p::call(
            &_coerce_result,
            Args::from([urlunparse(Val::tuple([
                scheme.clone(),
                netloc.clone(),
                path.clone(),
                params.clone(),
                query.clone(),
                fragment.clone(),
            ]))?]),
        )?);
    }
    base_parts = p::call_method(&bpath, S::split, Args::from([__k(94)]))?;
    if !p::eq_str(&p::at(&base_parts, (-1i64))?, "")? {
        p::delitem(&base_parts, &Val::Int((-1i64)))?;
    }
    if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
        segments = p::call_method(&path, S::split, Args::from([__k(94)]))?;
    } else {
        segments = p::add(&base_parts, &p::call_method(&path, S::split, Args::from([__k(94)]))?)?;
        let t214_ = p::call(
            &__k(107),
            Args::from([Val::None, p::slice(&segments, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?]),
        )?;
        p::setitem(
            &segments,
            &p::construct(T::Slice, Args::from([Val::Int(1i64), Val::Int((-1i64)), Val::None]))?,
            t214_,
        )?;
    }
    resolved_path = Val::list(vec![]);
    let mut it215_ = p::iter(&segments)?;
    'l217_: while let Some(t216_) = it215_.next()? {
        seg = t216_;
        if p::eq_str(&seg, "..")? {
            let r219_: R<()> = 'try218_: {
                p::t!('try218_, p::call_method(&resolved_path, S::pop, Args::default()));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r219_ {
                Ok(()) => {}
                Err(e220_) => {
                    if e220_.is(T::IndexError) {
                    } else {
                        return Err(e220_);
                    }
                }
            }
        } else {
            if p::eq_str(&seg, ".")? {
                continue 'l217_;
            } else {
                p::call_method(&resolved_path, S::append, Args::from([seg.clone()]))?;
            }
        }
    }
    if p::contains(&__k(108), &p::at(&segments, (-1i64))?)? {
        p::call_method(&resolved_path, S::append, Args::from([__k(21)]))?;
    }
    return Ok(p::call(
        &_coerce_result,
        Args::from([urlunparse(Val::tuple([
            scheme.clone(),
            netloc.clone(),
            {
                let t221_ = p::strs::join("/", &resolved_path)?;
                if !p::truthy(&t221_)? { __k(94) } else { t221_ }
            },
            params.clone(),
            query.clone(),
            fragment.clone(),
        ]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urljoin__v(a: &mut [Val]) -> R {
    urljoin(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static urljoin__D: p::FnDef = p::FnDef {
    name: "urljoin",
    qualname: "urljoin",
    module: __NAME,
    params: &[(S::base, p::Kind::Normal), (S::url, p::Kind::Normal), (S::allow_fragments, p::Kind::Normal)],
};
pub fn urljoin__f() -> Val {
    p::cached(&__G, 56, || p::Func::plain(&urljoin__D, urljoin__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn urldefrag(mut url: Val) -> R {
    let mut _coerce_result = Val::Unbound;
    let mut s = Val::Unbound;
    let mut n = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut a = Val::Unbound;
    let mut q = Val::Unbound;
    let mut frag = Val::Unbound;
    let mut defrag = Val::Unbound;
    let t222_ = _coerce_args(Val::tuple(vec![url.clone()]))?;
    let [t223_, t224_] = p::unpack::<2>(&t222_)?;
    url = t223_;
    _coerce_result = t224_;
    if p::contains(&url, &__k(91))? {
        let t225_ = urlparse(url.clone(), __k(21), Val::Bool(true))?;
        let [t226_, t227_, t228_, t229_, t230_, t231_] = p::unpack::<6>(&t225_)?;
        s = t226_;
        n = t227_;
        p_ = t228_;
        a = t229_;
        q = t230_;
        frag = t231_;
        defrag = urlunparse(Val::tuple([s.clone(), n.clone(), p_.clone(), a.clone(), q.clone(), __k(21)]))?;
    } else {
        frag = __k(21);
        defrag = url.clone();
    }
    return Ok(p::call(
        &_coerce_result,
        Args::from([p::call(&__g(21)?, Args::from([defrag.clone(), frag.clone()]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urldefrag__v(a: &mut [Val]) -> R {
    urldefrag(std::mem::take(&mut a[0]))
}
static urldefrag__D: p::FnDef =
    p::FnDef { name: "urldefrag", qualname: "urldefrag", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn urldefrag__f() -> Val {
    p::cached(&__G, 57, || p::Func::plain(&urldefrag__D, urldefrag__v, vec![]))
}
pub fn unquote_to_bytes(mut string: Val) -> R {
    return Ok(p::construct(T::Bytes, Args::from([_unquote_impl(string.clone())?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unquote_to_bytes__v(a: &mut [Val]) -> R {
    unquote_to_bytes(std::mem::take(&mut a[0]))
}
static unquote_to_bytes__D: p::FnDef = p::FnDef {
    name: "unquote_to_bytes",
    qualname: "unquote_to_bytes",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal)],
};
pub fn unquote_to_bytes__f() -> Val {
    p::cached(&__G, 58, || p::Func::plain(&unquote_to_bytes__D, unquote_to_bytes__v, vec![]))
}
pub fn _unquote_impl(mut string: Val) -> R {
    let mut bits = Val::Unbound;
    let mut res = Val::Unbound;
    let mut append = Val::Unbound;
    let mut item = Val::Unbound;
    if !p::truthy(&string)? {
        p::attr(&string, S::split)?;
        return Ok(__k(110));
    }
    if p::is_a(&string, T::Str) {
        string = p::call_method(&string, S::encode, Args::from([__k(111)]))?;
    }
    bits = p::call_method(&string, S::split, Args::from([__k(65)]))?;
    if p::eq(p::len(&bits)?, 1i64)? {
        return Ok(string.clone());
    }
    res = p::construct(T::ByteArray, Args::from([p::at(&bits, 0i64)?]))?;
    append = p::attr(&res, S::extend)?;
    if __g(30)?.is_none() {
        __set(30, {
            let mut d232_ = p::Dict::new();
            let mut it233_ = p::iter(&__g(29)?)?;
            while let Some(t234_) = it233_.next()? {
                let mut a = Val::Unbound;
                a = t234_;
                let mut it235_ = p::iter(&__g(29)?)?;
                while let Some(t236_) = it235_.next()? {
                    let mut b = Val::Unbound;
                    b = t236_;
                    d232_.insert(
                        p::call_method(&p::add(&a, &b)?, S::encode, Args::default())?,
                        p::call_method(&__k(112), S::fromhex, Args::from([p::add(&a, &b)?]))?,
                    )?;
                }
            }
            Val::dict(d232_)
        });
    }
    let mut it237_ = p::iter(&p::slice(&bits, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    'l239_: while let Some(t238_) = it237_.next()? {
        item = t238_;
        let r241_: R<()> = 'try240_: {
            p::t!('try240_, p::call(&append, Args::from([p::t!('try240_, p::getitem(&p::t!('try240_, __g(30)), &p::t!('try240_, p::slice(&item, &Val::None, &Val::Int(2i64), &Val::None))))])));
            p::t!('try240_, p::call(&append, Args::from([p::t!('try240_, p::slice(&item, &Val::Int(2i64), &Val::None, &Val::None))])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r241_ {
            Ok(()) => {}
            Err(e242_) => {
                if e242_.is(T::KeyError) {
                    p::call(&append, Args::from([__k(65)]))?;
                    p::call(&append, Args::from([item.clone()]))?;
                } else {
                    return Err(e242_);
                }
            }
        }
    }
    return Ok(res.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unquote_impl__v(a: &mut [Val]) -> R {
    _unquote_impl(std::mem::take(&mut a[0]))
}
static _unquote_impl__D: p::FnDef = p::FnDef {
    name: "_unquote_impl",
    qualname: "_unquote_impl",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal)],
};
pub fn _unquote_impl__f() -> Val {
    p::cached(&__G, 59, || p::Func::plain(&_unquote_impl__D, _unquote_impl__v, vec![]))
}
pub fn _generate_unquoted_parts(mut string: Val, mut encoding: Val, mut errors: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut previous_match_end = Val::Unbound;
        let mut ascii_match = Val::Unbound;
        let mut start = Val::Unbound;
        let mut end = Val::Unbound;
        previous_match_end = Val::Int(0i64);
        let mut it243_ = p::iter(&p::call_method(&__g(31)?, S::finditer, Args::from([string.clone()]))?)?;
        'l245_: while let Some(t244_) = it243_.next()? {
            ascii_match = t244_;
            let t246_ = p::call_method(&ascii_match, S::span, Args::default())?;
            let [t247_, t248_] = p::unpack::<2>(&t246_)?;
            start = t247_;
            end = t248_;
            y__.give(p::slice(&string, &previous_match_end, &start, &Val::None)?).await?;
            y__.give(p::call_method(
                &_unquote_impl(p::at(&ascii_match, 1i64)?)?,
                S::decode,
                Args::from([encoding.clone(), errors.clone()]),
            )?)
            .await?;
            previous_match_end = end.clone();
        }
        y__.give(p::slice(&string, &previous_match_end, &Val::None, &Val::None)?).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _generate_unquoted_parts__v(a: &mut [Val]) -> R {
    _generate_unquoted_parts(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _generate_unquoted_parts__D: p::FnDef = p::FnDef {
    name: "_generate_unquoted_parts",
    qualname: "_generate_unquoted_parts",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn _generate_unquoted_parts__f() -> Val {
    p::cached(&__G, 60, || p::Func::plain(&_generate_unquoted_parts__D, _generate_unquoted_parts__v, vec![]))
}
pub fn unquote(mut string: Val, mut encoding: Val, mut errors: Val) -> R {
    if p::is_a(&string, T::Bytes) {
        return Ok(p::call_method(
            &_unquote_impl(string.clone())?,
            S::decode,
            Args::from([encoding.clone(), errors.clone()]),
        )?);
    }
    if !p::contains(&string, &__k(66))? {
        p::attr(&string, S::split)?;
        return Ok(string.clone());
    }
    if encoding.is_none() {
        encoding = __k(111);
    }
    if errors.is_none() {
        errors = __k(114);
    }
    return Ok(p::strs::join("", &_generate_unquoted_parts(string.clone(), encoding.clone(), errors.clone())?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unquote__v(a: &mut [Val]) -> R {
    unquote(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static unquote__D: p::FnDef = p::FnDef {
    name: "unquote",
    qualname: "unquote",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn unquote__f() -> Val {
    p::cached(&__G, 61, || {
        p::Func::plain(&unquote__D, unquote__v, vec![Val::Unbound, Val::str("utf-8"), Val::str("replace")])
    })
}
pub fn parse_qs(
    mut qs: Val,
    mut keep_blank_values: Val,
    mut strict_parsing: Val,
    mut encoding: Val,
    mut errors: Val,
    mut max_num_fields: Val,
    mut separator: Val,
) -> R {
    let mut parsed_result = Val::Unbound;
    let mut pairs = Val::Unbound;
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    parsed_result = Val::dict(Default::default());
    pairs = parse_qsl(
        qs.clone(),
        keep_blank_values.clone(),
        strict_parsing.clone(),
        encoding.clone(),
        errors.clone(),
        max_num_fields.clone(),
        separator.clone(),
    )?;
    let mut it249_ = p::iter(&pairs)?;
    'l251_: while let Some(t250_) = it249_.next()? {
        let [t252_, t253_] = p::unpack::<2>(&t250_)?;
        name = t252_;
        value = t253_;
        if p::contains(&parsed_result, &name)? {
            p::call_method(&p::getitem(&parsed_result, &name)?, S::append, Args::from([value.clone()]))?;
        } else {
            let t254_ = Val::list(vec![value.clone()]);
            p::setitem(&parsed_result, &name, t254_)?;
        }
    }
    return Ok(parsed_result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_qs__v(a: &mut [Val]) -> R {
    parse_qs(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static parse_qs__D: p::FnDef = p::FnDef {
    name: "parse_qs",
    qualname: "parse_qs",
    module: __NAME,
    params: &[
        (S::qs, p::Kind::Normal),
        (S::keep_blank_values, p::Kind::Normal),
        (S::strict_parsing, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
        (S::max_num_fields, p::Kind::Normal),
        (S::separator, p::Kind::Normal),
    ],
};
pub fn parse_qs__f() -> Val {
    p::cached(&__G, 62, || {
        p::Func::plain(
            &parse_qs__D,
            parse_qs__v,
            vec![
                Val::Unbound,
                Val::Bool(false),
                Val::Bool(false),
                Val::str("utf-8"),
                Val::str("replace"),
                Val::None,
                Val::str("&"),
            ],
        )
    })
}
static parse_qsl__unquote_255__D: p::FnDef = p::FnDef {
    name: "_unquote",
    qualname: "parse_qsl.<locals>._unquote",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal)],
};
pub fn parse_qsl__unquote_256(mut s: Val) -> R {
    return Ok(unquote_to_bytes(p::call_method(&s, S::replace, Args::from([__k(118), __k(119)]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_qsl__unquote_256__v(a: &mut [Val]) -> R {
    parse_qsl__unquote_256(std::mem::take(&mut a[0]))
}
static parse_qsl__unquote_256__D: p::FnDef = p::FnDef {
    name: "_unquote",
    qualname: "parse_qsl.<locals>._unquote",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal)],
};
pub fn parse_qsl(
    mut qs: Val,
    mut keep_blank_values: Val,
    mut strict_parsing: Val,
    mut encoding: Val,
    mut errors: Val,
    mut max_num_fields: Val,
    mut separator: Val,
) -> R {
    let mut eq = Val::Unbound;
    let mut _unquote = Val::Unbound;
    let mut num_fields = Val::Unbound;
    let mut r = Val::Unbound;
    let mut name_value = Val::Unbound;
    let mut name = Val::Unbound;
    let mut has_eq = Val::Unbound;
    let mut value = Val::Unbound;
    if (!p::truthy(&separator)? || !(p::is_a(&separator, T::Str) || p::is_a(&separator, T::Bytes))) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(115)]))?);
            return Err(e);
        }
    }
    if p::is_a(&qs, T::Str) {
        if !p::is_a(&separator, T::Str) {
            separator = p::construct(T::Str, Args::from([separator.clone(), __k(59)]))?;
        }
        eq = __k(116);
        _unquote = {
            let encoding = encoding.clone();
            let errors = errors.clone();
            p::Func::closure(
                &parse_qsl__unquote_255__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut encoding = encoding.clone();
                    let mut errors = errors.clone();
                    let mut s = std::mem::take(&mut a__[0]);
                    return Ok(unquote_plus(s.clone(), encoding.clone(), errors.clone())?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
    } else {
        if !p::truthy(&qs)? {
            return Ok(Val::list(vec![]));
        }
        qs = p::construct(T::Bytes, Args::from([p::construct(T::MemoryView, Args::from([qs.clone()]))?]))?;
        if p::is_a(&separator, T::Str) {
            separator = p::construct(T::Bytes, Args::from([separator.clone(), __k(59)]))?;
        }
        eq = __k(117);
        _unquote = p::Func::plain(&parse_qsl__unquote_256__D, parse_qsl__unquote_256__v, vec![]);
    }
    if !p::truthy(&qs)? {
        return Ok(Val::list(vec![]));
    }
    if !max_num_fields.is_none() {
        num_fields = p::add(1i64, &p::call_method(&qs, S::count, Args::from([separator.clone()]))?)?;
        if p::lt(&max_num_fields, &num_fields)? {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(120)]))?);
                return Err(e);
            }
        }
    }
    r = Val::list(vec![]);
    let mut it257_ = p::iter(&p::call_method(&qs, S::split, Args::from([separator.clone()]))?)?;
    'l259_: while let Some(t258_) = it257_.next()? {
        name_value = t258_;
        if (p::truthy(&name_value)? || p::truthy(&strict_parsing)?) {
            let t260_ = p::call_method(&name_value, S::partition, Args::from([eq.clone()]))?;
            let [t261_, t262_, t263_] = p::unpack::<3>(&t260_)?;
            name = t261_;
            has_eq = t262_;
            value = t263_;
            if (!p::truthy(&has_eq)? && p::truthy(&strict_parsing)?) {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([p::modulo(&__k(121), &Val::tuple([name_value.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
            if (p::truthy(&value)? || p::truthy(&keep_blank_values)?) {
                name = p::call(&_unquote, Args::from([name.clone()]))?;
                value = p::call(&_unquote, Args::from([value.clone()]))?;
                p::call_method(&r, S::append, Args::from([Val::tuple([name.clone(), value.clone()])]))?;
            }
        }
    }
    return Ok(r.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parse_qsl__v(a: &mut [Val]) -> R {
    parse_qsl(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static parse_qsl__D: p::FnDef = p::FnDef {
    name: "parse_qsl",
    qualname: "parse_qsl",
    module: __NAME,
    params: &[
        (S::qs, p::Kind::Normal),
        (S::keep_blank_values, p::Kind::Normal),
        (S::strict_parsing, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
        (S::max_num_fields, p::Kind::Normal),
        (S::separator, p::Kind::Normal),
    ],
};
pub fn parse_qsl__f() -> Val {
    p::cached(&__G, 63, || {
        p::Func::plain(
            &parse_qsl__D,
            parse_qsl__v,
            vec![
                Val::Unbound,
                Val::Bool(false),
                Val::Bool(false),
                Val::str("utf-8"),
                Val::str("replace"),
                Val::None,
                Val::str("&"),
            ],
        )
    })
}
pub fn unquote_plus(mut string: Val, mut encoding: Val, mut errors: Val) -> R {
    string = p::call_method(&string, S::replace, Args::from([__k(122), __k(123)]))?;
    return Ok(unquote(string.clone(), encoding.clone(), errors.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unquote_plus__v(a: &mut [Val]) -> R {
    unquote_plus(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static unquote_plus__D: p::FnDef = p::FnDef {
    name: "unquote_plus",
    qualname: "unquote_plus",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal), (S::encoding, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn unquote_plus__f() -> Val {
    p::cached(&__G, 64, || {
        p::Func::plain(&unquote_plus__D, unquote_plus__v, vec![Val::Unbound, Val::str("utf-8"), Val::str("replace")])
    })
}
pub fn __getattr__(mut name: Val) -> R {
    if p::eq_str(&name, "Quoter")? {
        p::weak::warnings::warn(Args::from([__k(125), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
        return Ok(__g(34)?);
    }
    {
        let e = p::raised(p::construct(
            T::AttributeError,
            Args::from([{
                let mut s264_ = String::new();
                s264_.push_str("module ");
                p::piece(&mut s264_, &__k(127), 'r', "")?;
                s264_.push_str(" has no attribute ");
                p::piece(&mut s264_, &name, 'r', "")?;
                Val::str(s264_)
            }]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn __getattr____v(a: &mut [Val]) -> R {
    __getattr__(std::mem::take(&mut a[0]))
}
static __getattr____D: p::FnDef =
    p::FnDef { name: "__getattr__", qualname: "__getattr__", module: __NAME, params: &[(S::name, p::Kind::Normal)] };
pub fn __getattr____f() -> Val {
    p::cached(&__G, 65, || p::Func::plain(&__getattr____D, __getattr____v, vec![]))
}
pub fn _Quoter___init___265(mut self_: Val, mut safe: Val) -> R {
    let t266_ = p::call_method(&__g(32)?, S::union, Args::from([safe.clone()]))?;
    p::set_attr(&self_, S::safe, t266_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Quoter___init___265__v(a: &mut [Val]) -> R {
    _Quoter___init___265(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Quoter___init___265__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_Quoter.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::safe, p::Kind::Normal)],
};
pub fn _Quoter___repr___267(mut self_: Val) -> R {
    return Ok({
        let mut s268_ = String::new();
        s268_.push_str("<Quoter ");
        p::piece(&mut s268_, &p::construct(T::Dict, Args::from([self_.clone()]))?, 'r', "")?;
        s268_.push_str(">");
        Val::str(s268_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Quoter___repr___267__v(a: &mut [Val]) -> R {
    _Quoter___repr___267(std::mem::take(&mut a[0]))
}
static _Quoter___repr___267__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "_Quoter.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn _Quoter___missing___269(mut self_: Val, mut b: Val) -> R {
    let mut res = Val::Unbound;
    res = (if p::contains(&p::attr(&self_, S::safe)?, &b)? {
        p::builtins::chr(&b)?
    } else {
        p::call_method(&__k(129), S::format, Args::from([b.clone()]))?
    });
    let t270_ = res.clone();
    p::setitem(&self_, &b, t270_)?;
    return Ok(res.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Quoter___missing___269__v(a: &mut [Val]) -> R {
    _Quoter___missing___269(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Quoter___missing___269__D: p::FnDef = p::FnDef {
    name: "__missing__",
    qualname: "_Quoter.__missing__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn quote(mut string: Val, mut safe: Val, mut encoding: Val, mut errors: Val) -> R {
    if p::is_a(&string, T::Str) {
        if !p::truthy(&string)? {
            return Ok(string.clone());
        }
        if encoding.is_none() {
            encoding = __k(111);
        }
        if errors.is_none() {
            errors = __k(60);
        }
        string = p::call_method(&string, S::encode, Args::from([encoding.clone(), errors.clone()]))?;
    } else {
        if !encoding.is_none() {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(130)]))?);
                return Err(e);
            }
        }
        if !errors.is_none() {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(131)]))?);
                return Err(e);
            }
        }
    }
    return Ok(quote_from_bytes(string.clone(), safe.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote__v(a: &mut [Val]) -> R {
    quote(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static quote__D: p::FnDef = p::FnDef {
    name: "quote",
    qualname: "quote",
    module: __NAME,
    params: &[
        (S::string, p::Kind::Normal),
        (S::safe, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
    ],
};
pub fn quote__f() -> Val {
    p::cached(&__G, 66, || p::Func::plain(&quote__D, quote__v, vec![Val::Unbound, Val::str("/"), Val::None, Val::None]))
}
pub fn quote_plus(mut string: Val, mut safe: Val, mut encoding: Val, mut errors: Val) -> R {
    let mut space = Val::Unbound;
    if ((p::is_a(&string, T::Str) && !p::contains(&string, &__k(123))?)
        || (p::is_a(&string, T::Bytes) && !p::contains(&string, &__k(119))?))
    {
        return Ok(quote(string.clone(), safe.clone(), encoding.clone(), errors.clone())?);
    }
    if p::is_a(&safe, T::Str) {
        space = __k(123);
    } else {
        space = __k(119);
    }
    string = quote(string.clone(), p::add(&safe, &space)?, encoding.clone(), errors.clone())?;
    return Ok(p::call_method(&string, S::replace, Args::from([__k(123), __k(122)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote_plus__v(a: &mut [Val]) -> R {
    quote_plus(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static quote_plus__D: p::FnDef = p::FnDef {
    name: "quote_plus",
    qualname: "quote_plus",
    module: __NAME,
    params: &[
        (S::string, p::Kind::Normal),
        (S::safe, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
    ],
};
pub fn quote_plus__f() -> Val {
    p::cached(&__G, 67, || {
        p::Func::plain(&quote_plus__D, quote_plus__v, vec![Val::Unbound, Val::str(""), Val::None, Val::None])
    })
}
pub fn _byte_quoter_factory_271(mut safe: Val) -> R {
    return Ok(p::attr(&p::call(&__g(34)?, Args::from([safe.clone()]))?, S::__getitem__)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _byte_quoter_factory_271__v(a: &mut [Val]) -> R {
    _byte_quoter_factory_271(std::mem::take(&mut a[0]))
}
static _byte_quoter_factory_271__D: p::FnDef = p::FnDef {
    name: "_byte_quoter_factory",
    qualname: "_byte_quoter_factory",
    module: __NAME,
    params: &[(S::safe, p::Kind::Normal)],
};
pub fn quote_from_bytes(mut bs: Val, mut safe: Val) -> R {
    let mut quoter = Val::Unbound;
    let mut bs_len = Val::Unbound;
    let mut chunk_size = Val::Unbound;
    let mut chunks = Val::Unbound;
    if !(p::is_a(&bs, T::Bytes) || p::is_a(&bs, T::ByteArray)) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(133)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&bs)? {
        return Ok(__k(21));
    }
    if p::is_a(&safe, T::Str) {
        safe = p::call_method(&safe, S::encode, Args::from([__k(59), __k(134)]))?;
    } else {
        safe = p::construct(
            T::Bytes,
            Args::from([{
                let mut v272_: Vec<Val> = vec![];
                let mut it273_ = p::iter(&safe)?;
                while let Some(t274_) = it273_.next()? {
                    let mut c = Val::Unbound;
                    c = t274_;
                    if !p::lt(&c, 128i64)? {
                        continue;
                    }
                    v272_.push(c.clone());
                }
                Val::list(v272_)
            }]),
        )?;
    }
    if !p::truthy(&p::call_method(&bs, S::rstrip, Args::from([p::add(&__g(33)?, &safe)?]))?)? {
        return Ok(p::call_method(&bs, S::decode, Args::default())?);
    }
    quoter = p::call(&__g(35)?, Args::from([safe.clone()]))?;
    if p::lt(
        &{
            let t275_ = Val::Int(p::len(&bs.clone())?);
            bs_len = t275_.clone();
            t275_
        },
        200000i64,
    )? {
        return Ok(p::strs::join("", &p::call(&__k(135), Args::from([quoter.clone(), bs.clone()]))?)?);
    } else {
        chunk_size = p::math::isqrt(Args::from([bs_len.clone()]))?;
        chunks = {
            let mut v276_: Vec<Val> = vec![];
            let mut it277_ = p::range_iter(&[Val::Int(0i64), bs_len.clone(), chunk_size.clone()])?;
            while let Some(t278_) = it277_.next()? {
                let mut i = Val::Unbound;
                i = t278_;
                v276_.push(p::strs::join(
                    "",
                    &p::call(
                        &__k(135),
                        Args::from([quoter.clone(), p::slice(&bs, &i, &p::add(&i, &chunk_size)?, &Val::None)?]),
                    )?,
                )?);
            }
            Val::list(v276_)
        };
        return Ok(p::strs::join("", &chunks)?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote_from_bytes__v(a: &mut [Val]) -> R {
    quote_from_bytes(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static quote_from_bytes__D: p::FnDef = p::FnDef {
    name: "quote_from_bytes",
    qualname: "quote_from_bytes",
    module: __NAME,
    params: &[(S::bs, p::Kind::Normal), (S::safe, p::Kind::Normal)],
};
pub fn quote_from_bytes__f() -> Val {
    p::cached(&__G, 68, || p::Func::plain(&quote_from_bytes__D, quote_from_bytes__v, vec![Val::Unbound, Val::str("/")]))
}
pub fn urlencode(
    mut query: Val,
    mut doseq: Val,
    mut safe: Val,
    mut encoding: Val,
    mut errors: Val,
    mut quote_via: Val,
) -> R {
    let mut err = Val::Unbound;
    let mut l = Val::Unbound;
    let mut k = Val::Unbound;
    let mut v = Val::Unbound;
    let mut x = Val::Unbound;
    let mut elt = Val::Unbound;
    if p::has_attr(&query, S::items)? {
        query = p::call_method(&query, S::items, Args::default())?;
    } else {
        let r280_: R<()> = 'try279_: {
            if ((p::t!('try279_, p::len(&query)) != 0) && !p::is_a(&p::t!('try279_, p::at(&query, 0i64)), T::Tuple)) {
                {
                    let e = p::raised(__k(136));
                    break 'try279_ Err(e);
                }
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r280_ {
            Ok(()) => {}
            Err(e281_) => {
                if e281_.is(T::TypeError) {
                    err = e281_.val();
                    {
                        let e = p::raised_from(p::construct(T::TypeError, Args::from([__k(137)]))?, err.clone())
                            .during(&e281_);
                        return Err(e);
                    }
                } else {
                    return Err(e281_);
                }
            }
        }
    }
    l = Val::list(vec![]);
    if !p::truthy(&doseq)? {
        let mut it282_ = p::iter(&query)?;
        'l284_: while let Some(t283_) = it282_.next()? {
            let [t285_, t286_] = p::unpack::<2>(&t283_)?;
            k = t285_;
            v = t286_;
            if p::is_a(&k, T::Bytes) {
                k = p::call(&quote_via, Args::from([k.clone(), safe.clone()]))?;
            } else {
                k = p::call(
                    &quote_via,
                    Args::from([Val::Str(p::str(&k)?), safe.clone(), encoding.clone(), errors.clone()]),
                )?;
            }
            if p::is_a(&v, T::Bytes) {
                v = p::call(&quote_via, Args::from([v.clone(), safe.clone()]))?;
            } else {
                v = p::call(
                    &quote_via,
                    Args::from([Val::Str(p::str(&v)?), safe.clone(), encoding.clone(), errors.clone()]),
                )?;
            }
            p::call_method(&l, S::append, Args::from([p::add(&p::add(&k, &__k(116))?, &v)?]))?;
        }
    } else {
        let mut it287_ = p::iter(&query)?;
        'l289_: while let Some(t288_) = it287_.next()? {
            let [t290_, t291_] = p::unpack::<2>(&t288_)?;
            k = t290_;
            v = t291_;
            if p::is_a(&k, T::Bytes) {
                k = p::call(&quote_via, Args::from([k.clone(), safe.clone()]))?;
            } else {
                k = p::call(
                    &quote_via,
                    Args::from([Val::Str(p::str(&k)?), safe.clone(), encoding.clone(), errors.clone()]),
                )?;
            }
            if p::is_a(&v, T::Bytes) {
                v = p::call(&quote_via, Args::from([v.clone(), safe.clone()]))?;
                p::call_method(&l, S::append, Args::from([p::add(&p::add(&k, &__k(116))?, &v)?]))?;
            } else {
                if p::is_a(&v, T::Str) {
                    v = p::call(&quote_via, Args::from([v.clone(), safe.clone(), encoding.clone(), errors.clone()]))?;
                    p::call_method(&l, S::append, Args::from([p::add(&p::add(&k, &__k(116))?, &v)?]))?;
                } else {
                    let r293_: R<()> = 'try292_: {
                        x = Val::Int(p::t!('try292_, p::len(&v)));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r293_ {
                        Ok(()) => {
                            let mut it295_ = p::iter(&v)?;
                            'l297_: while let Some(t296_) = it295_.next()? {
                                elt = t296_;
                                if p::is_a(&elt, T::Bytes) {
                                    elt = p::call(&quote_via, Args::from([elt.clone(), safe.clone()]))?;
                                } else {
                                    elt = p::call(
                                        &quote_via,
                                        Args::from([
                                            Val::Str(p::str(&elt)?),
                                            safe.clone(),
                                            encoding.clone(),
                                            errors.clone(),
                                        ]),
                                    )?;
                                }
                                p::call_method(&l, S::append, Args::from([p::add(&p::add(&k, &__k(116))?, &elt)?]))?;
                            }
                        }
                        Err(e294_) => {
                            if e294_.is(T::TypeError) {
                                v = p::call(
                                    &quote_via,
                                    Args::from([Val::Str(p::str(&v)?), safe.clone(), encoding.clone(), errors.clone()]),
                                )?;
                                p::call_method(&l, S::append, Args::from([p::add(&p::add(&k, &__k(116))?, &v)?]))?;
                            } else {
                                return Err(e294_);
                            }
                        }
                    }
                }
            }
        }
    }
    return Ok(p::strs::join("&", &l)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn urlencode__v(a: &mut [Val]) -> R {
    urlencode(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static urlencode__D: p::FnDef = p::FnDef {
    name: "urlencode",
    qualname: "urlencode",
    module: __NAME,
    params: &[
        (S::query, p::Kind::Normal),
        (S::doseq, p::Kind::Normal),
        (S::safe, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
        (S::quote_via, p::Kind::Normal),
    ],
};
pub fn urlencode__f() -> Val {
    p::cached(&__G, 70, || {
        p::Func::plain(
            &urlencode__D,
            urlencode__v,
            vec![Val::Unbound, Val::Bool(false), Val::str(""), Val::None, Val::None, __g(69).unwrap_or_default()],
        )
    })
}
pub fn to_bytes(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(138), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_to_bytes(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn to_bytes__v(a: &mut [Val]) -> R {
    to_bytes(std::mem::take(&mut a[0]))
}
static to_bytes__D: p::FnDef =
    p::FnDef { name: "to_bytes", qualname: "to_bytes", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn to_bytes__f() -> Val {
    p::cached(&__G, 71, || p::Func::plain(&to_bytes__D, to_bytes__v, vec![]))
}
pub fn _to_bytes(mut url: Val) -> R {
    if p::is_a(&url, T::Str) {
        let r299_: R<()> = 'try298_: {
            url = p::t!('try298_, p::call_method(&p::t!('try298_, p::call_method(&url, S::encode, Args::from([__k(139)]))), S::decode, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r299_ {
            Ok(()) => {}
            Err(e300_) => {
                if e300_.is(T::UnicodeError) {
                    {
                        let e = p::raised(p::construct(
                            T::UnicodeError,
                            Args::from([p::add(&p::add(&__k(140), &Val::Str(p::repr(&url)?))?, &__k(141))?]),
                        )?)
                        .during(&e300_);
                        return Err(e);
                    }
                } else {
                    return Err(e300_);
                }
            }
        }
    }
    return Ok(url.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _to_bytes__v(a: &mut [Val]) -> R {
    _to_bytes(std::mem::take(&mut a[0]))
}
static _to_bytes__D: p::FnDef =
    p::FnDef { name: "_to_bytes", qualname: "_to_bytes", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _to_bytes__f() -> Val {
    p::cached(&__G, 72, || p::Func::plain(&_to_bytes__D, _to_bytes__v, vec![]))
}
pub fn unwrap(mut url: Val) -> R {
    url = p::call_method(&Val::Str(p::str(&url)?), S::strip, Args::default())?;
    if (p::eq_str(&p::slice(&url, &Val::None, &Val::Int(1i64), &Val::None)?, "<")?
        && p::eq_str(&p::slice(&url, &Val::Int((-1i64)), &Val::None, &Val::None)?, ">")?)
    {
        url = p::call_method(
            &p::slice(&url, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?,
            S::strip,
            Args::default(),
        )?;
    }
    if p::eq_str(&p::slice(&url, &Val::None, &Val::Int(4i64), &Val::None)?, "URL:")? {
        url = p::call_method(&p::slice(&url, &Val::Int(4i64), &Val::None, &Val::None)?, S::strip, Args::default())?;
    }
    return Ok(url.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unwrap__v(a: &mut [Val]) -> R {
    unwrap(std::mem::take(&mut a[0]))
}
static unwrap__D: p::FnDef =
    p::FnDef { name: "unwrap", qualname: "unwrap", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn unwrap__f() -> Val {
    p::cached(&__G, 73, || p::Func::plain(&unwrap__D, unwrap__v, vec![]))
}
pub fn splittype(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(142), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splittype(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splittype__v(a: &mut [Val]) -> R {
    splittype(std::mem::take(&mut a[0]))
}
static splittype__D: p::FnDef =
    p::FnDef { name: "splittype", qualname: "splittype", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn splittype__f() -> Val {
    p::cached(&__G, 74, || p::Func::plain(&splittype__D, splittype__v, vec![]))
}
pub fn _splittype(mut url: Val) -> R {
    let mut r#match = Val::Unbound;
    let mut scheme = Val::Unbound;
    let mut data = Val::Unbound;
    if __g(36)?.is_none() {
        __set(36, p::re::compile(Args::from([__k(143), __k(144)]))?);
    }
    r#match = p::call_method(&__g(36)?, S::r#match, Args::from([url.clone()]))?;
    if p::truthy(&r#match)? {
        let t301_ = p::call_method(&r#match, S::groups, Args::default())?;
        let [t302_, t303_] = p::unpack::<2>(&t301_)?;
        scheme = t302_;
        data = t303_;
        return Ok(Val::tuple([p::call_method(&scheme, S::lower, Args::default())?, data.clone()]));
    }
    return Ok(Val::tuple([Val::None, url.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splittype__v(a: &mut [Val]) -> R {
    _splittype(std::mem::take(&mut a[0]))
}
static _splittype__D: p::FnDef =
    p::FnDef { name: "_splittype", qualname: "_splittype", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splittype__f() -> Val {
    p::cached(&__G, 75, || p::Func::plain(&_splittype__D, _splittype__v, vec![]))
}
pub fn splithost(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(145), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splithost(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splithost__v(a: &mut [Val]) -> R {
    splithost(std::mem::take(&mut a[0]))
}
static splithost__D: p::FnDef =
    p::FnDef { name: "splithost", qualname: "splithost", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn splithost__f() -> Val {
    p::cached(&__G, 76, || p::Func::plain(&splithost__D, splithost__v, vec![]))
}
pub fn _splithost(mut url: Val) -> R {
    let mut r#match = Val::Unbound;
    let mut host_port = Val::Unbound;
    let mut path = Val::Unbound;
    if __g(37)?.is_none() {
        __set(37, p::re::compile(Args::from([__k(146), __k(144)]))?);
    }
    r#match = p::call_method(&__g(37)?, S::r#match, Args::from([url.clone()]))?;
    if p::truthy(&r#match)? {
        let t304_ = p::call_method(&r#match, S::groups, Args::default())?;
        let [t305_, t306_] = p::unpack::<2>(&t304_)?;
        host_port = t305_;
        path = t306_;
        if (p::truthy(&path)? && !p::eq_str(&p::at(&path, 0i64)?, "/")?) {
            path = p::add(&__k(94), &path)?;
        }
        return Ok(Val::tuple([host_port.clone(), path.clone()]));
    }
    return Ok(Val::tuple([Val::None, url.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splithost__v(a: &mut [Val]) -> R {
    _splithost(std::mem::take(&mut a[0]))
}
static _splithost__D: p::FnDef =
    p::FnDef { name: "_splithost", qualname: "_splithost", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splithost__f() -> Val {
    p::cached(&__G, 77, || p::Func::plain(&_splithost__D, _splithost__v, vec![]))
}
pub fn splituser(mut host: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(147), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splituser(host.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splituser__v(a: &mut [Val]) -> R {
    splituser(std::mem::take(&mut a[0]))
}
static splituser__D: p::FnDef =
    p::FnDef { name: "splituser", qualname: "splituser", module: __NAME, params: &[(S::host, p::Kind::Normal)] };
pub fn splituser__f() -> Val {
    p::cached(&__G, 78, || p::Func::plain(&splituser__D, splituser__v, vec![]))
}
pub fn _splituser(mut host: Val) -> R {
    let mut user = Val::Unbound;
    let mut delim = Val::Unbound;
    let t307_ = p::call_method(&host, S::rpartition, Args::from([__k(69)]))?;
    let [t308_, t309_, t310_] = p::unpack::<3>(&t307_)?;
    user = t308_;
    delim = t309_;
    host = t310_;
    return Ok(Val::tuple([(if p::truthy(&delim)? { user.clone() } else { Val::None }), host.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splituser__v(a: &mut [Val]) -> R {
    _splituser(std::mem::take(&mut a[0]))
}
static _splituser__D: p::FnDef =
    p::FnDef { name: "_splituser", qualname: "_splituser", module: __NAME, params: &[(S::host, p::Kind::Normal)] };
pub fn _splituser__f() -> Val {
    p::cached(&__G, 79, || p::Func::plain(&_splituser__D, _splituser__v, vec![]))
}
pub fn splitpasswd(mut user: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(148), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitpasswd(user.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitpasswd__v(a: &mut [Val]) -> R {
    splitpasswd(std::mem::take(&mut a[0]))
}
static splitpasswd__D: p::FnDef =
    p::FnDef { name: "splitpasswd", qualname: "splitpasswd", module: __NAME, params: &[(S::user, p::Kind::Normal)] };
pub fn splitpasswd__f() -> Val {
    p::cached(&__G, 80, || p::Func::plain(&splitpasswd__D, splitpasswd__v, vec![]))
}
pub fn _splitpasswd(mut user: Val) -> R {
    let mut delim = Val::Unbound;
    let mut passwd = Val::Unbound;
    let t311_ = p::call_method(&user, S::partition, Args::from([__k(70)]))?;
    let [t312_, t313_, t314_] = p::unpack::<3>(&t311_)?;
    user = t312_;
    delim = t313_;
    passwd = t314_;
    return Ok(Val::tuple([user.clone(), (if p::truthy(&delim)? { passwd.clone() } else { Val::None })]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitpasswd__v(a: &mut [Val]) -> R {
    _splitpasswd(std::mem::take(&mut a[0]))
}
static _splitpasswd__D: p::FnDef =
    p::FnDef { name: "_splitpasswd", qualname: "_splitpasswd", module: __NAME, params: &[(S::user, p::Kind::Normal)] };
pub fn _splitpasswd__f() -> Val {
    p::cached(&__G, 81, || p::Func::plain(&_splitpasswd__D, _splitpasswd__v, vec![]))
}
pub fn splitport(mut host: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(149), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitport(host.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitport__v(a: &mut [Val]) -> R {
    splitport(std::mem::take(&mut a[0]))
}
static splitport__D: p::FnDef =
    p::FnDef { name: "splitport", qualname: "splitport", module: __NAME, params: &[(S::host, p::Kind::Normal)] };
pub fn splitport__f() -> Val {
    p::cached(&__G, 82, || p::Func::plain(&splitport__D, splitport__v, vec![]))
}
pub fn _splitport(mut host: Val) -> R {
    let mut r#match = Val::Unbound;
    let mut port = Val::Unbound;
    if __g(38)?.is_none() {
        __set(38, p::re::compile(Args::from([__k(150), __k(144)]))?);
    }
    r#match = p::call_method(&__g(38)?, S::fullmatch, Args::from([host.clone()]))?;
    if p::truthy(&r#match)? {
        let t315_ = p::call_method(&r#match, S::groups, Args::default())?;
        let [t316_, t317_] = p::unpack::<2>(&t315_)?;
        host = t316_;
        port = t317_;
        if p::truthy(&port)? {
            return Ok(Val::tuple([host.clone(), port.clone()]));
        }
    }
    return Ok(Val::tuple([host.clone(), Val::None]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitport__v(a: &mut [Val]) -> R {
    _splitport(std::mem::take(&mut a[0]))
}
static _splitport__D: p::FnDef =
    p::FnDef { name: "_splitport", qualname: "_splitport", module: __NAME, params: &[(S::host, p::Kind::Normal)] };
pub fn _splitport__f() -> Val {
    p::cached(&__G, 83, || p::Func::plain(&_splitport__D, _splitport__v, vec![]))
}
pub fn splitnport(mut host: Val, mut defport: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(151), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitnport(host.clone(), defport.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitnport__v(a: &mut [Val]) -> R {
    splitnport(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static splitnport__D: p::FnDef = p::FnDef {
    name: "splitnport",
    qualname: "splitnport",
    module: __NAME,
    params: &[(S::host, p::Kind::Normal), (S::defport, p::Kind::Normal)],
};
pub fn splitnport__f() -> Val {
    p::cached(&__G, 84, || p::Func::plain(&splitnport__D, splitnport__v, vec![Val::Unbound, Val::Int((-1i64))]))
}
pub fn _splitnport(mut host: Val, mut defport: Val) -> R {
    let mut delim = Val::Unbound;
    let mut port = Val::Unbound;
    let mut nport = Val::Unbound;
    let t318_ = p::call_method(&host, S::rpartition, Args::from([__k(70)]))?;
    let [t319_, t320_, t321_] = p::unpack::<3>(&t318_)?;
    host = t319_;
    delim = t320_;
    port = t321_;
    if !p::truthy(&delim)? {
        host = port.clone();
    } else {
        if p::truthy(&port)? {
            if (p::truthy(&p::call_method(&port, S::isdigit, Args::default())?)?
                && p::truthy(&p::call_method(&port, S::isascii, Args::default())?)?)
            {
                nport = p::builtins::to_int(&port)?;
            } else {
                nport = Val::None;
            }
            return Ok(Val::tuple([host.clone(), nport.clone()]));
        }
    }
    return Ok(Val::tuple([host.clone(), defport.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitnport__v(a: &mut [Val]) -> R {
    _splitnport(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _splitnport__D: p::FnDef = p::FnDef {
    name: "_splitnport",
    qualname: "_splitnport",
    module: __NAME,
    params: &[(S::host, p::Kind::Normal), (S::defport, p::Kind::Normal)],
};
pub fn _splitnport__f() -> Val {
    p::cached(&__G, 85, || p::Func::plain(&_splitnport__D, _splitnport__v, vec![Val::Unbound, Val::Int((-1i64))]))
}
pub fn splitquery(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(152), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitquery(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitquery__v(a: &mut [Val]) -> R {
    splitquery(std::mem::take(&mut a[0]))
}
static splitquery__D: p::FnDef =
    p::FnDef { name: "splitquery", qualname: "splitquery", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn splitquery__f() -> Val {
    p::cached(&__G, 86, || p::Func::plain(&splitquery__D, splitquery__v, vec![]))
}
pub fn _splitquery(mut url: Val) -> R {
    let mut path = Val::Unbound;
    let mut delim = Val::Unbound;
    let mut query = Val::Unbound;
    let t322_ = p::call_method(&url, S::rpartition, Args::from([__k(96)]))?;
    let [t323_, t324_, t325_] = p::unpack::<3>(&t322_)?;
    path = t323_;
    delim = t324_;
    query = t325_;
    if p::truthy(&delim)? {
        return Ok(Val::tuple([path.clone(), query.clone()]));
    }
    return Ok(Val::tuple([url.clone(), Val::None]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitquery__v(a: &mut [Val]) -> R {
    _splitquery(std::mem::take(&mut a[0]))
}
static _splitquery__D: p::FnDef =
    p::FnDef { name: "_splitquery", qualname: "_splitquery", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splitquery__f() -> Val {
    p::cached(&__G, 87, || p::Func::plain(&_splitquery__D, _splitquery__v, vec![]))
}
pub fn splittag(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(153), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splittag(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splittag__v(a: &mut [Val]) -> R {
    splittag(std::mem::take(&mut a[0]))
}
static splittag__D: p::FnDef =
    p::FnDef { name: "splittag", qualname: "splittag", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn splittag__f() -> Val {
    p::cached(&__G, 88, || p::Func::plain(&splittag__D, splittag__v, vec![]))
}
pub fn _splittag(mut url: Val) -> R {
    let mut path = Val::Unbound;
    let mut delim = Val::Unbound;
    let mut tag = Val::Unbound;
    let t326_ = p::call_method(&url, S::rpartition, Args::from([__k(91)]))?;
    let [t327_, t328_, t329_] = p::unpack::<3>(&t326_)?;
    path = t327_;
    delim = t328_;
    tag = t329_;
    if p::truthy(&delim)? {
        return Ok(Val::tuple([path.clone(), tag.clone()]));
    }
    return Ok(Val::tuple([url.clone(), Val::None]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splittag__v(a: &mut [Val]) -> R {
    _splittag(std::mem::take(&mut a[0]))
}
static _splittag__D: p::FnDef =
    p::FnDef { name: "_splittag", qualname: "_splittag", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splittag__f() -> Val {
    p::cached(&__G, 89, || p::Func::plain(&_splittag__D, _splittag__v, vec![]))
}
pub fn splitattr(mut url: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(154), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitattr(url.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitattr__v(a: &mut [Val]) -> R {
    splitattr(std::mem::take(&mut a[0]))
}
static splitattr__D: p::FnDef =
    p::FnDef { name: "splitattr", qualname: "splitattr", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn splitattr__f() -> Val {
    p::cached(&__G, 90, || p::Func::plain(&splitattr__D, splitattr__v, vec![]))
}
pub fn _splitattr(mut url: Val) -> R {
    let mut words = Val::Unbound;
    words = p::call_method(&url, S::split, Args::from([__k(93)]))?;
    return Ok(Val::tuple([p::at(&words, 0i64)?, p::slice(&words, &Val::Int(1i64), &Val::None, &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitattr__v(a: &mut [Val]) -> R {
    _splitattr(std::mem::take(&mut a[0]))
}
static _splitattr__D: p::FnDef =
    p::FnDef { name: "_splitattr", qualname: "_splitattr", module: __NAME, params: &[(S::url, p::Kind::Normal)] };
pub fn _splitattr__f() -> Val {
    p::cached(&__G, 91, || p::Func::plain(&_splitattr__D, _splitattr__v, vec![]))
}
pub fn splitvalue(mut attr: Val) -> R {
    p::weak::warnings::warn(Args::from([__k(155), __k(126)]).with(S::stacklevel, Val::Int(2i64)))?;
    return Ok(_splitvalue(attr.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitvalue__v(a: &mut [Val]) -> R {
    splitvalue(std::mem::take(&mut a[0]))
}
static splitvalue__D: p::FnDef =
    p::FnDef { name: "splitvalue", qualname: "splitvalue", module: __NAME, params: &[(S::attr, p::Kind::Normal)] };
pub fn splitvalue__f() -> Val {
    p::cached(&__G, 92, || p::Func::plain(&splitvalue__D, splitvalue__v, vec![]))
}
pub fn _splitvalue(mut attr: Val) -> R {
    let mut delim = Val::Unbound;
    let mut value = Val::Unbound;
    let t330_ = p::call_method(&attr, S::partition, Args::from([__k(116)]))?;
    let [t331_, t332_, t333_] = p::unpack::<3>(&t330_)?;
    attr = t331_;
    delim = t332_;
    value = t333_;
    return Ok(Val::tuple([attr.clone(), (if p::truthy(&delim)? { value.clone() } else { Val::None })]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitvalue__v(a: &mut [Val]) -> R {
    _splitvalue(std::mem::take(&mut a[0]))
}
static _splitvalue__D: p::FnDef =
    p::FnDef { name: "_splitvalue", qualname: "_splitvalue", module: __NAME, params: &[(S::attr, p::Kind::Normal)] };
pub fn _splitvalue__f() -> Val {
    p::cached(&__G, 93, || p::Func::plain(&_splitvalue__D, _splitvalue__v, vec![]))
}
