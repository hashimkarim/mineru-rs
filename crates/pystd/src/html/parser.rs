//! `html.parser`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "html.parser";
fn __part0() -> R<()> {
    crate::_markupbase::__init()?;
    crate::html::__init()?;
    __set(0, Val::list(vec![__k(0)]));
    __set(1, p::re::compile(Args::from([__k(1)]))?);
    __set(2, p::re::compile(Args::from([__k(2)]))?);
    __set(3, p::re::compile(Args::from([__k(3)]))?);
    __set(4, p::re::compile(Args::from([__k(4)]))?);
    __set(5, p::re::compile(Args::from([__k(5)]))?);
    __set(6, p::re::compile(Args::from([__k(6)]))?);
    __set(7, p::re::compile(Args::from([__k(7)]))?);
    __set(8, p::re::compile(Args::from([__k(8)]))?);
    __set(9, p::re::compile(Args::from([__k(9)]))?);
    __set(10, p::re::compile(Args::from([__k(10)]))?);
    __set(11, p::re::compile(Args::from([__k(11), __k(12)]))?);
    __set(12, p::re::compile(Args::from([__k(13), __k(12)]))?);
    __set(13, p::re::compile(Args::from([__k(14), __k(12)]))?);
    __set(14, p::re::compile(Args::from([__k(7)]))?);
    __set(15, p::re::compile(Args::from([__k(15)]))?);
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::CDATA_CONTENT_ELEMENTS, __k(16));
        ns.set(S::RCDATA_CONTENT_ELEMENTS, __k(17));
        ns.set(
            S::__init__,
            p::Func::plain(
                &HTMLParser___init___1__D,
                HTMLParser___init___1__v,
                vec![Val::Unbound, Val::Bool(true), Val::Bool(false)],
            ),
        );
        ns.set(S::reset, p::Func::plain(&HTMLParser_reset_4__D, HTMLParser_reset_4__v, vec![]));
        ns.set(S::feed, p::Func::plain(&HTMLParser_feed_14__D, HTMLParser_feed_14__v, vec![]));
        ns.set(S::close, p::Func::plain(&HTMLParser_close_24__D, HTMLParser_close_24__v, vec![]));
        ns.set(S::_HTMLParser__starttag_text, Val::None);
        ns.set(
            S::get_starttag_text,
            p::Func::plain(&HTMLParser_get_starttag_text_28__D, HTMLParser_get_starttag_text_28__v, vec![]),
        );
        ns.set(
            S::set_cdata_mode,
            p::Func::plain(
                &HTMLParser_set_cdata_mode_29__D,
                HTMLParser_set_cdata_mode_29__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(
            S::clear_cdata_mode,
            p::Func::plain(&HTMLParser_clear_cdata_mode_35__D, HTMLParser_clear_cdata_mode_35__v, vec![]),
        );
        ns.set(
            S::_set_support_cdata,
            p::Func::plain(
                &HTMLParser__set_support_cdata_39__D,
                HTMLParser__set_support_cdata_39__v,
                vec![Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(S::goahead, p::Func::plain(&HTMLParser_goahead_41__D, HTMLParser_goahead_41__v, vec![]));
        ns.set(
            S::parse_html_declaration,
            p::Func::plain(&HTMLParser_parse_html_declaration_47__D, HTMLParser_parse_html_declaration_47__v, vec![]),
        );
        ns.set(
            S::parse_comment,
            p::Func::plain(
                &HTMLParser_parse_comment_48__D,
                HTMLParser_parse_comment_48__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::parse_bogus_comment,
            p::Func::plain(
                &HTMLParser_parse_bogus_comment_49__D,
                HTMLParser_parse_bogus_comment_49__v,
                vec![Val::Unbound, Val::Unbound, Val::Int(1i64)],
            ),
        );
        ns.set(S::parse_pi, p::Func::plain(&HTMLParser_parse_pi_50__D, HTMLParser_parse_pi_50__v, vec![]));
        ns.set(
            S::parse_starttag,
            p::Func::plain(&HTMLParser_parse_starttag_51__D, HTMLParser_parse_starttag_51__v, vec![]),
        );
        ns.set(
            S::check_for_whole_start_tag,
            p::Func::plain(
                &HTMLParser_check_for_whole_start_tag_64__D,
                HTMLParser_check_for_whole_start_tag_64__v,
                vec![],
            ),
        );
        ns.set(S::parse_endtag, p::Func::plain(&HTMLParser_parse_endtag_65__D, HTMLParser_parse_endtag_65__v, vec![]));
        ns.set(
            S::handle_startendtag,
            p::Func::plain(&HTMLParser_handle_startendtag_66__D, HTMLParser_handle_startendtag_66__v, vec![]),
        );
        ns.set(
            S::handle_starttag,
            p::Func::plain(&HTMLParser_handle_starttag_67__D, HTMLParser_handle_starttag_67__v, vec![]),
        );
        ns.set(
            S::handle_endtag,
            p::Func::plain(&HTMLParser_handle_endtag_68__D, HTMLParser_handle_endtag_68__v, vec![]),
        );
        ns.set(
            S::handle_charref,
            p::Func::plain(&HTMLParser_handle_charref_69__D, HTMLParser_handle_charref_69__v, vec![]),
        );
        ns.set(
            S::handle_entityref,
            p::Func::plain(&HTMLParser_handle_entityref_70__D, HTMLParser_handle_entityref_70__v, vec![]),
        );
        ns.set(S::handle_data, p::Func::plain(&HTMLParser_handle_data_71__D, HTMLParser_handle_data_71__v, vec![]));
        ns.set(
            S::handle_comment,
            p::Func::plain(&HTMLParser_handle_comment_72__D, HTMLParser_handle_comment_72__v, vec![]),
        );
        ns.set(S::handle_decl, p::Func::plain(&HTMLParser_handle_decl_73__D, HTMLParser_handle_decl_73__v, vec![]));
        ns.set(S::handle_pi, p::Func::plain(&HTMLParser_handle_pi_74__D, HTMLParser_handle_pi_74__v, vec![]));
        ns.set(S::unknown_decl, p::Func::plain(&HTMLParser_unknown_decl_75__D, HTMLParser_unknown_decl_75__v, vec![]));
        let made = p::build_class("HTMLParser", "HTMLParser", __NAME, vec![crate::_markupbase::g__ParserBase()?], ns)?;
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
pub fn g__interesting_normal() -> R {
    __g(1)
}
pub fn g__incomplete() -> R {
    __g(2)
}
pub fn g__entityref() -> R {
    __g(3)
}
pub fn g__charref() -> R {
    __g(4)
}
pub fn g__starttagopen() -> R {
    __g(5)
}
pub fn g__endtagopen() -> R {
    __g(6)
}
pub fn g__piclose() -> R {
    __g(7)
}
pub fn g__commentclose() -> R {
    __g(8)
}
pub fn g__commentabruptclose() -> R {
    __g(9)
}
pub fn g__tagfind_tolerant() -> R {
    __g(10)
}
pub fn g__attrfind_tolerant() -> R {
    __g(11)
}
pub fn g__locatetagend() -> R {
    __g(12)
}
pub fn g__locatestarttagend_tolerant() -> R {
    __g(13)
}
pub fn g__endendtag() -> R {
    __g(14)
}
pub fn g__endtagfind() -> R {
    __g(15)
}
pub fn g__HTMLParser() -> R {
    __g(16)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "_markupbase" => crate::_markupbase::module(),
        "unescape" => crate::html::unescape__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(17); static __K: p::Globals = p::Globals::new(49); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("HTMLParser"),
    || Val::str("[&<]"),
    || Val::str("&[a-zA-Z#]"),
    || Val::str("&([a-zA-Z][-.a-zA-Z0-9]*)[^a-zA-Z0-9]"),
    || Val::str("&#(?:[0-9]+|[xX][0-9a-fA-F]+)[^0-9a-fA-F]"),
    || Val::str("<[a-zA-Z]"),
    || Val::str("</[a-zA-Z]"),
    || Val::str(">"),
    || Val::str("--!?>"),
    || Val::str("-?>"),
    || Val::str("([a-zA-Z][^\\t\\n\\r\\f />]*)(?:[\\t\\n\\r\\f ]|/(?!>))*"),
    || {
        Val::str(
            "\n  (\n    (?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n   )\n  ([\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*        # value indicator\n    ('[^']*'                        # LITA-enclosed value\n    |\"[^\"]*\"                        # LIT-enclosed value\n    |(?!['\"])[^>\\t\\n\\r\\f ]*         # bare value\n    )\n   )?\n  (?:[\\t\\n\\r\\f ]|/(?!>))*           # possibly followed by a space\n",
        )
    },
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || {
        Val::str(
            "\n  [a-zA-Z][^\\t\\n\\r\\f />]*           # tag name\n  [\\t\\n\\r\\f /]*                     # optional whitespace before attribute name\n  (?:(?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n    (?:[\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*    # value indicator\n      (?:'[^']*'                    # LITA-enclosed value\n        |\"[^\"]*\"                    # LIT-enclosed value\n        |(?!['\"])[^>\\t\\n\\r\\f ]*     # bare value\n       )\n     )?\n    [\\t\\n\\r\\f /]*                   # possibly followed by a space\n   )*\n   >?\n",
        )
    },
    || {
        Val::str(
            "\n  <[a-zA-Z][^\\t\\n\\r\\f />\\x00]*       # tag name\n  (?:[\\s/]*                          # optional whitespace before attribute name\n    (?:(?<=['\"\\s/])[^\\s/>][^\\s/=>]*  # attribute name\n      (?:\\s*=+\\s*                    # value indicator\n        (?:'[^']*'                   # LITA-enclosed value\n          |\"[^\"]*\"                   # LIT-enclosed value\n          |(?!['\"])[^>\\s]*           # bare value\n         )\n        \\s*                          # possibly followed by a space\n       )?(?:\\s|/(?!>))*\n     )*\n   )?\n  \\s*                                # trailing whitespace\n",
        )
    },
    || Val::str("</\\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\\s*>"),
    || {
        Val::tuple([
            Val::str("script"),
            Val::str("style"),
            Val::str("xmp"),
            Val::str("iframe"),
            Val::str("noembed"),
            Val::str("noframes"),
        ])
    },
    || Val::tuple([Val::str("textarea"), Val::str("title")]),
    || Val::str(""),
    || Val::str("???"),
    || Val::str("\\Z"),
    || Val::str("&|</%s(?=[\\t\\n\\r\\f />])"),
    || p::native_attr(&p::re::module(), S::IGNORECASE),
    || p::native_attr(&p::re::module(), S::ASCII),
    || Val::str("</%s(?=[\\t\\n\\r\\f />])"),
    || Val::str("<"),
    || Val::str("&"),
    || Val::str("[\\t\\n\\r\\f ;]"),
    || Val::str("</"),
    || Val::str("<!--"),
    || Val::str("<?"),
    || Val::str("<!"),
    || Val::tuple([Val::str("--!"), Val::str("--"), Val::str("-")]),
    || Val::str("<![CDATA["),
    || Val::str("we should not get here!"),
    || Val::str("&#"),
    || Val::str(";"),
    || Val::str("interesting.search() lied"),
    || Val::str("unexpected call to parse_html_declaration()"),
    || Val::str("]]>"),
    || Val::str("unexpected call to parse_comment()"),
    || Val::tuple([Val::str("<!"), Val::str("</")]),
    || Val::str("unexpected call to parse_pi()"),
    || Val::str("unexpected call to parse_starttag()"),
    || Val::str("'"),
    || Val::str("\""),
    || Val::tuple([Val::str(">"), Val::str("/>")]),
    || Val::str("/>"),
    || Val::str("unexpected call to parse_endtag"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "interesting_normal",
    "incomplete",
    "entityref",
    "charref",
    "starttagopen",
    "endtagopen",
    "piclose",
    "commentclose",
    "commentabruptclose",
    "tagfind_tolerant",
    "attrfind_tolerant",
    "locatetagend",
    "locatestarttagend_tolerant",
    "endendtag",
    "endtagfind",
    "HTMLParser",
];
pub fn HTMLParser___init___1(mut self_: Val, mut convert_charrefs: Val, mut scripting: Val) -> R {
    p::super_call(&__g(16)?, &self_, S::__init__, Args::default())?;
    let t2_ = convert_charrefs.clone();
    p::set_attr(&self_, S::convert_charrefs, t2_)?;
    let t3_ = scripting.clone();
    p::set_attr(&self_, S::scripting, t3_)?;
    p::call_method(&self_, S::reset, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser___init___1__v(a: &mut [Val]) -> R {
    HTMLParser___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "HTMLParser.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::convert_charrefs, p::Kind::KeywordOnly),
        (S::scripting, p::Kind::KeywordOnly),
    ],
};
pub fn HTMLParser_reset_4(mut self_: Val) -> R {
    let t5_ = __k(18);
    p::set_attr(&self_, S::rawdata, t5_)?;
    let t6_ = __k(19);
    p::set_attr(&self_, S::lasttag, t6_)?;
    let t7_ = __g(1)?;
    p::set_attr(&self_, S::interesting, t7_)?;
    let t8_ = Val::None;
    p::set_attr(&self_, S::cdata_elem, t8_)?;
    let t9_ = Val::Bool(true);
    p::set_attr(&self_, S::_support_cdata, t9_)?;
    let t10_ = Val::Bool(true);
    p::set_attr(&self_, S::_escapable, t10_)?;
    let t11_ = Val::list(vec![]);
    p::set_attr(&self_, S::_pending, t11_)?;
    let t12_ = Val::Int(0i64);
    p::set_attr(&self_, S::_pending_len, t12_)?;
    let t13_ = Val::Int(1i64);
    p::set_attr(&self_, S::_parse_threshold, t13_)?;
    p::super_call(&__g(16)?, &self_, S::reset, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_reset_4__v(a: &mut [Val]) -> R {
    HTMLParser_reset_4(std::mem::take(&mut a[0]))
}
static HTMLParser_reset_4__D: p::FnDef =
    p::FnDef { name: "reset", qualname: "HTMLParser.reset", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn HTMLParser_feed_14(mut self_: Val, mut data: Val) -> R {
    let mut n = Val::Unbound;
    let t15_ = self_.clone();
    let t16_ = p::attr(&t15_, S::_pending_len)?;
    let t16_ = p::inplace(p::Op::Add, &t16_, p::len(&data)?)?;
    p::set_attr(&t15_, S::_pending_len, t16_)?;
    if p::lt(&p::attr(&self_, S::_pending_len)?, &p::attr(&self_, S::_parse_threshold)?)? {
        p::call_method(&p::attr(&self_, S::_pending)?, S::append, Args::from([data.clone()]))?;
    } else {
        if !p::truthy(&p::attr(&self_, S::_pending)?)? {
            let t17_ = self_.clone();
            let t18_ = p::attr(&t17_, S::rawdata)?;
            let t18_ = p::inplace(p::Op::Add, &t18_, &data)?;
            p::set_attr(&t17_, S::rawdata, t18_)?;
        } else {
            p::call_method(&p::attr(&self_, S::_pending)?, S::append, Args::from([data.clone()]))?;
            let t19_ = self_.clone();
            let t20_ = p::attr(&t19_, S::rawdata)?;
            let t20_ = p::inplace(p::Op::Add, &t20_, &p::strs::join("", &p::attr(&self_, S::_pending)?)?)?;
            p::set_attr(&t19_, S::rawdata, t20_)?;
            p::call_method(&p::attr(&self_, S::_pending)?, S::clear, Args::default())?;
        }
        let t21_ = Val::Int(0i64);
        p::set_attr(&self_, S::_pending_len, t21_)?;
        n = Val::Int(p::len(&p::attr(&self_, S::rawdata)?)?);
        p::call_method(&self_, S::goahead, Args::from([Val::Int(0i64)]))?;
        if p::lt(p::len(&p::attr(&self_, S::rawdata)?)?, &n)? {
            let t22_ = Val::Int(1i64);
            p::set_attr(&self_, S::_parse_threshold, t22_)?;
        } else {
            let t23_ = Val::Int(p::len(&p::attr(&self_, S::rawdata)?)?);
            p::set_attr(&self_, S::_parse_threshold, t23_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_feed_14__v(a: &mut [Val]) -> R {
    HTMLParser_feed_14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_feed_14__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "HTMLParser.feed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn HTMLParser_close_24(mut self_: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_pending)?)? {
        let t25_ = self_.clone();
        let t26_ = p::attr(&t25_, S::rawdata)?;
        let t26_ = p::inplace(p::Op::Add, &t26_, &p::strs::join("", &p::attr(&self_, S::_pending)?)?)?;
        p::set_attr(&t25_, S::rawdata, t26_)?;
        p::call_method(&p::attr(&self_, S::_pending)?, S::clear, Args::default())?;
        let t27_ = Val::Int(0i64);
        p::set_attr(&self_, S::_pending_len, t27_)?;
    }
    p::call_method(&self_, S::goahead, Args::from([Val::Int(1i64)]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_close_24__v(a: &mut [Val]) -> R {
    HTMLParser_close_24(std::mem::take(&mut a[0]))
}
static HTMLParser_close_24__D: p::FnDef =
    p::FnDef { name: "close", qualname: "HTMLParser.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn HTMLParser_get_starttag_text_28(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::_HTMLParser__starttag_text)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_get_starttag_text_28__v(a: &mut [Val]) -> R {
    HTMLParser_get_starttag_text_28(std::mem::take(&mut a[0]))
}
static HTMLParser_get_starttag_text_28__D: p::FnDef = p::FnDef {
    name: "get_starttag_text",
    qualname: "HTMLParser.get_starttag_text",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn HTMLParser_set_cdata_mode_29(mut self_: Val, mut elem: Val, mut escapable: Val) -> R {
    let t30_ = p::call_method(&elem, S::lower, Args::default())?;
    p::set_attr(&self_, S::cdata_elem, t30_)?;
    let t31_ = escapable.clone();
    p::set_attr(&self_, S::_escapable, t31_)?;
    if p::eq_str(&p::attr(&self_, S::cdata_elem)?, "plaintext")? {
        let t32_ = p::re::compile(Args::from([__k(20)]))?;
        p::set_attr(&self_, S::interesting, t32_)?;
    } else {
        if (p::truthy(&escapable)? && !p::truthy(&p::attr(&self_, S::convert_charrefs)?)?) {
            let t33_ = p::re::compile(Args::from([
                p::modulo(&__k(21), &p::attr(&self_, S::cdata_elem)?)?,
                p::bitor(&__k(22), &__k(23))?,
            ]))?;
            p::set_attr(&self_, S::interesting, t33_)?;
        } else {
            let t34_ = p::re::compile(Args::from([
                p::modulo(&__k(24), &p::attr(&self_, S::cdata_elem)?)?,
                p::bitor(&__k(22), &__k(23))?,
            ]))?;
            p::set_attr(&self_, S::interesting, t34_)?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_set_cdata_mode_29__v(a: &mut [Val]) -> R {
    HTMLParser_set_cdata_mode_29(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser_set_cdata_mode_29__D: p::FnDef = p::FnDef {
    name: "set_cdata_mode",
    qualname: "HTMLParser.set_cdata_mode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::elem, p::Kind::Normal), (S::escapable, p::Kind::KeywordOnly)],
};
pub fn HTMLParser_clear_cdata_mode_35(mut self_: Val) -> R {
    let t36_ = __g(1)?;
    p::set_attr(&self_, S::interesting, t36_)?;
    let t37_ = Val::None;
    p::set_attr(&self_, S::cdata_elem, t37_)?;
    let t38_ = Val::Bool(true);
    p::set_attr(&self_, S::_escapable, t38_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_clear_cdata_mode_35__v(a: &mut [Val]) -> R {
    HTMLParser_clear_cdata_mode_35(std::mem::take(&mut a[0]))
}
static HTMLParser_clear_cdata_mode_35__D: p::FnDef = p::FnDef {
    name: "clear_cdata_mode",
    qualname: "HTMLParser.clear_cdata_mode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn HTMLParser__set_support_cdata_39(mut self_: Val, mut flag: Val) -> R {
    let t40_ = flag.clone();
    p::set_attr(&self_, S::_support_cdata, t40_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser__set_support_cdata_39__v(a: &mut [Val]) -> R {
    HTMLParser__set_support_cdata_39(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser__set_support_cdata_39__D: p::FnDef = p::FnDef {
    name: "_set_support_cdata",
    qualname: "HTMLParser._set_support_cdata",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::flag, p::Kind::Normal)],
};
pub fn HTMLParser_goahead_41(mut self_: Val, mut end: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut j = Val::Unbound;
    let mut amppos = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut startswith = Val::Unbound;
    let mut k = Val::Unbound;
    let mut suffix = Val::Unbound;
    let mut name = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    i = Val::Int(0i64);
    n = Val::Int(p::len(&rawdata)?);
    'l42_: while p::lt(&i, &n)? {
        if (p::truthy(&p::attr(&self_, S::convert_charrefs)?)? && !p::truthy(&p::attr(&self_, S::cdata_elem)?)?) {
            j = p::call_method(&rawdata, S::find, Args::from([__k(25), i.clone()]))?;
            if p::lt(&j, 0i64)? {
                amppos = p::call_method(
                    &rawdata,
                    S::rfind,
                    Args::from([__k(26), p::builtins::max2(i.clone(), p::sub(&n, 34i64)?)?]),
                )?;
                if (p::ge(&amppos, 0i64)?
                    && !p::truthy(&p::call_method(
                        &p::re::compile(Args::from([__k(27)]))?,
                        S::search,
                        Args::from([rawdata.clone(), amppos.clone()]),
                    )?)?)
                {
                    break 'l42_;
                }
                j = n.clone();
            }
        } else {
            r#match =
                p::call_method(&p::attr(&self_, S::interesting)?, S::search, Args::from([rawdata.clone(), i.clone()]))?;
            if p::truthy(&r#match)? {
                j = p::call_method(&r#match, S::start, Args::default())?;
            } else {
                if p::truthy(&p::attr(&self_, S::cdata_elem)?)? {
                    break 'l42_;
                }
                j = n.clone();
            }
        }
        if p::lt(&i, &j)? {
            if (p::truthy(&p::attr(&self_, S::convert_charrefs)?)? && p::truthy(&p::attr(&self_, S::_escapable)?)?) {
                p::call_method(
                    &self_,
                    S::handle_data,
                    Args::from([crate::html::unescape(p::slice(&rawdata, &i, &j, &Val::None)?)?]),
                )?;
            } else {
                p::call_method(&self_, S::handle_data, Args::from([p::slice(&rawdata, &i, &j, &Val::None)?]))?;
            }
        }
        i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), j.clone()]))?;
        if p::eq(&i, &n)? {
            break 'l42_;
        }
        startswith = p::attr(&rawdata, S::startswith)?;
        if p::truthy(&p::call(&startswith, Args::from([__k(25), i.clone()]))?)? {
            if p::truthy(&p::call_method(&__g(5)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?)? {
                k = p::call_method(&self_, S::parse_starttag, Args::from([i.clone()]))?;
            } else {
                if p::truthy(&p::call(&startswith, Args::from([__k(28), i.clone()]))?)? {
                    k = p::call_method(&self_, S::parse_endtag, Args::from([i.clone()]))?;
                } else {
                    if p::truthy(&p::call(&startswith, Args::from([__k(29), i.clone()]))?)? {
                        k = p::call_method(&self_, S::parse_comment, Args::from([i.clone()]))?;
                    } else {
                        if p::truthy(&p::call(&startswith, Args::from([__k(30), i.clone()]))?)? {
                            k = p::call_method(&self_, S::parse_pi, Args::from([i.clone()]))?;
                        } else {
                            if p::truthy(&p::call(&startswith, Args::from([__k(31), i.clone()]))?)? {
                                k = p::call_method(&self_, S::parse_html_declaration, Args::from([i.clone()]))?;
                            } else {
                                if (p::lt(&p::add(&i, 1i64)?, &n)? || p::truthy(&end)?) {
                                    p::call_method(&self_, S::handle_data, Args::from([__k(25)]))?;
                                    k = p::add(&i, 1i64)?;
                                } else {
                                    break 'l42_;
                                }
                            }
                        }
                    }
                }
            }
            if p::lt(&k, 0i64)? {
                if !p::truthy(&end)? {
                    break 'l42_;
                }
                if p::truthy(&p::call_method(&__g(5)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?)? {
                } else {
                    if p::truthy(&p::call(&startswith, Args::from([__k(28), i.clone()]))?)? {
                        if p::eq(&p::add(&i, 2i64)?, &n)? {
                            p::call_method(&self_, S::handle_data, Args::from([__k(28)]))?;
                        } else {
                            if p::truthy(&p::call_method(
                                &__g(6)?,
                                S::r#match,
                                Args::from([rawdata.clone(), i.clone()]),
                            )?)? {
                            } else {
                                p::call_method(
                                    &self_,
                                    S::handle_comment,
                                    Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &Val::None, &Val::None)?]),
                                )?;
                            }
                        }
                    } else {
                        if p::truthy(&p::call(&startswith, Args::from([__k(29), i.clone()]))?)? {
                            j = n.clone();
                            let mut it43_ = p::iter(&__k(32))?;
                            'l45_: while let Some(t44_) = it43_.next()? {
                                suffix = t44_;
                                if p::truthy(&p::call_method(
                                    &rawdata,
                                    S::endswith,
                                    Args::from([suffix.clone(), p::add(&i, 4i64)?]),
                                )?)? {
                                    p::augment(p::Op::Sub, Val::Int(p::len(&suffix)?), &mut j)?;
                                    break 'l45_;
                                }
                            }
                            p::call_method(
                                &self_,
                                S::handle_comment,
                                Args::from([p::slice(&rawdata, &p::add(&i, 4i64)?, &j, &Val::None)?]),
                            )?;
                        } else {
                            if (p::truthy(&p::call(&startswith, Args::from([__k(33), i.clone()]))?)?
                                && p::truthy(&p::attr(&self_, S::_support_cdata)?)?)
                            {
                                p::call_method(
                                    &self_,
                                    S::unknown_decl,
                                    Args::from([p::slice(&rawdata, &p::add(&i, 3i64)?, &Val::None, &Val::None)?]),
                                )?;
                            } else {
                                if p::eq_str(
                                    &p::call_method(
                                        &p::slice(&rawdata, &i, &p::add(&i, 9i64)?, &Val::None)?,
                                        S::lower,
                                        Args::default(),
                                    )?,
                                    "<!doctype",
                                )? {
                                    p::call_method(
                                        &self_,
                                        S::handle_decl,
                                        Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &Val::None, &Val::None)?]),
                                    )?;
                                } else {
                                    if p::truthy(&p::call(&startswith, Args::from([__k(31), i.clone()]))?)? {
                                        p::call_method(
                                            &self_,
                                            S::handle_comment,
                                            Args::from([p::slice(
                                                &rawdata,
                                                &p::add(&i, 2i64)?,
                                                &Val::None,
                                                &Val::None,
                                            )?]),
                                        )?;
                                    } else {
                                        if p::truthy(&p::call(&startswith, Args::from([__k(30), i.clone()]))?)? {
                                            p::call_method(
                                                &self_,
                                                S::handle_pi,
                                                Args::from([p::slice(
                                                    &rawdata,
                                                    &p::add(&i, 2i64)?,
                                                    &Val::None,
                                                    &Val::None,
                                                )?]),
                                            )?;
                                        } else {
                                            {
                                                let e =
                                                    p::raised(p::construct(T::AssertionError, Args::from([__k(34)]))?);
                                                return Err(e);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                k = n.clone();
            }
            i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), k.clone()]))?;
        } else {
            if p::truthy(&p::call(&startswith, Args::from([__k(35), i.clone()]))?)? {
                r#match = p::call_method(&__g(4)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?;
                if p::truthy(&r#match)? {
                    name = p::slice(
                        &p::call_method(&r#match, S::group, Args::default())?,
                        &Val::Int(2i64),
                        &Val::Int((-1i64)),
                        &Val::None,
                    )?;
                    p::call_method(&self_, S::handle_charref, Args::from([name.clone()]))?;
                    k = p::call_method(&r#match, S::end, Args::default())?;
                    if !p::truthy(&p::call(&startswith, Args::from([__k(36), p::sub(&k, 1i64)?]))?)? {
                        k = p::sub(&k, 1i64)?;
                    }
                    i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), k.clone()]))?;
                    continue 'l42_;
                } else {
                    if p::contains(&p::slice(&rawdata, &i, &Val::None, &Val::None)?, &__k(36))? {
                        p::call_method(
                            &self_,
                            S::handle_data,
                            Args::from([p::slice(&rawdata, &i, &p::add(&i, 2i64)?, &Val::None)?]),
                        )?;
                        i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), p::add(&i, 2i64)?]))?;
                    }
                    break 'l42_;
                }
            } else {
                if p::truthy(&p::call(&startswith, Args::from([__k(26), i.clone()]))?)? {
                    r#match = p::call_method(&__g(3)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?;
                    if p::truthy(&r#match)? {
                        name = p::call_method(&r#match, S::group, Args::from([Val::Int(1i64)]))?;
                        p::call_method(&self_, S::handle_entityref, Args::from([name.clone()]))?;
                        k = p::call_method(&r#match, S::end, Args::default())?;
                        if !p::truthy(&p::call(&startswith, Args::from([__k(36), p::sub(&k, 1i64)?]))?)? {
                            k = p::sub(&k, 1i64)?;
                        }
                        i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), k.clone()]))?;
                        continue 'l42_;
                    }
                    r#match = p::call_method(&__g(2)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?;
                    if p::truthy(&r#match)? {
                        if (p::truthy(&end)?
                            && p::eq(
                                &p::call_method(&r#match, S::group, Args::default())?,
                                &p::slice(&rawdata, &i, &Val::None, &Val::None)?,
                            )?)
                        {
                            k = p::call_method(&r#match, S::end, Args::default())?;
                            if p::le(&k, &i)? {
                                k = n.clone();
                            }
                            i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), p::add(&i, 1i64)?]))?;
                        }
                        break 'l42_;
                    } else {
                        if p::lt(&p::add(&i, 1i64)?, &n)? {
                            p::call_method(&self_, S::handle_data, Args::from([__k(26)]))?;
                            i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), p::add(&i, 1i64)?]))?;
                        } else {
                            break 'l42_;
                        }
                    }
                } else {
                    if !(0i64 != 0) {
                        return Err(p::raised(
                            p::construct(T::AssertionError, Args::from([__k(37)])).unwrap_or_else(|e| e.val()),
                        ));
                    }
                }
            }
        }
    }
    if (p::truthy(&end)? && p::lt(&i, &n)?) {
        if (p::truthy(&p::attr(&self_, S::convert_charrefs)?)? && p::truthy(&p::attr(&self_, S::_escapable)?)?) {
            p::call_method(
                &self_,
                S::handle_data,
                Args::from([crate::html::unescape(p::slice(&rawdata, &i, &n, &Val::None)?)?]),
            )?;
        } else {
            p::call_method(&self_, S::handle_data, Args::from([p::slice(&rawdata, &i, &n, &Val::None)?]))?;
        }
        i = p::call_method(&self_, S::updatepos, Args::from([i.clone(), n.clone()]))?;
    }
    let t46_ = p::slice(&rawdata, &i, &Val::None, &Val::None)?;
    p::set_attr(&self_, S::rawdata, t46_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_goahead_41__v(a: &mut [Val]) -> R {
    HTMLParser_goahead_41(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_goahead_41__D: p::FnDef = p::FnDef {
    name: "goahead",
    qualname: "HTMLParser.goahead",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::end, p::Kind::Normal)],
};
pub fn HTMLParser_parse_html_declaration_47(mut self_: Val, mut i: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut j = Val::Unbound;
    let mut gtpos = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 2i64)?, &Val::None)?, "<!")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(38)])).unwrap_or_else(|e| e.val())));
    }
    if p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 4i64)?, &Val::None)?, "<!--")? {
        return Ok(p::call_method(&self_, S::parse_comment, Args::from([i.clone()]))?);
    } else {
        if (p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 9i64)?, &Val::None)?, "<![CDATA[")?
            && p::truthy(&p::attr(&self_, S::_support_cdata)?)?)
        {
            j = p::call_method(&rawdata, S::find, Args::from([__k(39), p::add(&i, 9i64)?]))?;
            if p::lt(&j, 0i64)? {
                return Ok(Val::Int((-1i64)));
            }
            p::call_method(
                &self_,
                S::unknown_decl,
                Args::from([p::slice(&rawdata, &p::add(&i, 3i64)?, &j, &Val::None)?]),
            )?;
            return Ok(p::add(&j, 3i64)?);
        } else {
            if p::eq_str(
                &p::call_method(&p::slice(&rawdata, &i, &p::add(&i, 9i64)?, &Val::None)?, S::lower, Args::default())?,
                "<!doctype",
            )? {
                gtpos = p::call_method(&rawdata, S::find, Args::from([__k(7), p::add(&i, 9i64)?]))?;
                if p::eq(&gtpos, (-1i64))? {
                    return Ok(Val::Int((-1i64)));
                }
                p::call_method(
                    &self_,
                    S::handle_decl,
                    Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &gtpos, &Val::None)?]),
                )?;
                return Ok(p::add(&gtpos, 1i64)?);
            } else {
                if p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 3i64)?, &Val::None)?, "<![")? {
                    j = p::call_method(&rawdata, S::find, Args::from([__k(7), p::add(&i, 3i64)?]))?;
                    if p::lt(&j, 0i64)? {
                        return Ok(Val::Int((-1i64)));
                    }
                    if p::eq_str(&p::getitem(&rawdata, &p::sub(&j, 1i64)?)?, "]")? {
                        p::call_method(
                            &self_,
                            S::unknown_decl,
                            Args::from([p::slice(&rawdata, &p::add(&i, 3i64)?, &p::sub(&j, 1i64)?, &Val::None)?]),
                        )?;
                    } else {
                        p::call_method(
                            &self_,
                            S::handle_comment,
                            Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &j, &Val::None)?]),
                        )?;
                    }
                    return Ok(p::add(&j, 1i64)?);
                } else {
                    return Ok(p::call_method(&self_, S::parse_bogus_comment, Args::from([i.clone()]))?);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_html_declaration_47__v(a: &mut [Val]) -> R {
    HTMLParser_parse_html_declaration_47(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_parse_html_declaration_47__D: p::FnDef = p::FnDef {
    name: "parse_html_declaration",
    qualname: "HTMLParser.parse_html_declaration",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn HTMLParser_parse_comment_48(mut self_: Val, mut i: Val, mut report: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut j = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::truthy(&p::call_method(&rawdata, S::startswith, Args::from([__k(29), i.clone()]))?)? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(40)])).unwrap_or_else(|e| e.val())));
    }
    r#match = p::call_method(&__g(8)?, S::search, Args::from([rawdata.clone(), p::add(&i, 4i64)?]))?;
    if !p::truthy(&r#match)? {
        r#match = p::call_method(&__g(9)?, S::r#match, Args::from([rawdata.clone(), p::add(&i, 4i64)?]))?;
        if !p::truthy(&r#match)? {
            return Ok(Val::Int((-1i64)));
        }
    }
    if p::truthy(&report)? {
        j = p::call_method(&r#match, S::start, Args::default())?;
        p::call_method(
            &self_,
            S::handle_comment,
            Args::from([p::slice(&rawdata, &p::add(&i, 4i64)?, &j, &Val::None)?]),
        )?;
    }
    return Ok(p::call_method(&r#match, S::end, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_comment_48__v(a: &mut [Val]) -> R {
    HTMLParser_parse_comment_48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser_parse_comment_48__D: p::FnDef = p::FnDef {
    name: "parse_comment",
    qualname: "HTMLParser.parse_comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::report, p::Kind::Normal)],
};
pub fn HTMLParser_parse_bogus_comment_49(mut self_: Val, mut i: Val, mut report: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut pos = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::contains(&__k(41), &p::slice(&rawdata, &i, &p::add(&i, 2i64)?, &Val::None)?)? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(40)])).unwrap_or_else(|e| e.val())));
    }
    pos = p::call_method(&rawdata, S::find, Args::from([__k(7), p::add(&i, 2i64)?]))?;
    if p::eq(&pos, (-1i64))? {
        return Ok(Val::Int((-1i64)));
    }
    if p::truthy(&report)? {
        p::call_method(
            &self_,
            S::handle_comment,
            Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &pos, &Val::None)?]),
        )?;
    }
    return Ok(p::add(&pos, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_bogus_comment_49__v(a: &mut [Val]) -> R {
    HTMLParser_parse_bogus_comment_49(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser_parse_bogus_comment_49__D: p::FnDef = p::FnDef {
    name: "parse_bogus_comment",
    qualname: "HTMLParser.parse_bogus_comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::report, p::Kind::Normal)],
};
pub fn HTMLParser_parse_pi_50(mut self_: Val, mut i: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut j = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 2i64)?, &Val::None)?, "<?")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(42)])).unwrap_or_else(|e| e.val())));
    }
    r#match = p::call_method(&__g(7)?, S::search, Args::from([rawdata.clone(), p::add(&i, 2i64)?]))?;
    if !p::truthy(&r#match)? {
        return Ok(Val::Int((-1i64)));
    }
    j = p::call_method(&r#match, S::start, Args::default())?;
    p::call_method(&self_, S::handle_pi, Args::from([p::slice(&rawdata, &p::add(&i, 2i64)?, &j, &Val::None)?]))?;
    j = p::call_method(&r#match, S::end, Args::default())?;
    return Ok(j.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_pi_50__v(a: &mut [Val]) -> R {
    HTMLParser_parse_pi_50(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_parse_pi_50__D: p::FnDef = p::FnDef {
    name: "parse_pi",
    qualname: "HTMLParser.parse_pi",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn HTMLParser_parse_starttag_51(mut self_: Val, mut i: Val) -> R {
    let mut endpos = Val::Unbound;
    let mut rawdata = Val::Unbound;
    let mut attrs = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut k = Val::Unbound;
    let mut tag = Val::Unbound;
    let mut m = Val::Unbound;
    let mut attrname = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut attrvalue = Val::Unbound;
    let mut end = Val::Unbound;
    let t52_ = Val::None;
    p::set_attr(&self_, S::_HTMLParser__starttag_text, t52_)?;
    endpos = p::call_method(&self_, S::check_for_whole_start_tag, Args::from([i.clone()]))?;
    if p::lt(&endpos, 0i64)? {
        return Ok(endpos.clone());
    }
    rawdata = p::attr(&self_, S::rawdata)?;
    let t53_ = p::slice(&rawdata, &i, &endpos, &Val::None)?;
    p::set_attr(&self_, S::_HTMLParser__starttag_text, t53_)?;
    attrs = Val::list(vec![]);
    r#match = p::call_method(&__g(10)?, S::r#match, Args::from([rawdata.clone(), p::add(&i, 1i64)?]))?;
    if !p::truthy(&r#match)? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(43)])).unwrap_or_else(|e| e.val())));
    }
    k = p::call_method(&r#match, S::end, Args::default())?;
    let t54_ =
        p::call_method(&p::call_method(&r#match, S::group, Args::from([Val::Int(1i64)]))?, S::lower, Args::default())?;
    p::set_attr(&self_, S::lasttag, t54_.clone())?;
    tag = t54_;
    'l55_: while p::lt(&k, &endpos)? {
        m = p::call_method(&__g(11)?, S::r#match, Args::from([rawdata.clone(), k.clone()]))?;
        if !p::truthy(&m)? {
            break 'l55_;
        }
        let t56_ = p::call_method(&m, S::group, Args::from([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)]))?;
        let [t57_, t58_, t59_] = p::unpack::<3>(&t56_)?;
        attrname = t57_;
        rest = t58_;
        attrvalue = t59_;
        if !p::truthy(&rest)? {
            attrvalue = Val::None;
        } else {
            if (({
                let t60_ = p::slice(&attrvalue, &Val::None, &Val::Int(1i64), &Val::None)?;
                let t61_ = __k(44);
                if !p::eq(&t60_, &t61_)? {
                    false
                } else {
                    p::eq(&t61_, &p::slice(&attrvalue, &Val::Int((-1i64)), &Val::None, &Val::None)?)?
                }
            }) || ({
                let t62_ = p::slice(&attrvalue, &Val::None, &Val::Int(1i64), &Val::None)?;
                let t63_ = __k(45);
                if !p::eq(&t62_, &t63_)? {
                    false
                } else {
                    p::eq(&t63_, &p::slice(&attrvalue, &Val::Int((-1i64)), &Val::None, &Val::None)?)?
                }
            })) {
                attrvalue = p::slice(&attrvalue, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?;
            }
        }
        if p::truthy(&attrvalue)? {
            attrvalue = crate::html::unescape(attrvalue.clone())?;
        }
        p::call_method(
            &attrs,
            S::append,
            Args::from([Val::tuple([p::call_method(&attrname, S::lower, Args::default())?, attrvalue.clone()])]),
        )?;
        k = p::call_method(&m, S::end, Args::default())?;
    }
    end = p::call_method(&p::slice(&rawdata, &k, &endpos, &Val::None)?, S::strip, Args::default())?;
    if !p::contains(&__k(46), &end)? {
        p::call_method(&self_, S::handle_data, Args::from([p::slice(&rawdata, &i, &endpos, &Val::None)?]))?;
        return Ok(endpos.clone());
    }
    if p::truthy(&p::call_method(&end, S::endswith, Args::from([__k(47)]))?)? {
        p::call_method(&self_, S::handle_startendtag, Args::from([tag.clone(), attrs.clone()]))?;
    } else {
        p::call_method(&self_, S::handle_starttag, Args::from([tag.clone(), attrs.clone()]))?;
        if (p::contains(&p::attr(&self_, S::CDATA_CONTENT_ELEMENTS)?, &tag)?
            || (p::truthy(&p::attr(&self_, S::scripting)?)? && p::eq_str(&tag, "noscript")?)
            || p::eq_str(&tag, "plaintext")?)
        {
            p::call_method(&self_, S::set_cdata_mode, Args::from([tag.clone()]).with(S::escapable, Val::Bool(false)))?;
        } else {
            if p::contains(&p::attr(&self_, S::RCDATA_CONTENT_ELEMENTS)?, &tag)? {
                p::call_method(
                    &self_,
                    S::set_cdata_mode,
                    Args::from([tag.clone()]).with(S::escapable, Val::Bool(true)),
                )?;
            }
        }
    }
    return Ok(endpos.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_starttag_51__v(a: &mut [Val]) -> R {
    HTMLParser_parse_starttag_51(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_parse_starttag_51__D: p::FnDef = p::FnDef {
    name: "parse_starttag",
    qualname: "HTMLParser.parse_starttag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn HTMLParser_check_for_whole_start_tag_64(mut self_: Val, mut i: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut j = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    r#match = p::call_method(&__g(12)?, S::r#match, Args::from([rawdata.clone(), p::add(&i, 1i64)?]))?;
    if !p::truthy(&r#match)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    j = p::call_method(&r#match, S::end, Args::default())?;
    if !p::eq_str(&p::getitem(&rawdata, &p::sub(&j, 1i64)?)?, ">")? {
        return Ok(Val::Int((-1i64)));
    }
    return Ok(j.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_check_for_whole_start_tag_64__v(a: &mut [Val]) -> R {
    HTMLParser_check_for_whole_start_tag_64(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_check_for_whole_start_tag_64__D: p::FnDef = p::FnDef {
    name: "check_for_whole_start_tag",
    qualname: "HTMLParser.check_for_whole_start_tag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn HTMLParser_parse_endtag_65(mut self_: Val, mut i: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut j = Val::Unbound;
    let mut tag = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 2i64)?, &Val::None)?, "</")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(48)])).unwrap_or_else(|e| e.val())));
    }
    if p::lt(&p::call_method(&rawdata, S::find, Args::from([__k(7), p::add(&i, 2i64)?]))?, 0i64)? {
        return Ok(Val::Int((-1i64)));
    }
    if !p::truthy(&p::call_method(&__g(6)?, S::r#match, Args::from([rawdata.clone(), i.clone()]))?)? {
        if p::eq_str(&p::slice(&rawdata, &p::add(&i, 2i64)?, &p::add(&i, 3i64)?, &Val::None)?, ">")? {
            return Ok(p::add(&i, 3i64)?);
        } else {
            return Ok(p::call_method(&self_, S::parse_bogus_comment, Args::from([i.clone()]))?);
        }
    }
    r#match = p::call_method(&__g(12)?, S::r#match, Args::from([rawdata.clone(), p::add(&i, 2i64)?]))?;
    if !p::truthy(&r#match)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    j = p::call_method(&r#match, S::end, Args::default())?;
    if !p::eq_str(&p::getitem(&rawdata, &p::sub(&j, 1i64)?)?, ">")? {
        return Ok(Val::Int((-1i64)));
    }
    r#match = p::call_method(&__g(10)?, S::r#match, Args::from([rawdata.clone(), p::add(&i, 2i64)?]))?;
    if !p::truthy(&r#match)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    tag =
        p::call_method(&p::call_method(&r#match, S::group, Args::from([Val::Int(1i64)]))?, S::lower, Args::default())?;
    p::call_method(&self_, S::handle_endtag, Args::from([tag.clone()]))?;
    p::call_method(&self_, S::clear_cdata_mode, Args::default())?;
    return Ok(j.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_parse_endtag_65__v(a: &mut [Val]) -> R {
    HTMLParser_parse_endtag_65(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_parse_endtag_65__D: p::FnDef = p::FnDef {
    name: "parse_endtag",
    qualname: "HTMLParser.parse_endtag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn HTMLParser_handle_startendtag_66(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    p::call_method(&self_, S::handle_starttag, Args::from([tag.clone(), attrs.clone()]))?;
    p::call_method(&self_, S::handle_endtag, Args::from([tag.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_startendtag_66__v(a: &mut [Val]) -> R {
    HTMLParser_handle_startendtag_66(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser_handle_startendtag_66__D: p::FnDef = p::FnDef {
    name: "handle_startendtag",
    qualname: "HTMLParser.handle_startendtag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn HTMLParser_handle_starttag_67(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_starttag_67__v(a: &mut [Val]) -> R {
    HTMLParser_handle_starttag_67(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HTMLParser_handle_starttag_67__D: p::FnDef = p::FnDef {
    name: "handle_starttag",
    qualname: "HTMLParser.handle_starttag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn HTMLParser_handle_endtag_68(mut self_: Val, mut tag: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_endtag_68__v(a: &mut [Val]) -> R {
    HTMLParser_handle_endtag_68(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_endtag_68__D: p::FnDef = p::FnDef {
    name: "handle_endtag",
    qualname: "HTMLParser.handle_endtag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn HTMLParser_handle_charref_69(mut self_: Val, mut name: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_charref_69__v(a: &mut [Val]) -> R {
    HTMLParser_handle_charref_69(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_charref_69__D: p::FnDef = p::FnDef {
    name: "handle_charref",
    qualname: "HTMLParser.handle_charref",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn HTMLParser_handle_entityref_70(mut self_: Val, mut name: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_entityref_70__v(a: &mut [Val]) -> R {
    HTMLParser_handle_entityref_70(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_entityref_70__D: p::FnDef = p::FnDef {
    name: "handle_entityref",
    qualname: "HTMLParser.handle_entityref",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn HTMLParser_handle_data_71(mut self_: Val, mut data: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_data_71__v(a: &mut [Val]) -> R {
    HTMLParser_handle_data_71(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_data_71__D: p::FnDef = p::FnDef {
    name: "handle_data",
    qualname: "HTMLParser.handle_data",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn HTMLParser_handle_comment_72(mut self_: Val, mut data: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_comment_72__v(a: &mut [Val]) -> R {
    HTMLParser_handle_comment_72(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_comment_72__D: p::FnDef = p::FnDef {
    name: "handle_comment",
    qualname: "HTMLParser.handle_comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn HTMLParser_handle_decl_73(mut self_: Val, mut decl: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_decl_73__v(a: &mut [Val]) -> R {
    HTMLParser_handle_decl_73(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_decl_73__D: p::FnDef = p::FnDef {
    name: "handle_decl",
    qualname: "HTMLParser.handle_decl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::decl, p::Kind::Normal)],
};
pub fn HTMLParser_handle_pi_74(mut self_: Val, mut data: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_handle_pi_74__v(a: &mut [Val]) -> R {
    HTMLParser_handle_pi_74(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_handle_pi_74__D: p::FnDef = p::FnDef {
    name: "handle_pi",
    qualname: "HTMLParser.handle_pi",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn HTMLParser_unknown_decl_75(mut self_: Val, mut data: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HTMLParser_unknown_decl_75__v(a: &mut [Val]) -> R {
    HTMLParser_unknown_decl_75(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HTMLParser_unknown_decl_75__D: p::FnDef = p::FnDef {
    name: "unknown_decl",
    qualname: "HTMLParser.unknown_decl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
