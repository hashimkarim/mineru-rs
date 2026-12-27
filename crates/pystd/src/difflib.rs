//! `difflib`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "difflib";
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
        ]),
    );
    __set(1, p::collections::namedtuple(Args::from([__k(11), __k(12)]))?);
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &SequenceMatcher___init___1__D,
                SequenceMatcher___init___1__v,
                vec![Val::Unbound, Val::None, __k(13), __k(13), Val::Bool(true)],
            ),
        );
        ns.set(S::set_seqs, p::Func::plain(&SequenceMatcher_set_seqs_5__D, SequenceMatcher_set_seqs_5__v, vec![]));
        ns.set(S::set_seq1, p::Func::plain(&SequenceMatcher_set_seq1_6__D, SequenceMatcher_set_seq1_6__v, vec![]));
        ns.set(S::set_seq2, p::Func::plain(&SequenceMatcher_set_seq2_9__D, SequenceMatcher_set_seq2_9__v, vec![]));
        ns.set(
            S::_SequenceMatcher__chain_b,
            p::Func::plain(&SequenceMatcher___chain_b_13__D, SequenceMatcher___chain_b_13__v, vec![]),
        );
        ns.set(
            S::find_longest_match,
            p::Func::plain(
                &SequenceMatcher_find_longest_match_36__D,
                SequenceMatcher_find_longest_match_36__v,
                vec![Val::Unbound, Val::Int(0i64), Val::None, Val::Int(0i64), Val::None],
            ),
        );
        ns.set(
            S::get_matching_blocks,
            p::Func::plain(
                &SequenceMatcher_get_matching_blocks_64__D,
                SequenceMatcher_get_matching_blocks_64__v,
                vec![],
            ),
        );
        ns.set(
            S::get_opcodes,
            p::Func::plain(&SequenceMatcher_get_opcodes_88__D, SequenceMatcher_get_opcodes_88__v, vec![]),
        );
        ns.set(
            S::get_grouped_opcodes,
            p::Func::plain(
                &SequenceMatcher_get_grouped_opcodes_99__D,
                SequenceMatcher_get_grouped_opcodes_99__v,
                vec![Val::Unbound, Val::Int(3i64)],
            ),
        );
        ns.set(S::ratio, p::Func::plain(&SequenceMatcher_ratio_124__D, SequenceMatcher_ratio_124__v, vec![]));
        ns.set(
            S::quick_ratio,
            p::Func::plain(&SequenceMatcher_quick_ratio_128__D, SequenceMatcher_quick_ratio_128__v, vec![]),
        );
        ns.set(
            S::real_quick_ratio,
            p::Func::plain(&SequenceMatcher_real_quick_ratio_140__D, SequenceMatcher_real_quick_ratio_140__v, vec![]),
        );
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(20)]))?);
        let made = p::build_class("SequenceMatcher", "SequenceMatcher", __NAME, vec![], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(&Differ___init___158__D, Differ___init___158__v, vec![Val::Unbound, Val::None, Val::None]),
        );
        ns.set(S::compare, p::Func::plain(&Differ_compare_161__D, Differ_compare_161__v, vec![]));
        ns.set(S::_dump, p::Func::plain(&Differ__dump_170__D, Differ__dump_170__v, vec![]));
        ns.set(S::_plain_replace, p::Func::plain(&Differ__plain_replace_174__D, Differ__plain_replace_174__v, vec![]));
        ns.set(S::_fancy_replace, p::Func::plain(&Differ__fancy_replace_178__D, Differ__fancy_replace_178__v, vec![]));
        ns.set(S::_fancy_helper, p::Func::plain(&Differ__fancy_helper_210__D, Differ__fancy_helper_210__v, vec![]));
        ns.set(S::_qformat, p::Func::plain(&Differ__qformat_211__D, Differ__qformat_211__v, vec![]));
        let made = p::build_class("Differ", "Differ", __NAME, vec![], ns)?;
        made
    });
    __set(4, p::re::module());
    __set(13, p::attr(&p::call_method(&__g(4)?, S::compile, Args::from([__k(32)]))?, S::r#match)?);
    __set(21, __k(48));
    __set(22, __k(48));
    __set(23, __k(48));
    __set(24, __k(48));
    __set(25, __k(49));
    __set(27, IS_CHARACTER_JUNK__f());
    __set(29, IS_CHARACTER_JUNK__f());
    __set(5, __k(69));
    __set(6, __k(70));
    __set(7, __k(71));
    __set(8, __k(72));
    __set(9, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::_file_template,
            (match ns.get(S::_file_template) {
                Some(v) => v,
                None => __g(5)?,
            }),
        );
        ns.set(
            S::_styles,
            (match ns.get(S::_styles) {
                Some(v) => v,
                None => __g(6)?,
            }),
        );
        ns.set(
            S::_table_template,
            (match ns.get(S::_table_template) {
                Some(v) => v,
                None => __g(7)?,
            }),
        );
        ns.set(
            S::_legend,
            (match ns.get(S::_legend) {
                Some(v) => v,
                None => __g(8)?,
            }),
        );
        ns.set(S::_default_prefix, Val::Int(0i64));
        ns.set(
            S::__init__,
            p::Func::plain(
                &HtmlDiff___init___363__D,
                HtmlDiff___init___363__v,
                vec![Val::Unbound, Val::Int(8i64), Val::None, Val::None, IS_CHARACTER_JUNK__f()],
            ),
        );
        ns.set(
            S::make_file,
            p::Func::plain(
                &HtmlDiff_make_file_368__D,
                HtmlDiff_make_file_368__v,
                vec![
                    Val::Unbound,
                    Val::Unbound,
                    Val::Unbound,
                    __k(13),
                    __k(13),
                    Val::Bool(false),
                    Val::Int(5i64),
                    __k(75),
                ],
            ),
        );
        ns.set(
            S::_tab_newline_replace,
            p::Func::plain(&HtmlDiff__tab_newline_replace_369__D, HtmlDiff__tab_newline_replace_369__v, vec![]),
        );
        ns.set(S::_split_line, p::Func::plain(&HtmlDiff__split_line_377__D, HtmlDiff__split_line_377__v, vec![]));
        ns.set(S::_line_wrapper, p::Func::plain(&HtmlDiff__line_wrapper_379__D, HtmlDiff__line_wrapper_379__v, vec![]));
        ns.set(
            S::_collect_lines,
            p::Func::plain(&HtmlDiff__collect_lines_395__D, HtmlDiff__collect_lines_395__v, vec![]),
        );
        ns.set(S::_format_line, p::Func::plain(&HtmlDiff__format_line_410__D, HtmlDiff__format_line_410__v, vec![]));
        ns.set(S::_make_prefix, p::Func::plain(&HtmlDiff__make_prefix_414__D, HtmlDiff__make_prefix_414__v, vec![]));
        ns.set(
            S::_convert_flags,
            p::Func::plain(&HtmlDiff__convert_flags_418__D, HtmlDiff__convert_flags_418__v, vec![]),
        );
        ns.set(
            S::make_table,
            p::Func::plain(
                &HtmlDiff_make_table_431__D,
                HtmlDiff_make_table_431__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, __k(13), __k(13), Val::Bool(false), Val::Int(5i64)],
            ),
        );
        let made = p::build_class("HtmlDiff", "HtmlDiff", __NAME, vec![__k(73)], ns)?;
        made
    });
    __set(4, Val::Unbound);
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
pub fn g__Match() -> R {
    __g(1)
}
pub fn g__SequenceMatcher() -> R {
    __g(2)
}
pub fn g__Differ() -> R {
    __g(3)
}
pub fn g__re() -> R {
    __g(4)
}
pub fn g___file_template() -> R {
    __g(5)
}
pub fn g___styles() -> R {
    __g(6)
}
pub fn g___table_template() -> R {
    __g(7)
}
pub fn g___legend() -> R {
    __g(8)
}
pub fn g__HtmlDiff() -> R {
    __g(9)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_nlargest" => __k(112),
        "_namedtuple" => __k(113),
        "GenericAlias" => __k(20),
        "_calculate_ratio" => _calculate_ratio__f(),
        "get_close_matches" => get_close_matches__f(),
        "_keep_original_ws" => _keep_original_ws__f(),
        "IS_LINE_JUNK" => IS_LINE_JUNK__f(),
        "IS_CHARACTER_JUNK" => IS_CHARACTER_JUNK__f(),
        "_format_range_unified" => _format_range_unified__f(),
        "unified_diff" => unified_diff__f(),
        "_format_range_context" => _format_range_context__f(),
        "context_diff" => context_diff__f(),
        "_check_types" => _check_types__f(),
        "diff_bytes" => diff_bytes__f(),
        "ndiff" => ndiff__f(),
        "_mdiff" => _mdiff__f(),
        "restore" => restore__f(),
        "_test" => _test__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(33); static __K: p::Globals = p::Globals::new(114); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("get_close_matches"),
    || Val::str("ndiff"),
    || Val::str("restore"),
    || Val::str("SequenceMatcher"),
    || Val::str("Differ"),
    || Val::str("IS_CHARACTER_JUNK"),
    || Val::str("IS_LINE_JUNK"),
    || Val::str("context_diff"),
    || Val::str("unified_diff"),
    || Val::str("diff_bytes"),
    || Val::str("HtmlDiff"),
    || Val::str("Match"),
    || Val::str("a b size"),
    || Val::str(""),
    || p::builtins::function(S::map).unwrap_or_default(),
    || Val::str("replace"),
    || Val::str("delete"),
    || Val::str("insert"),
    || Val::str("equal"),
    || Val::tuple([Val::str("equal"), Val::Int(0i64), Val::Int(1i64), Val::Int(0i64), Val::Int(1i64)]),
    || p::native_attr(&p::weak::types::module(), S::GenericAlias),
    || Val::str("n must be > 0: %r"),
    || Val::str("cutoff must be in [0.0, 1.0]: %r"),
    || Val::str("-"),
    || Val::str("+"),
    || Val::str(" "),
    || Val::str("unknown tag %r"),
    || Val::str("%s %s"),
    || Val::str("^"),
    || Val::str("  "),
    || Val::str("- "),
    || Val::str("+ "),
    || Val::str("\\s*(?:#\\s*)?$"),
    || Val::str("{}"),
    || Val::str("{},{}"),
    || Val::str("\t{}"),
    || Val::str("--- {}{}{}"),
    || Val::str("+++ {}{}{}"),
    || Val::str("@@ -{} +{} @@{}"),
    || p::const_set([Val::str("delete"), Val::str("replace")]),
    || p::const_set([Val::str("insert"), Val::str("replace")]),
    || Val::str("! "),
    || Val::str("*** {}{}{}"),
    || Val::str("***************"),
    || Val::str("*** {} ****{}"),
    || Val::str("--- {} ----{}"),
    || Val::str("lines to compare must be str, not %s (%r)"),
    || Val::str("all arguments must be str, not: %r"),
    || Val::bytes(b""),
    || Val::bytes(b"\x0a"),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || Val::str("all arguments must be bytes, not %s (%r)"),
    || Val::str("(\\++|\\-+|\\^+)"),
    || Val::str("\u{0}"),
    || Val::str("\u{1}"),
    || p::builtins::function(S::next).unwrap_or_default(),
    || Val::str("X"),
    || Val::str("-?+?"),
    || Val::str("?"),
    || Val::str("--++"),
    || Val::tuple([Val::str("--?+"), Val::str("--+"), Val::str("- ")]),
    || Val::str("-+?"),
    || Val::str("-?+"),
    || Val::str("+--"),
    || Val::tuple([Val::str("+ "), Val::str("+-")]),
    || Val::tuple([Val::None, Val::tuple([Val::str(""), Val::str("\n")]), Val::Bool(true)]),
    || Val::tuple([Val::tuple([Val::str(""), Val::str("\n")]), Val::None, Val::Bool(true)]),
    || Val::tuple([Val::None, Val::None, Val::None]),
    || {
        Val::str(
            "\n<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\"\n          \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd\">\n\n<html>\n\n<head>\n    <meta http-equiv=\"Content-Type\"\n          content=\"text/html; charset=%(charset)s\" />\n    <title></title>\n    <style type=\"text/css\">%(styles)s\n    </style>\n</head>\n\n<body>\n    %(table)s%(legend)s\n</body>\n\n</html>",
        )
    },
    || {
        Val::str(
            "\n        table.diff {font-family: Menlo, Consolas, Monaco, Liberation Mono, Lucida Console, monospace; border:medium}\n        .diff_header {background-color:#e0e0e0}\n        td.diff_header {text-align:right}\n        .diff_next {background-color:#c0c0c0}\n        .diff_add {background-color:#aaffaa}\n        .diff_chg {background-color:#ffff77}\n        .diff_sub {background-color:#ffaaaa}",
        )
    },
    || {
        Val::str(
            "\n    <table class=\"diff\" id=\"difflib_chg_%(prefix)s_top\"\n           cellspacing=\"0\" cellpadding=\"0\" rules=\"groups\" >\n        <colgroup></colgroup> <colgroup></colgroup> <colgroup></colgroup>\n        <colgroup></colgroup> <colgroup></colgroup> <colgroup></colgroup>\n        %(header_row)s\n        <tbody>\n%(data_rows)s        </tbody>\n    </table>",
        )
    },
    || {
        Val::str(
            "\n    <table class=\"diff\" summary=\"Legends\">\n        <tr> <th colspan=\"2\"> Legends </th> </tr>\n        <tr> <td> <table border=\"\" summary=\"Colors\">\n                      <tr><th> Colors </th> </tr>\n                      <tr><td class=\"diff_add\">&nbsp;Added&nbsp;</td></tr>\n                      <tr><td class=\"diff_chg\">Changed</td> </tr>\n                      <tr><td class=\"diff_sub\">Deleted</td> </tr>\n                  </table></td>\n             <td> <table border=\"\" summary=\"Links\">\n                      <tr><th colspan=\"2\"> Links </th> </tr>\n                      <tr><td>(f)irst change</td> </tr>\n                      <tr><td>(n)ext change</td> </tr>\n                      <tr><td>(t)op</td> </tr>\n                  </table></td> </tr>\n    </table>",
        )
    },
    || p::tval(T::Object),
    || Val::str("xmlcharrefreplace"),
    || Val::str("utf-8"),
    || Val::str("\t"),
    || Val::str("\n"),
    || Val::str(">"),
    || Val::tuple([Val::str(""), Val::str(" ")]),
    || Val::str("%d"),
    || Val::str(" id=\"%s%s\""),
    || Val::str("&"),
    || Val::str("&amp;"),
    || Val::str("&gt;"),
    || Val::str("<"),
    || Val::str("&lt;"),
    || Val::str("&nbsp;"),
    || Val::str("<td class=\"diff_header\"%s>%s</td><td nowrap=\"nowrap\">%s</td>"),
    || Val::str("from%d_"),
    || Val::str("to%d_"),
    || Val::str(" id=\"difflib_chg_%s_%d\""),
    || Val::str("<a href=\"#difflib_chg_%s_%d\">n</a>"),
    || Val::str("<td></td><td>&nbsp;No Differences Found&nbsp;</td>"),
    || Val::str("<td></td><td>&nbsp;Empty File&nbsp;</td>"),
    || Val::str("<a href=\"#difflib_chg_%s_0\">f</a>"),
    || Val::str("<a href=\"#difflib_chg_%s_top\">t</a>"),
    || Val::str("            <tr><td class=\"diff_next\"%s>%s</td>%s"),
    || Val::str("<td class=\"diff_next\">%s</td>%s</tr>\n"),
    || Val::str("        </tbody>        \n        <tbody>\n"),
    || Val::str("<th class=\"diff_next\"><br /></th>"),
    || Val::str("<th colspan=\"2\" class=\"diff_header\">%s</th>"),
    || Val::str("<thead><tr>%s%s%s%s</tr></thead>"),
    || Val::str("\u{0}+"),
    || Val::str("<span class=\"diff_add\">"),
    || Val::str("\u{0}-"),
    || Val::str("<span class=\"diff_sub\">"),
    || Val::str("\u{0}^"),
    || Val::str("<span class=\"diff_chg\">"),
    || Val::str("</span>"),
    || Val::str("unknown delta choice (must be 1 or 2): %r"),
    || p::stub("doctest.testmod"),
    || p::native_attr(&p::math::heapq::module(), S::nlargest),
    || p::native_attr(&p::collections::module(), S::namedtuple),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "Match",
    "SequenceMatcher",
    "Differ",
    "re",
    "_file_template",
    "_styles",
    "_table_template",
    "_legend",
    "HtmlDiff",
    "_calculate_ratio",
    "get_close_matches",
    "_keep_original_ws",
    "IS_LINE_JUNK.pat",
    "IS_LINE_JUNK",
    "IS_CHARACTER_JUNK",
    "_format_range_unified",
    "unified_diff",
    "_format_range_context",
    "context_diff",
    "_check_types",
    "diff_bytes.fromfile",
    "diff_bytes.tofile",
    "diff_bytes.fromfiledate",
    "diff_bytes.tofiledate",
    "diff_bytes.lineterm",
    "diff_bytes",
    "ndiff.charjunk",
    "ndiff",
    "_mdiff.charjunk",
    "_mdiff",
    "restore",
    "_test",
];
pub fn _calculate_ratio(mut matches: Val, mut length: Val) -> R {
    if p::truthy(&length)? {
        return Ok(p::div(&p::mul(2.0f64, &matches)?, &length)?);
    }
    return Ok(Val::Float(1.0f64));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _calculate_ratio__v(a: &mut [Val]) -> R {
    _calculate_ratio(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _calculate_ratio__D: p::FnDef = p::FnDef {
    name: "_calculate_ratio",
    qualname: "_calculate_ratio",
    module: __NAME,
    params: &[(S::matches, p::Kind::Normal), (S::length, p::Kind::Normal)],
};
pub fn _calculate_ratio__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&_calculate_ratio__D, _calculate_ratio__v, vec![]))
}
pub fn SequenceMatcher___init___1(mut self_: Val, mut isjunk: Val, mut a: Val, mut b: Val, mut autojunk: Val) -> R {
    let t2_ = isjunk.clone();
    p::set_attr(&self_, S::isjunk, t2_)?;
    let t3_ = Val::None;
    p::set_attr(&self_, S::a, t3_.clone())?;
    p::set_attr(&self_, S::b, t3_)?;
    let t4_ = autojunk.clone();
    p::set_attr(&self_, S::autojunk, t4_)?;
    p::call_method(&self_, S::set_seqs, Args::from([a.clone(), b.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher___init___1__v(a: &mut [Val]) -> R {
    SequenceMatcher___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static SequenceMatcher___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "SequenceMatcher.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::isjunk, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::autojunk, p::Kind::Normal),
    ],
};
pub fn SequenceMatcher_set_seqs_5(mut self_: Val, mut a: Val, mut b: Val) -> R {
    p::call_method(&self_, S::set_seq1, Args::from([a.clone()]))?;
    p::call_method(&self_, S::set_seq2, Args::from([b.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_set_seqs_5__v(a: &mut [Val]) -> R {
    SequenceMatcher_set_seqs_5(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static SequenceMatcher_set_seqs_5__D: p::FnDef = p::FnDef {
    name: "set_seqs",
    qualname: "SequenceMatcher.set_seqs",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn SequenceMatcher_set_seq1_6(mut self_: Val, mut a: Val) -> R {
    if p::same(&a, &p::attr(&self_, S::a)?) {
        return Ok(Val::None);
    }
    let t7_ = a.clone();
    p::set_attr(&self_, S::a, t7_)?;
    let t8_ = Val::None;
    p::set_attr(&self_, S::matching_blocks, t8_.clone())?;
    p::set_attr(&self_, S::opcodes, t8_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_set_seq1_6__v(a: &mut [Val]) -> R {
    SequenceMatcher_set_seq1_6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SequenceMatcher_set_seq1_6__D: p::FnDef = p::FnDef {
    name: "set_seq1",
    qualname: "SequenceMatcher.set_seq1",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal)],
};
pub fn SequenceMatcher_set_seq2_9(mut self_: Val, mut b: Val) -> R {
    if p::same(&b, &p::attr(&self_, S::b)?) {
        return Ok(Val::None);
    }
    let t10_ = b.clone();
    p::set_attr(&self_, S::b, t10_)?;
    let t11_ = Val::None;
    p::set_attr(&self_, S::matching_blocks, t11_.clone())?;
    p::set_attr(&self_, S::opcodes, t11_)?;
    let t12_ = Val::None;
    p::set_attr(&self_, S::fullbcount, t12_)?;
    p::call_method(&self_, S::_SequenceMatcher__chain_b, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_set_seq2_9__v(a: &mut [Val]) -> R {
    SequenceMatcher_set_seq2_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SequenceMatcher_set_seq2_9__D: p::FnDef = p::FnDef {
    name: "set_seq2",
    qualname: "SequenceMatcher.set_seq2",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn SequenceMatcher___chain_b_13(mut self_: Val) -> R {
    let mut b = Val::Unbound;
    let mut b2j = Val::Unbound;
    let mut i = Val::Unbound;
    let mut elt = Val::Unbound;
    let mut indices = Val::Unbound;
    let mut junk = Val::Unbound;
    let mut isjunk = Val::Unbound;
    let mut popular = Val::Unbound;
    let mut n = Val::Unbound;
    let mut ntest = Val::Unbound;
    let mut idxs = Val::Unbound;
    b = p::attr(&self_, S::b)?;
    let t14_ = Val::dict(Default::default());
    p::set_attr(&self_, S::b2j, t14_.clone())?;
    b2j = t14_;
    let mut it15_ = p::builtins::enumerate(&b, &Val::Unbound)?;
    'l17_: while let Some(t16_) = it15_.next()? {
        let [t18_, t19_] = p::unpack::<2>(&t16_)?;
        i = t18_;
        elt = t19_;
        indices = p::call_method(&b2j, S::setdefault, Args::from([elt.clone(), Val::list(vec![])]))?;
        p::call_method(&indices, S::append, Args::from([i.clone()]))?;
    }
    let t20_ = Val::set(Default::default());
    p::set_attr(&self_, S::bjunk, t20_.clone())?;
    junk = t20_;
    isjunk = p::attr(&self_, S::isjunk)?;
    if p::truthy(&isjunk)? {
        let mut it21_ = p::iter(&p::call_method(&b2j, S::keys, Args::default())?)?;
        'l23_: while let Some(t22_) = it21_.next()? {
            elt = t22_;
            if p::truthy(&p::call(&isjunk, Args::from([elt.clone()]))?)? {
                p::call_method(&junk, S::add, Args::from([elt.clone()]))?;
            }
        }
        let mut it24_ = p::iter(&junk)?;
        'l26_: while let Some(t25_) = it24_.next()? {
            elt = t25_;
            p::delitem(&b2j, &elt.clone())?;
        }
    }
    let t27_ = Val::set(Default::default());
    p::set_attr(&self_, S::bpopular, t27_.clone())?;
    popular = t27_;
    n = Val::Int(p::len(&b)?);
    if (p::truthy(&p::attr(&self_, S::autojunk)?)? && p::ge(&n, 200i64)?) {
        ntest = p::add(&p::floordiv(&n, 100i64)?, 1i64)?;
        let mut it28_ = p::iter(&p::call_method(&b2j, S::items, Args::default())?)?;
        'l30_: while let Some(t29_) = it28_.next()? {
            let [t31_, t32_] = p::unpack::<2>(&t29_)?;
            elt = t31_;
            idxs = t32_;
            if p::gt(p::len(&idxs)?, &ntest)? {
                p::call_method(&popular, S::add, Args::from([elt.clone()]))?;
            }
        }
        let mut it33_ = p::iter(&popular)?;
        'l35_: while let Some(t34_) = it33_.next()? {
            elt = t34_;
            p::delitem(&b2j, &elt.clone())?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher___chain_b_13__v(a: &mut [Val]) -> R {
    SequenceMatcher___chain_b_13(std::mem::take(&mut a[0]))
}
static SequenceMatcher___chain_b_13__D: p::FnDef = p::FnDef {
    name: "__chain_b",
    qualname: "SequenceMatcher.__chain_b",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SequenceMatcher_find_longest_match_36(
    mut self_: Val,
    mut alo: Val,
    mut ahi: Val,
    mut blo: Val,
    mut bhi: Val,
) -> R {
    let mut a = Val::Unbound;
    let mut b = Val::Unbound;
    let mut b2j = Val::Unbound;
    let mut isbjunk = Val::Unbound;
    let mut besti = Val::Unbound;
    let mut bestj = Val::Unbound;
    let mut bestsize = Val::Unbound;
    let mut j2len = Val::Unbound;
    let mut nothing = Val::Unbound;
    let mut i = Val::Unbound;
    let mut j2lenget = Val::Unbound;
    let mut newj2len = Val::Unbound;
    let mut j = Val::Unbound;
    let mut k = Val::Unbound;
    let t37_ = p::attr(&self_, S::a)?;
    let t38_ = p::attr(&self_, S::b)?;
    let t39_ = p::attr(&self_, S::b2j)?;
    let t40_ = p::attr(&p::attr(&self_, S::bjunk)?, S::__contains__)?;
    a = t37_;
    b = t38_;
    b2j = t39_;
    isbjunk = t40_;
    if ahi.is_none() {
        ahi = Val::Int(p::len(&a)?);
    }
    if bhi.is_none() {
        bhi = Val::Int(p::len(&b)?);
    }
    let t41_ = alo.clone();
    let t42_ = blo.clone();
    let t43_ = Val::Int(0i64);
    besti = t41_;
    bestj = t42_;
    bestsize = t43_;
    j2len = Val::dict(Default::default());
    nothing = Val::list(vec![]);
    let mut it44_ = p::range_iter(&[alo.clone(), ahi.clone()])?;
    'l46_: while let Some(t45_) = it44_.next()? {
        i = t45_;
        j2lenget = p::attr(&j2len, S::get)?;
        newj2len = Val::dict(Default::default());
        let mut it47_ = p::iter(&p::call_method(&b2j, S::get, Args::from([p::getitem(&a, &i)?, nothing.clone()]))?)?;
        'l49_: while let Some(t48_) = it47_.next()? {
            j = t48_;
            if p::lt(&j, &blo)? {
                continue 'l49_;
            }
            if p::ge(&j, &bhi)? {
                break 'l49_;
            }
            let t50_ = p::add(&p::call(&j2lenget, Args::from([p::sub(&j, 1i64)?, Val::Int(0i64)]))?, 1i64)?;
            k = t50_.clone();
            p::setitem(&newj2len, &j, t50_)?;
            if p::gt(&k, &bestsize)? {
                let t51_ = p::add(&p::sub(&i, &k)?, 1i64)?;
                let t52_ = p::add(&p::sub(&j, &k)?, 1i64)?;
                let t53_ = k.clone();
                besti = t51_;
                bestj = t52_;
                bestsize = t53_;
            }
        }
        j2len = newj2len.clone();
    }
    'l54_: while (p::gt(&besti, &alo)?
        && p::gt(&bestj, &blo)?
        && !p::truthy(&p::call(&isbjunk, Args::from([p::getitem(&b, &p::sub(&bestj, 1i64)?)?]))?)?
        && p::eq(&p::getitem(&a, &p::sub(&besti, 1i64)?)?, &p::getitem(&b, &p::sub(&bestj, 1i64)?)?)?)
    {
        let t55_ = p::sub(&besti, 1i64)?;
        let t56_ = p::sub(&bestj, 1i64)?;
        let t57_ = p::add(&bestsize, 1i64)?;
        besti = t55_;
        bestj = t56_;
        bestsize = t57_;
    }
    'l58_: while (p::lt(&p::add(&besti, &bestsize)?, &ahi)?
        && p::lt(&p::add(&bestj, &bestsize)?, &bhi)?
        && !p::truthy(&p::call(&isbjunk, Args::from([p::getitem(&b, &p::add(&bestj, &bestsize)?)?]))?)?
        && p::eq(&p::getitem(&a, &p::add(&besti, &bestsize)?)?, &p::getitem(&b, &p::add(&bestj, &bestsize)?)?)?)
    {
        p::augment(p::Op::Add, Val::Int(1i64), &mut bestsize)?;
    }
    'l59_: while (p::gt(&besti, &alo)?
        && p::gt(&bestj, &blo)?
        && p::truthy(&p::call(&isbjunk, Args::from([p::getitem(&b, &p::sub(&bestj, 1i64)?)?]))?)?
        && p::eq(&p::getitem(&a, &p::sub(&besti, 1i64)?)?, &p::getitem(&b, &p::sub(&bestj, 1i64)?)?)?)
    {
        let t60_ = p::sub(&besti, 1i64)?;
        let t61_ = p::sub(&bestj, 1i64)?;
        let t62_ = p::add(&bestsize, 1i64)?;
        besti = t60_;
        bestj = t61_;
        bestsize = t62_;
    }
    'l63_: while (p::lt(&p::add(&besti, &bestsize)?, &ahi)?
        && p::lt(&p::add(&bestj, &bestsize)?, &bhi)?
        && p::truthy(&p::call(&isbjunk, Args::from([p::getitem(&b, &p::add(&bestj, &bestsize)?)?]))?)?
        && p::eq(&p::getitem(&a, &p::add(&besti, &bestsize)?)?, &p::getitem(&b, &p::add(&bestj, &bestsize)?)?)?)
    {
        bestsize = p::add(&bestsize, 1i64)?;
    }
    return Ok(p::call(&__g(1)?, Args::from([besti.clone(), bestj.clone(), bestsize.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_find_longest_match_36__v(a: &mut [Val]) -> R {
    SequenceMatcher_find_longest_match_36(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static SequenceMatcher_find_longest_match_36__D: p::FnDef = p::FnDef {
    name: "find_longest_match",
    qualname: "SequenceMatcher.find_longest_match",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::alo, p::Kind::Normal),
        (S::ahi, p::Kind::Normal),
        (S::blo, p::Kind::Normal),
        (S::bhi, p::Kind::Normal),
    ],
};
pub fn SequenceMatcher_get_matching_blocks_64(mut self_: Val) -> R {
    let mut la = Val::Unbound;
    let mut lb = Val::Unbound;
    let mut queue = Val::Unbound;
    let mut matching_blocks = Val::Unbound;
    let mut alo = Val::Unbound;
    let mut ahi = Val::Unbound;
    let mut blo = Val::Unbound;
    let mut bhi = Val::Unbound;
    let mut i = Val::Unbound;
    let mut j = Val::Unbound;
    let mut k = Val::Unbound;
    let mut x = Val::Unbound;
    let mut i1 = Val::Unbound;
    let mut j1 = Val::Unbound;
    let mut k1 = Val::Unbound;
    let mut non_adjacent = Val::Unbound;
    let mut i2 = Val::Unbound;
    let mut j2 = Val::Unbound;
    let mut k2 = Val::Unbound;
    if !p::attr(&self_, S::matching_blocks)?.is_none() {
        return Ok(p::attr(&self_, S::matching_blocks)?);
    }
    let t65_ = Val::Int(p::len(&p::attr(&self_, S::a)?)?);
    let t66_ = Val::Int(p::len(&p::attr(&self_, S::b)?)?);
    la = t65_;
    lb = t66_;
    queue = Val::list(vec![Val::tuple([Val::Int(0i64), la.clone(), Val::Int(0i64), lb.clone()])]);
    matching_blocks = Val::list(vec![]);
    'l67_: while p::truthy(&queue)? {
        let t68_ = p::call_method(&queue, S::pop, Args::default())?;
        let [t69_, t70_, t71_, t72_] = p::unpack::<4>(&t68_)?;
        alo = t69_;
        ahi = t70_;
        blo = t71_;
        bhi = t72_;
        let t73_ = p::call_method(
            &self_,
            S::find_longest_match,
            Args::from([alo.clone(), ahi.clone(), blo.clone(), bhi.clone()]),
        )?;
        let [t74_, t75_, t76_] = p::unpack::<3>(&t73_.clone())?;
        i = t74_;
        j = t75_;
        k = t76_;
        x = t73_;
        if p::truthy(&k)? {
            p::call_method(&matching_blocks, S::append, Args::from([x.clone()]))?;
            if (p::lt(&alo, &i)? && p::lt(&blo, &j)?) {
                p::call_method(
                    &queue,
                    S::append,
                    Args::from([Val::tuple([alo.clone(), i.clone(), blo.clone(), j.clone()])]),
                )?;
            }
            if (p::lt(&p::add(&i, &k)?, &ahi)? && p::lt(&p::add(&j, &k)?, &bhi)?) {
                p::call_method(
                    &queue,
                    S::append,
                    Args::from([Val::tuple([p::add(&i, &k)?, ahi.clone(), p::add(&j, &k)?, bhi.clone()])]),
                )?;
            }
        }
    }
    p::call_method(&matching_blocks, S::sort, Args::default())?;
    let t77_ = Val::Int(0i64);
    i1 = t77_.clone();
    j1 = t77_.clone();
    k1 = t77_;
    non_adjacent = Val::list(vec![]);
    let mut it78_ = p::iter(&matching_blocks)?;
    'l80_: while let Some(t79_) = it78_.next()? {
        let [t81_, t82_, t83_] = p::unpack::<3>(&t79_)?;
        i2 = t81_;
        j2 = t82_;
        k2 = t83_;
        if (p::eq(&p::add(&i1, &k1)?, &i2)? && p::eq(&p::add(&j1, &k1)?, &j2)?) {
            p::augment(p::Op::Add, k2.clone(), &mut k1)?;
        } else {
            if p::truthy(&k1)? {
                p::call_method(
                    &non_adjacent,
                    S::append,
                    Args::from([Val::tuple([i1.clone(), j1.clone(), k1.clone()])]),
                )?;
            }
            let t84_ = i2.clone();
            let t85_ = j2.clone();
            let t86_ = k2.clone();
            i1 = t84_;
            j1 = t85_;
            k1 = t86_;
        }
    }
    if p::truthy(&k1)? {
        p::call_method(&non_adjacent, S::append, Args::from([Val::tuple([i1.clone(), j1.clone(), k1.clone()])]))?;
    }
    p::call_method(&non_adjacent, S::append, Args::from([Val::tuple([la.clone(), lb.clone(), Val::Int(0i64)])]))?;
    let t87_ =
        Val::list(p::to_vec(&p::call(&__k(14), Args::from([p::attr(&__g(1)?, S::_make)?, non_adjacent.clone()]))?)?);
    p::set_attr(&self_, S::matching_blocks, t87_)?;
    return Ok(p::attr(&self_, S::matching_blocks)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_get_matching_blocks_64__v(a: &mut [Val]) -> R {
    SequenceMatcher_get_matching_blocks_64(std::mem::take(&mut a[0]))
}
static SequenceMatcher_get_matching_blocks_64__D: p::FnDef = p::FnDef {
    name: "get_matching_blocks",
    qualname: "SequenceMatcher.get_matching_blocks",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SequenceMatcher_get_opcodes_88(mut self_: Val) -> R {
    let mut i = Val::Unbound;
    let mut j = Val::Unbound;
    let mut answer = Val::Unbound;
    let mut ai = Val::Unbound;
    let mut bj = Val::Unbound;
    let mut size = Val::Unbound;
    let mut tag = Val::Unbound;
    if !p::attr(&self_, S::opcodes)?.is_none() {
        return Ok(p::attr(&self_, S::opcodes)?);
    }
    let t89_ = Val::Int(0i64);
    i = t89_.clone();
    j = t89_;
    let t90_ = Val::list(vec![]);
    p::set_attr(&self_, S::opcodes, t90_.clone())?;
    answer = t90_;
    let mut it91_ = p::iter(&p::call_method(&self_, S::get_matching_blocks, Args::default())?)?;
    'l93_: while let Some(t92_) = it91_.next()? {
        let [t94_, t95_, t96_] = p::unpack::<3>(&t92_)?;
        ai = t94_;
        bj = t95_;
        size = t96_;
        tag = __k(13);
        if (p::lt(&i, &ai)? && p::lt(&j, &bj)?) {
            tag = __k(15);
        } else {
            if p::lt(&i, &ai)? {
                tag = __k(16);
            } else {
                if p::lt(&j, &bj)? {
                    tag = __k(17);
                }
            }
        }
        if p::truthy(&tag)? {
            p::call_method(
                &answer,
                S::append,
                Args::from([Val::tuple([tag.clone(), i.clone(), ai.clone(), j.clone(), bj.clone()])]),
            )?;
        }
        let t97_ = p::add(&ai, &size)?;
        let t98_ = p::add(&bj, &size)?;
        i = t97_;
        j = t98_;
        if p::truthy(&size)? {
            p::call_method(
                &answer,
                S::append,
                Args::from([Val::tuple([__k(18), ai.clone(), i.clone(), bj.clone(), j.clone()])]),
            )?;
        }
    }
    return Ok(answer.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_get_opcodes_88__v(a: &mut [Val]) -> R {
    SequenceMatcher_get_opcodes_88(std::mem::take(&mut a[0]))
}
static SequenceMatcher_get_opcodes_88__D: p::FnDef = p::FnDef {
    name: "get_opcodes",
    qualname: "SequenceMatcher.get_opcodes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SequenceMatcher_get_grouped_opcodes_99(mut self_: Val, mut n: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut codes = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut i1 = Val::Unbound;
        let mut i2 = Val::Unbound;
        let mut j1 = Val::Unbound;
        let mut j2 = Val::Unbound;
        let mut nn = Val::Unbound;
        let mut group = Val::Unbound;
        codes = p::call_method(&self_, S::get_opcodes, Args::default())?;
        if !p::truthy(&codes)? {
            codes = Val::list(vec![__k(19)]);
        }
        if p::eq_str(&p::at(&p::at(&codes, 0i64)?, 0i64)?, "equal")? {
            let t100_ = p::at(&codes, 0i64)?;
            let [t101_, t102_, t103_, t104_, t105_] = p::unpack::<5>(&t100_)?;
            tag = t101_;
            i1 = t102_;
            i2 = t103_;
            j1 = t104_;
            j2 = t105_;
            let t106_ = Val::tuple([
                tag.clone(),
                p::builtins::max2(i1.clone(), p::sub(&i2, &n)?)?,
                i2.clone(),
                p::builtins::max2(j1.clone(), p::sub(&j2, &n)?)?,
                j2.clone(),
            ]);
            p::setitem(&codes, &Val::Int(0i64), t106_)?;
        }
        if p::eq_str(&p::at(&p::at(&codes, (-1i64))?, 0i64)?, "equal")? {
            let t107_ = p::at(&codes, (-1i64))?;
            let [t108_, t109_, t110_, t111_, t112_] = p::unpack::<5>(&t107_)?;
            tag = t108_;
            i1 = t109_;
            i2 = t110_;
            j1 = t111_;
            j2 = t112_;
            let t113_ = Val::tuple([
                tag.clone(),
                i1.clone(),
                p::builtins::min2(i2.clone(), p::add(&i1, &n)?)?,
                j1.clone(),
                p::builtins::min2(j2.clone(), p::add(&j1, &n)?)?,
            ]);
            p::setitem(&codes, &Val::Int((-1i64)), t113_)?;
        }
        nn = p::add(&n, &n)?;
        group = Val::list(vec![]);
        let mut it114_ = p::iter(&codes)?;
        'l116_: while let Some(t115_) = it114_.next()? {
            let [t117_, t118_, t119_, t120_, t121_] = p::unpack::<5>(&t115_)?;
            tag = t117_;
            i1 = t118_;
            i2 = t119_;
            j1 = t120_;
            j2 = t121_;
            if (p::eq_str(&tag, "equal")? && p::gt(&p::sub(&i2, &i1)?, &nn)?) {
                p::call_method(
                    &group,
                    S::append,
                    Args::from([Val::tuple([
                        tag.clone(),
                        i1.clone(),
                        p::builtins::min2(i2.clone(), p::add(&i1, &n)?)?,
                        j1.clone(),
                        p::builtins::min2(j2.clone(), p::add(&j1, &n)?)?,
                    ])]),
                )?;
                y__.give(group.clone()).await?;
                group = Val::list(vec![]);
                let t122_ = p::builtins::max2(i1.clone(), p::sub(&i2, &n)?)?;
                let t123_ = p::builtins::max2(j1.clone(), p::sub(&j2, &n)?)?;
                i1 = t122_;
                j1 = t123_;
            }
            p::call_method(
                &group,
                S::append,
                Args::from([Val::tuple([tag.clone(), i1.clone(), i2.clone(), j1.clone(), j2.clone()])]),
            )?;
        }
        if (p::truthy(&group)?
            && !(p::eq(p::len(&group)?, 1i64)? && p::eq_str(&p::at(&p::at(&group, 0i64)?, 0i64)?, "equal")?))
        {
            y__.give(group.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn SequenceMatcher_get_grouped_opcodes_99__v(a: &mut [Val]) -> R {
    SequenceMatcher_get_grouped_opcodes_99(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SequenceMatcher_get_grouped_opcodes_99__D: p::FnDef = p::FnDef {
    name: "get_grouped_opcodes",
    qualname: "SequenceMatcher.get_grouped_opcodes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::n, p::Kind::Normal)],
};
pub fn SequenceMatcher_ratio_124(mut self_: Val) -> R {
    let mut matches = Val::Unbound;
    matches = p::builtins::sum(
        p::owned({
            let mut v125_: Vec<Val> = vec![];
            let mut it126_ = p::iter(&p::call_method(&self_, S::get_matching_blocks, Args::default())?)?;
            while let Some(t127_) = it126_.next()? {
                let mut triple = Val::Unbound;
                triple = t127_;
                v125_.push(p::at(&triple, (-1i64))?);
            }
            v125_
        }),
        Val::Int(0),
    )?;
    return Ok(_calculate_ratio(
        matches.clone(),
        p::add(p::len(&p::attr(&self_, S::a)?)?, p::len(&p::attr(&self_, S::b)?)?)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_ratio_124__v(a: &mut [Val]) -> R {
    SequenceMatcher_ratio_124(std::mem::take(&mut a[0]))
}
static SequenceMatcher_ratio_124__D: p::FnDef = p::FnDef {
    name: "ratio",
    qualname: "SequenceMatcher.ratio",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SequenceMatcher_quick_ratio_128(mut self_: Val) -> R {
    let mut fullbcount = Val::Unbound;
    let mut elt = Val::Unbound;
    let mut avail = Val::Unbound;
    let mut availhas = Val::Unbound;
    let mut matches = Val::Unbound;
    let mut numb = Val::Unbound;
    if p::attr(&self_, S::fullbcount)?.is_none() {
        let t129_ = Val::dict(Default::default());
        p::set_attr(&self_, S::fullbcount, t129_.clone())?;
        fullbcount = t129_;
        let mut it130_ = p::iter(&p::attr(&self_, S::b)?)?;
        'l132_: while let Some(t131_) = it130_.next()? {
            elt = t131_;
            let t133_ = p::add(&p::call_method(&fullbcount, S::get, Args::from([elt.clone(), Val::Int(0i64)]))?, 1i64)?;
            p::setitem(&fullbcount, &elt, t133_)?;
        }
    }
    fullbcount = p::attr(&self_, S::fullbcount)?;
    avail = Val::dict(Default::default());
    let t134_ = p::attr(&avail, S::__contains__)?;
    let t135_ = Val::Int(0i64);
    availhas = t134_;
    matches = t135_;
    let mut it136_ = p::iter(&p::attr(&self_, S::a)?)?;
    'l138_: while let Some(t137_) = it136_.next()? {
        elt = t137_;
        if p::truthy(&p::call(&availhas, Args::from([elt.clone()]))?)? {
            numb = p::getitem(&avail, &elt)?;
        } else {
            numb = p::call_method(&fullbcount, S::get, Args::from([elt.clone(), Val::Int(0i64)]))?;
        }
        let t139_ = p::sub(&numb, 1i64)?;
        p::setitem(&avail, &elt, t139_)?;
        if p::gt(&numb, 0i64)? {
            matches = p::add(&matches, 1i64)?;
        }
    }
    return Ok(_calculate_ratio(
        matches.clone(),
        p::add(p::len(&p::attr(&self_, S::a)?)?, p::len(&p::attr(&self_, S::b)?)?)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_quick_ratio_128__v(a: &mut [Val]) -> R {
    SequenceMatcher_quick_ratio_128(std::mem::take(&mut a[0]))
}
static SequenceMatcher_quick_ratio_128__D: p::FnDef = p::FnDef {
    name: "quick_ratio",
    qualname: "SequenceMatcher.quick_ratio",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SequenceMatcher_real_quick_ratio_140(mut self_: Val) -> R {
    let mut la = Val::Unbound;
    let mut lb = Val::Unbound;
    let t141_ = Val::Int(p::len(&p::attr(&self_, S::a)?)?);
    let t142_ = Val::Int(p::len(&p::attr(&self_, S::b)?)?);
    la = t141_;
    lb = t142_;
    return Ok(_calculate_ratio(p::builtins::min2(la.clone(), lb.clone())?, p::add(&la, &lb)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SequenceMatcher_real_quick_ratio_140__v(a: &mut [Val]) -> R {
    SequenceMatcher_real_quick_ratio_140(std::mem::take(&mut a[0]))
}
static SequenceMatcher_real_quick_ratio_140__D: p::FnDef = p::FnDef {
    name: "real_quick_ratio",
    qualname: "SequenceMatcher.real_quick_ratio",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn get_close_matches(mut word: Val, mut possibilities: Val, mut n: Val, mut cutoff: Val) -> R {
    let mut result = Val::Unbound;
    let mut s = Val::Unbound;
    let mut x = Val::Unbound;
    if !p::gt(&n, 0i64)? {
        {
            let e =
                p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(21), &Val::tuple([n.clone()]))?]))?);
            return Err(e);
        }
    }
    if !({
        let t143_ = 0.0f64;
        let t144_ = cutoff.clone();
        if !p::le(t143_, &t144_)? { false } else { p::le(&t144_, 1.0f64)? }
    }) {
        {
            let e = p::raised(p::construct(
                T::ValueError,
                Args::from([p::modulo(&__k(22), &Val::tuple([cutoff.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    result = Val::list(vec![]);
    s = p::call(&__g(2)?, Args::default())?;
    p::call_method(&s, S::set_seq2, Args::from([word.clone()]))?;
    let mut it145_ = p::iter(&possibilities)?;
    'l147_: while let Some(t146_) = it145_.next()? {
        x = t146_;
        p::call_method(&s, S::set_seq1, Args::from([x.clone()]))?;
        if (p::ge(&p::call_method(&s, S::real_quick_ratio, Args::default())?, &cutoff)?
            && p::ge(&p::call_method(&s, S::quick_ratio, Args::default())?, &cutoff)?
            && p::ge(&p::call_method(&s, S::ratio, Args::default())?, &cutoff)?)
        {
            p::call_method(
                &result,
                S::append,
                Args::from([Val::tuple([p::call_method(&s, S::ratio, Args::default())?, x.clone()])]),
            )?;
        }
    }
    result = p::math::heapq::nlargest(Args::from([n.clone(), result.clone()]))?;
    return Ok({
        let mut v148_: Vec<Val> = vec![];
        let mut it149_ = p::iter(&result)?;
        while let Some(t150_) = it149_.next()? {
            let mut score = Val::Unbound;
            let mut x = Val::Unbound;
            let [t151_, t152_] = p::unpack::<2>(&t150_)?;
            score = t151_;
            x = t152_;
            v148_.push(x.clone());
        }
        Val::list(v148_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_close_matches__v(a: &mut [Val]) -> R {
    get_close_matches(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static get_close_matches__D: p::FnDef = p::FnDef {
    name: "get_close_matches",
    qualname: "get_close_matches",
    module: __NAME,
    params: &[
        (S::word, p::Kind::Normal),
        (S::possibilities, p::Kind::Normal),
        (S::n, p::Kind::Normal),
        (S::cutoff, p::Kind::Normal),
    ],
};
pub fn get_close_matches__f() -> Val {
    p::cached(&__G, 11, || {
        p::Func::plain(
            &get_close_matches__D,
            get_close_matches__v,
            vec![Val::Unbound, Val::Unbound, Val::Int(3i64), Val::Float(0.6f64)],
        )
    })
}
pub fn _keep_original_ws(mut s: Val, mut tag_s: Val) -> R {
    return Ok(p::call_method(
        &__k(13),
        S::join,
        Args::from([Val::list({
            let mut v153_: Vec<Val> = vec![];
            let mut it154_ = p::builtins::zip(Args::from([s.clone(), tag_s.clone()]))?;
            while let Some(t155_) = it154_.next()? {
                let mut c = Val::Unbound;
                let mut tag_c = Val::Unbound;
                let [t156_, t157_] = p::unpack::<2>(&t155_)?;
                c = t156_;
                tag_c = t157_;
                v153_.push(
                    (if (p::eq_str(&tag_c, " ")? && p::truthy(&p::call_method(&c, S::isspace, Args::default())?)?) {
                        c.clone()
                    } else {
                        tag_c.clone()
                    }),
                );
            }
            v153_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _keep_original_ws__v(a: &mut [Val]) -> R {
    _keep_original_ws(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _keep_original_ws__D: p::FnDef = p::FnDef {
    name: "_keep_original_ws",
    qualname: "_keep_original_ws",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::tag_s, p::Kind::Normal)],
};
pub fn _keep_original_ws__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&_keep_original_ws__D, _keep_original_ws__v, vec![]))
}
pub fn Differ___init___158(mut self_: Val, mut linejunk: Val, mut charjunk: Val) -> R {
    let t159_ = linejunk.clone();
    p::set_attr(&self_, S::linejunk, t159_)?;
    let t160_ = charjunk.clone();
    p::set_attr(&self_, S::charjunk, t160_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Differ___init___158__v(a: &mut [Val]) -> R {
    Differ___init___158(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Differ___init___158__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Differ.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::linejunk, p::Kind::Normal), (S::charjunk, p::Kind::Normal)],
};
pub fn Differ_compare_161(mut self_: Val, mut a: Val, mut b: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut cruncher = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut alo = Val::Unbound;
        let mut ahi = Val::Unbound;
        let mut blo = Val::Unbound;
        let mut bhi = Val::Unbound;
        let mut g = Val::Unbound;
        cruncher = p::call(&__g(2)?, Args::from([p::attr(&self_, S::linejunk)?, a.clone(), b.clone()]))?;
        let mut it162_ = p::iter(&p::call_method(&cruncher, S::get_opcodes, Args::default())?)?;
        'l164_: while let Some(t163_) = it162_.next()? {
            let [t165_, t166_, t167_, t168_, t169_] = p::unpack::<5>(&t163_)?;
            tag = t165_;
            alo = t166_;
            ahi = t167_;
            blo = t168_;
            bhi = t169_;
            if p::eq_str(&tag, "replace")? {
                g = p::call_method(
                    &self_,
                    S::_fancy_replace,
                    Args::from([a.clone(), alo.clone(), ahi.clone(), b.clone(), blo.clone(), bhi.clone()]),
                )?;
            } else {
                if p::eq_str(&tag, "delete")? {
                    g = p::call_method(&self_, S::_dump, Args::from([__k(23), a.clone(), alo.clone(), ahi.clone()]))?;
                } else {
                    if p::eq_str(&tag, "insert")? {
                        g = p::call_method(
                            &self_,
                            S::_dump,
                            Args::from([__k(24), b.clone(), blo.clone(), bhi.clone()]),
                        )?;
                    } else {
                        if p::eq_str(&tag, "equal")? {
                            g = p::call_method(
                                &self_,
                                S::_dump,
                                Args::from([__k(25), a.clone(), alo.clone(), ahi.clone()]),
                            )?;
                        } else {
                            {
                                let e = p::raised(p::construct(
                                    T::ValueError,
                                    Args::from([p::modulo(&__k(26), &Val::tuple([tag.clone()]))?]),
                                )?);
                                return Err(e);
                            }
                        }
                    }
                }
            }
            y__.from(&g).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ_compare_161__v(a: &mut [Val]) -> R {
    Differ_compare_161(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Differ_compare_161__D: p::FnDef = p::FnDef {
    name: "compare",
    qualname: "Differ.compare",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::a, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn Differ__dump_170(mut self_: Val, mut tag: Val, mut x: Val, mut lo: Val, mut hi: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut i = Val::Unbound;
        let mut it171_ = p::range_iter(&[lo.clone(), hi.clone()])?;
        'l173_: while let Some(t172_) = it171_.next()? {
            i = t172_;
            y__.give(p::modulo(&__k(27), &Val::tuple([tag.clone(), p::getitem(&x, &i)?]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ__dump_170__v(a: &mut [Val]) -> R {
    Differ__dump_170(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Differ__dump_170__D: p::FnDef = p::FnDef {
    name: "_dump",
    qualname: "Differ._dump",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::tag, p::Kind::Normal),
        (S::x, p::Kind::Normal),
        (S::lo, p::Kind::Normal),
        (S::hi, p::Kind::Normal),
    ],
};
pub fn Differ__plain_replace_174(
    mut self_: Val,
    mut a: Val,
    mut alo: Val,
    mut ahi: Val,
    mut b: Val,
    mut blo: Val,
    mut bhi: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut first = Val::Unbound;
        let mut second = Val::Unbound;
        let mut g = Val::Unbound;
        if !(p::lt(&alo, &ahi)? && p::lt(&blo, &bhi)?) {
            return Err(p::exc(T::AssertionError, ""));
        }
        if p::lt(&p::sub(&bhi, &blo)?, &p::sub(&ahi, &alo)?)? {
            first = p::call_method(&self_, S::_dump, Args::from([__k(24), b.clone(), blo.clone(), bhi.clone()]))?;
            second = p::call_method(&self_, S::_dump, Args::from([__k(23), a.clone(), alo.clone(), ahi.clone()]))?;
        } else {
            first = p::call_method(&self_, S::_dump, Args::from([__k(23), a.clone(), alo.clone(), ahi.clone()]))?;
            second = p::call_method(&self_, S::_dump, Args::from([__k(24), b.clone(), blo.clone(), bhi.clone()]))?;
        }
        let mut it175_ = p::iter(&Val::tuple([first.clone(), second.clone()]))?;
        'l177_: while let Some(t176_) = it175_.next()? {
            g = t176_;
            y__.from(&g).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ__plain_replace_174__v(a: &mut [Val]) -> R {
    Differ__plain_replace_174(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static Differ__plain_replace_174__D: p::FnDef = p::FnDef {
    name: "_plain_replace",
    qualname: "Differ._plain_replace",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::alo, p::Kind::Normal),
        (S::ahi, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::blo, p::Kind::Normal),
        (S::bhi, p::Kind::Normal),
    ],
};
pub fn Differ__fancy_replace_178(
    mut self_: Val,
    mut a: Val,
    mut alo: Val,
    mut ahi: Val,
    mut b: Val,
    mut blo: Val,
    mut bhi: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut best_ratio = Val::Unbound;
        let mut cutoff = Val::Unbound;
        let mut cruncher = Val::Unbound;
        let mut eqi = Val::Unbound;
        let mut eqj = Val::Unbound;
        let mut j = Val::Unbound;
        let mut bj = Val::Unbound;
        let mut i = Val::Unbound;
        let mut ai = Val::Unbound;
        let mut best_i = Val::Unbound;
        let mut best_j = Val::Unbound;
        let mut aelt = Val::Unbound;
        let mut belt = Val::Unbound;
        let mut atags = Val::Unbound;
        let mut btags = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut ai1 = Val::Unbound;
        let mut ai2 = Val::Unbound;
        let mut bj1 = Val::Unbound;
        let mut bj2 = Val::Unbound;
        let mut la = Val::Unbound;
        let mut lb = Val::Unbound;
        let t179_ = Val::Float(0.74f64);
        let t180_ = Val::Float(0.75f64);
        best_ratio = t179_;
        cutoff = t180_;
        cruncher = p::call(&__g(2)?, Args::from([p::attr(&self_, S::charjunk)?]))?;
        let t181_ = Val::None;
        let t182_ = Val::None;
        eqi = t181_;
        eqj = t182_;
        let mut it183_ = p::range_iter(&[blo.clone(), bhi.clone()])?;
        'l185_: while let Some(t184_) = it183_.next()? {
            j = t184_;
            bj = p::getitem(&b, &j)?;
            p::call_method(&cruncher, S::set_seq2, Args::from([bj.clone()]))?;
            let mut it186_ = p::range_iter(&[alo.clone(), ahi.clone()])?;
            'l188_: while let Some(t187_) = it186_.next()? {
                i = t187_;
                ai = p::getitem(&a, &i)?;
                if p::eq(&ai, &bj)? {
                    if eqi.is_none() {
                        let t189_ = i.clone();
                        let t190_ = j.clone();
                        eqi = t189_;
                        eqj = t190_;
                    }
                    continue 'l188_;
                }
                p::call_method(&cruncher, S::set_seq1, Args::from([ai.clone()]))?;
                if (p::gt(&p::call_method(&cruncher, S::real_quick_ratio, Args::default())?, &best_ratio)?
                    && p::gt(&p::call_method(&cruncher, S::quick_ratio, Args::default())?, &best_ratio)?
                    && p::gt(&p::call_method(&cruncher, S::ratio, Args::default())?, &best_ratio)?)
                {
                    let t191_ = p::call_method(&cruncher, S::ratio, Args::default())?;
                    let t192_ = i.clone();
                    let t193_ = j.clone();
                    best_ratio = t191_;
                    best_i = t192_;
                    best_j = t193_;
                }
            }
        }
        if p::lt(&best_ratio, &cutoff)? {
            if eqi.is_none() {
                y__.from(&p::call_method(
                    &self_,
                    S::_plain_replace,
                    Args::from([a.clone(), alo.clone(), ahi.clone(), b.clone(), blo.clone(), bhi.clone()]),
                )?)
                .await?;
                return Ok(Val::None);
            }
            let t194_ = eqi.clone();
            let t195_ = eqj.clone();
            let t196_ = Val::Float(1.0f64);
            best_i = t194_;
            best_j = t195_;
            best_ratio = t196_;
        } else {
            eqi = Val::None;
        }
        y__.from(&p::call_method(
            &self_,
            S::_fancy_helper,
            Args::from([
                a.clone(),
                alo.clone(),
                (*p::bound(&best_i, "best_i")?).clone(),
                b.clone(),
                blo.clone(),
                (*p::bound(&best_j, "best_j")?).clone(),
            ]),
        )?)
        .await?;
        let t197_ = p::getitem(&a, &(*p::bound(&best_i, "best_i")?))?;
        let t198_ = p::getitem(&b, &(*p::bound(&best_j, "best_j")?))?;
        aelt = t197_;
        belt = t198_;
        if eqi.is_none() {
            let t199_ = __k(13);
            atags = t199_.clone();
            btags = t199_;
            p::call_method(&cruncher, S::set_seqs, Args::from([aelt.clone(), belt.clone()]))?;
            let mut it200_ = p::iter(&p::call_method(&cruncher, S::get_opcodes, Args::default())?)?;
            'l202_: while let Some(t201_) = it200_.next()? {
                let [t203_, t204_, t205_, t206_, t207_] = p::unpack::<5>(&t201_)?;
                tag = t203_;
                ai1 = t204_;
                ai2 = t205_;
                bj1 = t206_;
                bj2 = t207_;
                let t208_ = p::sub(&ai2, &ai1)?;
                let t209_ = p::sub(&bj2, &bj1)?;
                la = t208_;
                lb = t209_;
                if p::eq_str(&tag, "replace")? {
                    p::augment(p::Op::Add, p::mul(&__k(28), &la)?, &mut atags)?;
                    p::augment(p::Op::Add, p::mul(&__k(28), &lb)?, &mut btags)?;
                } else {
                    if p::eq_str(&tag, "delete")? {
                        p::augment(p::Op::Add, p::mul(&__k(23), &la)?, &mut atags)?;
                    } else {
                        if p::eq_str(&tag, "insert")? {
                            p::augment(p::Op::Add, p::mul(&__k(24), &lb)?, &mut btags)?;
                        } else {
                            if p::eq_str(&tag, "equal")? {
                                p::augment(p::Op::Add, p::mul(&__k(25), &la)?, &mut atags)?;
                                p::augment(p::Op::Add, p::mul(&__k(25), &lb)?, &mut btags)?;
                            } else {
                                {
                                    let e = p::raised(p::construct(
                                        T::ValueError,
                                        Args::from([p::modulo(&__k(26), &Val::tuple([tag.clone()]))?]),
                                    )?);
                                    return Err(e);
                                }
                            }
                        }
                    }
                }
            }
            y__.from(&p::call_method(
                &self_,
                S::_qformat,
                Args::from([aelt.clone(), belt.clone(), atags.clone(), btags.clone()]),
            )?)
            .await?;
        } else {
            y__.give(p::add(&__k(29), &aelt)?).await?;
        }
        y__.from(&p::call_method(
            &self_,
            S::_fancy_helper,
            Args::from([
                a.clone(),
                p::add(&(*p::bound(&best_i, "best_i")?), 1i64)?,
                ahi.clone(),
                b.clone(),
                p::add(&(*p::bound(&best_j, "best_j")?), 1i64)?,
                bhi.clone(),
            ]),
        )?)
        .await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ__fancy_replace_178__v(a: &mut [Val]) -> R {
    Differ__fancy_replace_178(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static Differ__fancy_replace_178__D: p::FnDef = p::FnDef {
    name: "_fancy_replace",
    qualname: "Differ._fancy_replace",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::alo, p::Kind::Normal),
        (S::ahi, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::blo, p::Kind::Normal),
        (S::bhi, p::Kind::Normal),
    ],
};
pub fn Differ__fancy_helper_210(
    mut self_: Val,
    mut a: Val,
    mut alo: Val,
    mut ahi: Val,
    mut b: Val,
    mut blo: Val,
    mut bhi: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut g = Val::Unbound;
        g = Val::list(vec![]);
        if p::lt(&alo, &ahi)? {
            if p::lt(&blo, &bhi)? {
                g = p::call_method(
                    &self_,
                    S::_fancy_replace,
                    Args::from([a.clone(), alo.clone(), ahi.clone(), b.clone(), blo.clone(), bhi.clone()]),
                )?;
            } else {
                g = p::call_method(&self_, S::_dump, Args::from([__k(23), a.clone(), alo.clone(), ahi.clone()]))?;
            }
        } else {
            if p::lt(&blo, &bhi)? {
                g = p::call_method(&self_, S::_dump, Args::from([__k(24), b.clone(), blo.clone(), bhi.clone()]))?;
            }
        }
        y__.from(&g).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ__fancy_helper_210__v(a: &mut [Val]) -> R {
    Differ__fancy_helper_210(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static Differ__fancy_helper_210__D: p::FnDef = p::FnDef {
    name: "_fancy_helper",
    qualname: "Differ._fancy_helper",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::alo, p::Kind::Normal),
        (S::ahi, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::blo, p::Kind::Normal),
        (S::bhi, p::Kind::Normal),
    ],
};
pub fn Differ__qformat_211(mut self_: Val, mut aline: Val, mut bline: Val, mut atags: Val, mut btags: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        atags = p::call_method(&_keep_original_ws(aline.clone(), atags.clone())?, S::rstrip, Args::default())?;
        btags = p::call_method(&_keep_original_ws(bline.clone(), btags.clone())?, S::rstrip, Args::default())?;
        y__.give(p::add(&__k(30), &aline)?).await?;
        if p::truthy(&atags)? {
            y__.give({
                let mut s212_ = String::new();
                s212_.push_str("? ");
                p::piece(&mut s212_, &atags, ' ', "")?;
                s212_.push_str("\n");
                Val::str(s212_)
            })
            .await?;
        }
        y__.give(p::add(&__k(31), &bline)?).await?;
        if p::truthy(&btags)? {
            y__.give({
                let mut s213_ = String::new();
                s213_.push_str("? ");
                p::piece(&mut s213_, &btags, ' ', "")?;
                s213_.push_str("\n");
                Val::str(s213_)
            })
            .await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn Differ__qformat_211__v(a: &mut [Val]) -> R {
    Differ__qformat_211(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Differ__qformat_211__D: p::FnDef = p::FnDef {
    name: "_qformat",
    qualname: "Differ._qformat",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::aline, p::Kind::Normal),
        (S::bline, p::Kind::Normal),
        (S::atags, p::Kind::Normal),
        (S::btags, p::Kind::Normal),
    ],
};
pub fn IS_LINE_JUNK(mut line: Val, mut pat: Val) -> R {
    return Ok(Val::Bool(!p::call(&pat, Args::from([line.clone()]))?.is_none()));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IS_LINE_JUNK__v(a: &mut [Val]) -> R {
    IS_LINE_JUNK(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IS_LINE_JUNK__D: p::FnDef = p::FnDef {
    name: "IS_LINE_JUNK",
    qualname: "IS_LINE_JUNK",
    module: __NAME,
    params: &[(S::line, p::Kind::Normal), (S::pat, p::Kind::Normal)],
};
pub fn IS_LINE_JUNK__f() -> Val {
    p::cached(&__G, 14, || {
        p::Func::plain(&IS_LINE_JUNK__D, IS_LINE_JUNK__v, vec![Val::Unbound, __g(13).unwrap_or_default()])
    })
}
pub fn IS_CHARACTER_JUNK(mut ch: Val, mut ws: Val) -> R {
    return Ok(Val::Bool(p::contains(&ws, &ch)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn IS_CHARACTER_JUNK__v(a: &mut [Val]) -> R {
    IS_CHARACTER_JUNK(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static IS_CHARACTER_JUNK__D: p::FnDef = p::FnDef {
    name: "IS_CHARACTER_JUNK",
    qualname: "IS_CHARACTER_JUNK",
    module: __NAME,
    params: &[(S::ch, p::Kind::Normal), (S::ws, p::Kind::Normal)],
};
pub fn IS_CHARACTER_JUNK__f() -> Val {
    p::cached(&__G, 15, || {
        p::Func::plain(&IS_CHARACTER_JUNK__D, IS_CHARACTER_JUNK__v, vec![Val::Unbound, Val::str(" \t")])
    })
}
pub fn _format_range_unified(mut start: Val, mut stop: Val) -> R {
    let mut beginning = Val::Unbound;
    let mut length = Val::Unbound;
    beginning = p::add(&start, 1i64)?;
    length = p::sub(&stop, &start)?;
    if p::eq(&length, 1i64)? {
        return Ok(p::call_method(&__k(33), S::format, Args::from([beginning.clone()]))?);
    }
    if !p::truthy(&length)? {
        p::augment(p::Op::Sub, Val::Int(1i64), &mut beginning)?;
    }
    return Ok(p::call_method(&__k(34), S::format, Args::from([beginning.clone(), length.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_range_unified__v(a: &mut [Val]) -> R {
    _format_range_unified(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _format_range_unified__D: p::FnDef = p::FnDef {
    name: "_format_range_unified",
    qualname: "_format_range_unified",
    module: __NAME,
    params: &[(S::start, p::Kind::Normal), (S::stop, p::Kind::Normal)],
};
pub fn _format_range_unified__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&_format_range_unified__D, _format_range_unified__v, vec![]))
}
pub fn unified_diff(
    mut a: Val,
    mut b: Val,
    mut fromfile: Val,
    mut tofile: Val,
    mut fromfiledate: Val,
    mut tofiledate: Val,
    mut n: Val,
    mut lineterm: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut started = Val::Unbound;
        let mut group = Val::Unbound;
        let mut fromdate = Val::Unbound;
        let mut todate = Val::Unbound;
        let mut first = Val::Unbound;
        let mut last = Val::Unbound;
        let mut file1_range = Val::Unbound;
        let mut file2_range = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut i1 = Val::Unbound;
        let mut i2 = Val::Unbound;
        let mut j1 = Val::Unbound;
        let mut j2 = Val::Unbound;
        let mut line = Val::Unbound;
        _check_types(
            a.clone(),
            b.clone(),
            Val::tuple(vec![
                fromfile.clone(),
                tofile.clone(),
                fromfiledate.clone(),
                tofiledate.clone(),
                lineterm.clone(),
            ]),
        )?;
        started = Val::Bool(false);
        let mut it214_ = p::iter(&p::call_method(
            &p::call(&__g(2)?, Args::from([Val::None, a.clone(), b.clone()]))?,
            S::get_grouped_opcodes,
            Args::from([n.clone()]),
        )?)?;
        'l216_: while let Some(t215_) = it214_.next()? {
            group = t215_;
            if !p::truthy(&started)? {
                started = Val::Bool(true);
                fromdate = (if p::truthy(&fromfiledate)? {
                    p::call_method(&__k(35), S::format, Args::from([fromfiledate.clone()]))?
                } else {
                    __k(13)
                });
                todate = (if p::truthy(&tofiledate)? {
                    p::call_method(&__k(35), S::format, Args::from([tofiledate.clone()]))?
                } else {
                    __k(13)
                });
                y__.give(p::call_method(
                    &__k(36),
                    S::format,
                    Args::from([fromfile.clone(), fromdate.clone(), lineterm.clone()]),
                )?)
                .await?;
                y__.give(p::call_method(
                    &__k(37),
                    S::format,
                    Args::from([tofile.clone(), todate.clone(), lineterm.clone()]),
                )?)
                .await?;
            }
            let t217_ = p::at(&group, 0i64)?;
            let t218_ = p::at(&group, (-1i64))?;
            first = t217_;
            last = t218_;
            file1_range = _format_range_unified(p::at(&first, 1i64)?, p::at(&last, 2i64)?)?;
            file2_range = _format_range_unified(p::at(&first, 3i64)?, p::at(&last, 4i64)?)?;
            y__.give(p::call_method(
                &__k(38),
                S::format,
                Args::from([file1_range.clone(), file2_range.clone(), lineterm.clone()]),
            )?)
            .await?;
            let mut it219_ = p::iter(&group)?;
            'l221_: while let Some(t220_) = it219_.next()? {
                let [t222_, t223_, t224_, t225_, t226_] = p::unpack::<5>(&t220_)?;
                tag = t222_;
                i1 = t223_;
                i2 = t224_;
                j1 = t225_;
                j2 = t226_;
                if p::eq_str(&tag, "equal")? {
                    let mut it227_ = p::iter(&p::slice(&a, &i1, &i2, &Val::None)?)?;
                    'l229_: while let Some(t228_) = it227_.next()? {
                        line = t228_;
                        y__.give(p::add(&__k(25), &line)?).await?;
                    }
                    continue 'l221_;
                }
                if p::contains(&__k(39), &tag)? {
                    let mut it230_ = p::iter(&p::slice(&a, &i1, &i2, &Val::None)?)?;
                    'l232_: while let Some(t231_) = it230_.next()? {
                        line = t231_;
                        y__.give(p::add(&__k(23), &line)?).await?;
                    }
                }
                if p::contains(&__k(40), &tag)? {
                    let mut it233_ = p::iter(&p::slice(&b, &j1, &j2, &Val::None)?)?;
                    'l235_: while let Some(t234_) = it233_.next()? {
                        line = t234_;
                        y__.give(p::add(&__k(24), &line)?).await?;
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn unified_diff__v(a: &mut [Val]) -> R {
    unified_diff(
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
static unified_diff__D: p::FnDef = p::FnDef {
    name: "unified_diff",
    qualname: "unified_diff",
    module: __NAME,
    params: &[
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::fromfile, p::Kind::Normal),
        (S::tofile, p::Kind::Normal),
        (S::fromfiledate, p::Kind::Normal),
        (S::tofiledate, p::Kind::Normal),
        (S::n, p::Kind::Normal),
        (S::lineterm, p::Kind::Normal),
    ],
};
pub fn unified_diff__f() -> Val {
    p::cached(&__G, 17, || {
        p::Func::plain(
            &unified_diff__D,
            unified_diff__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::str(""),
                Val::str(""),
                Val::str(""),
                Val::str(""),
                Val::Int(3i64),
                Val::str("\n"),
            ],
        )
    })
}
pub fn _format_range_context(mut start: Val, mut stop: Val) -> R {
    let mut beginning = Val::Unbound;
    let mut length = Val::Unbound;
    beginning = p::add(&start, 1i64)?;
    length = p::sub(&stop, &start)?;
    if !p::truthy(&length)? {
        p::augment(p::Op::Sub, Val::Int(1i64), &mut beginning)?;
    }
    if p::le(&length, 1i64)? {
        return Ok(p::call_method(&__k(33), S::format, Args::from([beginning.clone()]))?);
    }
    return Ok(p::call_method(
        &__k(34),
        S::format,
        Args::from([beginning.clone(), p::sub(&p::add(&beginning, &length)?, 1i64)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_range_context__v(a: &mut [Val]) -> R {
    _format_range_context(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _format_range_context__D: p::FnDef = p::FnDef {
    name: "_format_range_context",
    qualname: "_format_range_context",
    module: __NAME,
    params: &[(S::start, p::Kind::Normal), (S::stop, p::Kind::Normal)],
};
pub fn _format_range_context__f() -> Val {
    p::cached(&__G, 18, || p::Func::plain(&_format_range_context__D, _format_range_context__v, vec![]))
}
pub fn context_diff(
    mut a: Val,
    mut b: Val,
    mut fromfile: Val,
    mut tofile: Val,
    mut fromfiledate: Val,
    mut tofiledate: Val,
    mut n: Val,
    mut lineterm: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut prefix = Val::Unbound;
        let mut started = Val::Unbound;
        let mut group = Val::Unbound;
        let mut fromdate = Val::Unbound;
        let mut todate = Val::Unbound;
        let mut first = Val::Unbound;
        let mut last = Val::Unbound;
        let mut file1_range = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut i1 = Val::Unbound;
        let mut i2 = Val::Unbound;
        let mut __ = Val::Unbound;
        let mut line = Val::Unbound;
        let mut file2_range = Val::Unbound;
        let mut j1 = Val::Unbound;
        let mut j2 = Val::Unbound;
        _check_types(
            a.clone(),
            b.clone(),
            Val::tuple(vec![
                fromfile.clone(),
                tofile.clone(),
                fromfiledate.clone(),
                tofiledate.clone(),
                lineterm.clone(),
            ]),
        )?;
        prefix = p::construct(
            T::Dict,
            Args::default()
                .with(S::insert, __k(31))
                .with(S::delete, __k(30))
                .with(S::replace, __k(41))
                .with(S::equal, __k(29)),
        )?;
        started = Val::Bool(false);
        let mut it236_ = p::iter(&p::call_method(
            &p::call(&__g(2)?, Args::from([Val::None, a.clone(), b.clone()]))?,
            S::get_grouped_opcodes,
            Args::from([n.clone()]),
        )?)?;
        'l238_: while let Some(t237_) = it236_.next()? {
            group = t237_;
            if !p::truthy(&started)? {
                started = Val::Bool(true);
                fromdate = (if p::truthy(&fromfiledate)? {
                    p::call_method(&__k(35), S::format, Args::from([fromfiledate.clone()]))?
                } else {
                    __k(13)
                });
                todate = (if p::truthy(&tofiledate)? {
                    p::call_method(&__k(35), S::format, Args::from([tofiledate.clone()]))?
                } else {
                    __k(13)
                });
                y__.give(p::call_method(
                    &__k(42),
                    S::format,
                    Args::from([fromfile.clone(), fromdate.clone(), lineterm.clone()]),
                )?)
                .await?;
                y__.give(p::call_method(
                    &__k(36),
                    S::format,
                    Args::from([tofile.clone(), todate.clone(), lineterm.clone()]),
                )?)
                .await?;
            }
            let t239_ = p::at(&group, 0i64)?;
            let t240_ = p::at(&group, (-1i64))?;
            first = t239_;
            last = t240_;
            y__.give(p::add(&__k(43), &lineterm)?).await?;
            file1_range = _format_range_context(p::at(&first, 1i64)?, p::at(&last, 2i64)?)?;
            y__.give(p::call_method(&__k(44), S::format, Args::from([file1_range.clone(), lineterm.clone()]))?).await?;
            if 'any242_: {
                let mut it243_ = p::iter(&group)?;
                while let Some(t244_) = it243_.next()? {
                    let mut tag = Val::Unbound;
                    let mut __ = Val::Unbound;
                    let [t245_, t246_, t247_, t248_, t249_] = p::unpack::<5>(&t244_)?;
                    tag = t245_;
                    __ = t246_;
                    __ = t247_;
                    __ = t248_;
                    __ = t249_;
                    if p::contains(&__k(39), &tag)? {
                        break 'any242_ true;
                    }
                }
                false
            } {
                let mut it250_ = p::iter(&group)?;
                'l252_: while let Some(t251_) = it250_.next()? {
                    let [t253_, t254_, t255_, t256_, t257_] = p::unpack::<5>(&t251_)?;
                    tag = t253_;
                    i1 = t254_;
                    i2 = t255_;
                    __ = t256_;
                    __ = t257_;
                    if !p::eq_str(&tag, "insert")? {
                        let mut it258_ = p::iter(&p::slice(&a, &i1, &i2, &Val::None)?)?;
                        'l260_: while let Some(t259_) = it258_.next()? {
                            line = t259_;
                            y__.give(p::add(&p::getitem(&prefix, &tag)?, &line)?).await?;
                        }
                    }
                }
            }
            file2_range = _format_range_context(p::at(&first, 3i64)?, p::at(&last, 4i64)?)?;
            y__.give(p::call_method(&__k(45), S::format, Args::from([file2_range.clone(), lineterm.clone()]))?).await?;
            if 'any262_: {
                let mut it263_ = p::iter(&group)?;
                while let Some(t264_) = it263_.next()? {
                    let mut tag = Val::Unbound;
                    let mut __ = Val::Unbound;
                    let [t265_, t266_, t267_, t268_, t269_] = p::unpack::<5>(&t264_)?;
                    tag = t265_;
                    __ = t266_;
                    __ = t267_;
                    __ = t268_;
                    __ = t269_;
                    if p::contains(&__k(40), &tag)? {
                        break 'any262_ true;
                    }
                }
                false
            } {
                let mut it270_ = p::iter(&group)?;
                'l272_: while let Some(t271_) = it270_.next()? {
                    let [t273_, t274_, t275_, t276_, t277_] = p::unpack::<5>(&t271_)?;
                    tag = t273_;
                    __ = t274_;
                    __ = t275_;
                    j1 = t276_;
                    j2 = t277_;
                    if !p::eq_str(&tag, "delete")? {
                        let mut it278_ = p::iter(&p::slice(&b, &j1, &j2, &Val::None)?)?;
                        'l280_: while let Some(t279_) = it278_.next()? {
                            line = t279_;
                            y__.give(p::add(&p::getitem(&prefix, &tag)?, &line)?).await?;
                        }
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn context_diff__v(a: &mut [Val]) -> R {
    context_diff(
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
static context_diff__D: p::FnDef = p::FnDef {
    name: "context_diff",
    qualname: "context_diff",
    module: __NAME,
    params: &[
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::fromfile, p::Kind::Normal),
        (S::tofile, p::Kind::Normal),
        (S::fromfiledate, p::Kind::Normal),
        (S::tofiledate, p::Kind::Normal),
        (S::n, p::Kind::Normal),
        (S::lineterm, p::Kind::Normal),
    ],
};
pub fn context_diff__f() -> Val {
    p::cached(&__G, 19, || {
        p::Func::plain(
            &context_diff__D,
            context_diff__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::str(""),
                Val::str(""),
                Val::str(""),
                Val::str(""),
                Val::Int(3i64),
                Val::str("\n"),
            ],
        )
    })
}
pub fn _check_types(mut a: Val, mut b: Val, mut args: Val) -> R {
    let mut arg = Val::Unbound;
    if (p::truthy(&a)? && !p::is_a(&p::at(&a, 0i64)?, T::Str)) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(
                    &__k(46),
                    &Val::tuple([p::attr(&Val::Class(p::class_of(&p::at(&a, 0i64)?)), S::__name__)?, p::at(&a, 0i64)?]),
                )?]),
            )?);
            return Err(e);
        }
    }
    if (p::truthy(&b)? && !p::is_a(&p::at(&b, 0i64)?, T::Str)) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(
                    &__k(46),
                    &Val::tuple([p::attr(&Val::Class(p::class_of(&p::at(&b, 0i64)?)), S::__name__)?, p::at(&b, 0i64)?]),
                )?]),
            )?);
            return Err(e);
        }
    }
    let mut it281_ = p::iter(&args)?;
    'l283_: while let Some(t282_) = it281_.next()? {
        arg = t282_;
        if !p::is_a(&arg, T::Str) {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::modulo(&__k(47), &Val::tuple([arg.clone()]))?]),
                )?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_types__v(a: &mut [Val]) -> R {
    _check_types(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _check_types__D: p::FnDef = p::FnDef {
    name: "_check_types",
    qualname: "_check_types",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::b, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn _check_types__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&_check_types__D, _check_types__v, vec![]))
}
pub fn diff_bytes_decode_284(mut s: Val) -> R {
    let mut err = Val::Unbound;
    let mut msg = Val::Unbound;
    let r286_: R<()> = 'try285_: {
        return Ok(p::t!('try285_, p::call_method(&s, S::decode, Args::from([__k(50), __k(51)]))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r286_ {
        Ok(()) => {}
        Err(e287_) => {
            if e287_.is(T::AttributeError) {
                err = e287_.val();
                msg =
                    p::modulo(&__k(52), &Val::tuple([p::attr(&Val::Class(p::class_of(&s)), S::__name__)?, s.clone()]))?;
                {
                    let e = p::raised_from(p::construct(T::TypeError, Args::from([msg.clone()]))?, err.clone())
                        .during(&e287_);
                    return Err(e);
                }
            } else {
                return Err(e287_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn diff_bytes_decode_284__v(a: &mut [Val]) -> R {
    diff_bytes_decode_284(std::mem::take(&mut a[0]))
}
static diff_bytes_decode_284__D: p::FnDef = p::FnDef {
    name: "decode",
    qualname: "diff_bytes.<locals>.decode",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal)],
};
pub fn diff_bytes(
    mut dfunc: Val,
    mut a: Val,
    mut b: Val,
    mut fromfile: Val,
    mut tofile: Val,
    mut fromfiledate: Val,
    mut tofiledate: Val,
    mut n: Val,
    mut lineterm: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut decode = Val::Unbound;
        let mut lines = Val::Unbound;
        let mut line = Val::Unbound;
        decode = p::Func::plain(&diff_bytes_decode_284__D, diff_bytes_decode_284__v, vec![]);
        a = Val::list(p::to_vec(&p::call(&__k(14), Args::from([decode.clone(), a.clone()]))?)?);
        b = Val::list(p::to_vec(&p::call(&__k(14), Args::from([decode.clone(), b.clone()]))?)?);
        fromfile = p::call(&decode, Args::from([fromfile.clone()]))?;
        tofile = p::call(&decode, Args::from([tofile.clone()]))?;
        fromfiledate = p::call(&decode, Args::from([fromfiledate.clone()]))?;
        tofiledate = p::call(&decode, Args::from([tofiledate.clone()]))?;
        lineterm = p::call(&decode, Args::from([lineterm.clone()]))?;
        lines = p::call(
            &dfunc,
            Args::from([
                a.clone(),
                b.clone(),
                fromfile.clone(),
                tofile.clone(),
                fromfiledate.clone(),
                tofiledate.clone(),
                n.clone(),
                lineterm.clone(),
            ]),
        )?;
        let mut it288_ = p::iter(&lines)?;
        'l290_: while let Some(t289_) = it288_.next()? {
            line = t289_;
            y__.give(p::call_method(&line, S::encode, Args::from([__k(50), __k(51)]))?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn diff_bytes__v(a: &mut [Val]) -> R {
    diff_bytes(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
    )
}
static diff_bytes__D: p::FnDef = p::FnDef {
    name: "diff_bytes",
    qualname: "diff_bytes",
    module: __NAME,
    params: &[
        (S::dfunc, p::Kind::Normal),
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::fromfile, p::Kind::Normal),
        (S::tofile, p::Kind::Normal),
        (S::fromfiledate, p::Kind::Normal),
        (S::tofiledate, p::Kind::Normal),
        (S::n, p::Kind::Normal),
        (S::lineterm, p::Kind::Normal),
    ],
};
pub fn diff_bytes__f() -> Val {
    p::cached(&__G, 26, || {
        p::Func::plain(
            &diff_bytes__D,
            diff_bytes__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                __g(21).unwrap_or_default(),
                __g(22).unwrap_or_default(),
                __g(23).unwrap_or_default(),
                __g(24).unwrap_or_default(),
                Val::Int(3i64),
                __g(25).unwrap_or_default(),
            ],
        )
    })
}
pub fn ndiff(mut a: Val, mut b: Val, mut linejunk: Val, mut charjunk: Val) -> R {
    return Ok(p::call_method(
        &p::call(&__g(3)?, Args::from([linejunk.clone(), charjunk.clone()]))?,
        S::compare,
        Args::from([a.clone(), b.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ndiff__v(a: &mut [Val]) -> R {
    ndiff(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static ndiff__D: p::FnDef = p::FnDef {
    name: "ndiff",
    qualname: "ndiff",
    module: __NAME,
    params: &[
        (S::a, p::Kind::Normal),
        (S::b, p::Kind::Normal),
        (S::linejunk, p::Kind::Normal),
        (S::charjunk, p::Kind::Normal),
    ],
};
pub fn ndiff__f() -> Val {
    p::cached(&__G, 28, || {
        p::Func::plain(&ndiff__D, ndiff__v, vec![Val::Unbound, Val::Unbound, Val::None, __g(27).unwrap_or_default()])
    })
}
pub fn _mdiff__make_line_record_sub_info_297(mut match_object: Val, mut sub_info: Val) -> R {
    p::call_method(
        &sub_info,
        S::append,
        Args::from([Val::list(vec![
            p::at(&p::call_method(&match_object, S::group, Args::from([Val::Int(1i64)]))?, 0i64)?,
            p::call_method(&match_object, S::span, Args::default())?,
        ])]),
    )?;
    return Ok(p::call_method(&match_object, S::group, Args::from([Val::Int(1i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _mdiff__make_line_record_sub_info_297__v(a: &mut [Val]) -> R {
    _mdiff__make_line_record_sub_info_297(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _mdiff__make_line_record_sub_info_297__D: p::FnDef = p::FnDef {
    name: "record_sub_info",
    qualname: "_mdiff.<locals>._make_line.<locals>.record_sub_info",
    module: __NAME,
    params: &[(S::match_object, p::Kind::Normal), (S::sub_info, p::Kind::Normal)],
};
static _mdiff__make_line_291__D: p::FnDef = p::FnDef {
    name: "_make_line",
    qualname: "_mdiff.<locals>._make_line",
    module: __NAME,
    params: &[
        (S::lines, p::Kind::Normal),
        (S::format_key, p::Kind::Normal),
        (S::side, p::Kind::Normal),
        (S::num_lines, p::Kind::Normal),
    ],
};
static _mdiff__line_iterator_305__D: p::FnDef =
    p::FnDef { name: "_line_iterator", qualname: "_mdiff.<locals>._line_iterator", module: __NAME, params: &[] };
static _mdiff__line_pair_iterator_323__D: p::FnDef = p::FnDef {
    name: "_line_pair_iterator",
    qualname: "_mdiff.<locals>._line_pair_iterator",
    module: __NAME,
    params: &[],
};
pub fn _mdiff(mut fromlines: Val, mut tolines: Val, mut context: Val, mut linejunk: Val, mut charjunk: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut change_re = Val::Unbound;
        let mut diff_lines_iterator = Val::Unbound;
        let mut _make_line = Val::Unbound;
        let mut _line_iterator = Val::Unbound;
        let mut _line_pair_iterator = Val::Unbound;
        let mut line_pair_iterator = Val::Unbound;
        let mut lines_to_write = Val::Unbound;
        let mut index = Val::Unbound;
        let mut contextLines = Val::Unbound;
        let mut found_diff = Val::Unbound;
        let mut from_line = Val::Unbound;
        let mut to_line = Val::Unbound;
        let mut i = Val::Unbound;
        change_re = p::re::compile(Args::from([__k(53)]))?;
        diff_lines_iterator = ndiff(fromlines.clone(), tolines.clone(), linejunk.clone(), charjunk.clone())?;
        _make_line = {
            let change_re = change_re.clone();
            p::Func::closure(
                &_mdiff__make_line_291__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut change_re = change_re.clone();
                    let mut lines = std::mem::take(&mut a__[0]);
                    let mut format_key = std::mem::take(&mut a__[1]);
                    let mut side = std::mem::take(&mut a__[2]);
                    let mut num_lines = std::mem::take(&mut a__[3]);
                    let mut text = Val::Unbound;
                    let mut markers = Val::Unbound;
                    let mut sub_info = Val::Unbound;
                    let mut record_sub_info = Val::Unbound;
                    let mut key = Val::Unbound;
                    let mut begin = Val::Unbound;
                    let mut end = Val::Unbound;
                    let t292_ = num_lines.clone();
                    let t293_ = side.clone();
                    let t294_ = p::getitem(&t292_, &t293_)?;
                    let t294_ = p::inplace(p::Op::Add, &t294_, 1i64)?;
                    p::setitem(&t292_, &t293_, t294_)?;
                    if format_key.is_none() {
                        return Ok(Val::tuple([
                            p::getitem(&num_lines, &side)?,
                            p::slice(
                                &p::call_method(&lines, S::pop, Args::from([Val::Int(0i64)]))?,
                                &Val::Int(2i64),
                                &Val::None,
                                &Val::None,
                            )?,
                        ]));
                    }
                    if p::eq_str(&format_key, "?")? {
                        let t295_ = p::call_method(&lines, S::pop, Args::from([Val::Int(0i64)]))?;
                        let t296_ = p::call_method(&lines, S::pop, Args::from([Val::Int(0i64)]))?;
                        text = t295_;
                        markers = t296_;
                        sub_info = Val::list(vec![]);
                        record_sub_info = p::Func::plain(
                            &_mdiff__make_line_record_sub_info_297__D,
                            _mdiff__make_line_record_sub_info_297__v,
                            vec![Val::Unbound, sub_info.clone()],
                        );
                        p::call_method(&change_re, S::sub, Args::from([record_sub_info.clone(), markers.clone()]))?;
                        let mut it298_ = p::builtins::reversed(&sub_info)?;
                        'l300_: while let Some(t299_) = it298_.next()? {
                            let [t301_, t302_] = p::unpack::<2>(&t299_)?;
                            key = t301_;
                            let [t303_, t304_] = p::unpack::<2>(&t302_)?;
                            begin = t303_;
                            end = t304_;
                            text = p::add(
                                &p::add(
                                    &p::add(
                                        &p::add(
                                            &p::add(&p::slice(&text, &Val::Int(0i64), &begin, &Val::None)?, &__k(54))?,
                                            &key,
                                        )?,
                                        &p::slice(&text, &begin, &end, &Val::None)?,
                                    )?,
                                    &__k(55),
                                )?,
                                &p::slice(&text, &end, &Val::None, &Val::None)?,
                            )?;
                        }
                        text = p::slice(&text, &Val::Int(2i64), &Val::None, &Val::None)?;
                    } else {
                        text = p::slice(
                            &p::call_method(&lines, S::pop, Args::from([Val::Int(0i64)]))?,
                            &Val::Int(2i64),
                            &Val::None,
                            &Val::None,
                        )?;
                        if !p::truthy(&text)? {
                            text = __k(25);
                        }
                        text = p::add(&p::add(&p::add(&__k(54), &format_key)?, &text)?, &__k(55))?;
                    }
                    return Ok(Val::tuple([p::getitem(&num_lines, &side)?, text.clone()]));
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::list(vec![Val::Int(0i64), Val::Int(0i64)])],
            )
        };
        _line_iterator = {
            let _make_line = _make_line.clone();
            let diff_lines_iterator = diff_lines_iterator.clone();
            p::Func::closure(
                &_mdiff__line_iterator_305__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut _make_line = _make_line.clone();
                    let mut diff_lines_iterator = diff_lines_iterator.clone();
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut lines = Val::Unbound;
                        let mut num_blanks_pending = Val::Unbound;
                        let mut num_blanks_to_yield = Val::Unbound;
                        let mut s = Val::Unbound;
                        let mut from_line = Val::Unbound;
                        let mut to_line = Val::Unbound;
                        lines = Val::list(vec![]);
                        let t306_ = Val::Int(0i64);
                        let t307_ = Val::Int(0i64);
                        num_blanks_pending = t306_;
                        num_blanks_to_yield = t307_;
                        'l308_: loop {
                            'l309_: while p::lt(p::len(&lines)?, 4i64)? {
                                p::call_method(
                                    &lines,
                                    S::append,
                                    Args::from([p::call(
                                        &__k(56),
                                        Args::from([diff_lines_iterator.clone(), __k(57)]),
                                    )?]),
                                )?;
                            }
                            s = p::strs::join("", &{
                                let mut v310_: Vec<Val> = vec![];
                                let mut it311_ = p::iter(&lines)?;
                                while let Some(t312_) = it311_.next()? {
                                    let mut line = Val::Unbound;
                                    line = t312_;
                                    v310_.push(p::at(&line, 0i64)?);
                                }
                                Val::list(v310_)
                            })?;
                            if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(57)]))?)? {
                                num_blanks_to_yield = num_blanks_pending.clone();
                            } else {
                                if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(58)]))?)? {
                                    y__.give(Val::tuple([
                                        p::call(&_make_line, Args::from([lines.clone(), __k(59), Val::Int(0i64)]))?,
                                        p::call(&_make_line, Args::from([lines.clone(), __k(59), Val::Int(1i64)]))?,
                                        Val::Bool(true),
                                    ]))
                                    .await?;
                                    continue 'l308_;
                                } else {
                                    if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(60)]))?)? {
                                        p::augment(p::Op::Sub, Val::Int(1i64), &mut num_blanks_pending)?;
                                        y__.give(Val::tuple([
                                            p::call(&_make_line, Args::from([lines.clone(), __k(23), Val::Int(0i64)]))?,
                                            Val::None,
                                            Val::Bool(true),
                                        ]))
                                        .await?;
                                        continue 'l308_;
                                    } else {
                                        if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(61)]))?)? {
                                            let t313_ = p::call(
                                                &_make_line,
                                                Args::from([lines.clone(), __k(23), Val::Int(0i64)]),
                                            )?;
                                            let t314_ = Val::None;
                                            from_line = t313_;
                                            to_line = t314_;
                                            let t315_ = p::sub(&num_blanks_pending, 1i64)?;
                                            let t316_ = Val::Int(0i64);
                                            num_blanks_to_yield = t315_;
                                            num_blanks_pending = t316_;
                                        } else {
                                            if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(62)]))?)? {
                                                y__.give(Val::tuple([
                                                    p::call(
                                                        &_make_line,
                                                        Args::from([lines.clone(), Val::None, Val::Int(0i64)]),
                                                    )?,
                                                    p::call(
                                                        &_make_line,
                                                        Args::from([lines.clone(), __k(59), Val::Int(1i64)]),
                                                    )?,
                                                    Val::Bool(true),
                                                ]))
                                                .await?;
                                                continue 'l308_;
                                            } else {
                                                if p::truthy(&p::call_method(
                                                    &s,
                                                    S::startswith,
                                                    Args::from([__k(63)]),
                                                )?)? {
                                                    y__.give(Val::tuple([
                                                        p::call(
                                                            &_make_line,
                                                            Args::from([lines.clone(), __k(59), Val::Int(0i64)]),
                                                        )?,
                                                        p::call(
                                                            &_make_line,
                                                            Args::from([lines.clone(), Val::None, Val::Int(1i64)]),
                                                        )?,
                                                        Val::Bool(true),
                                                    ]))
                                                    .await?;
                                                    continue 'l308_;
                                                } else {
                                                    if p::truthy(&p::call_method(
                                                        &s,
                                                        S::startswith,
                                                        Args::from([__k(23)]),
                                                    )?)? {
                                                        p::augment(
                                                            p::Op::Sub,
                                                            Val::Int(1i64),
                                                            &mut num_blanks_pending,
                                                        )?;
                                                        y__.give(Val::tuple([
                                                            p::call(
                                                                &_make_line,
                                                                Args::from([lines.clone(), __k(23), Val::Int(0i64)]),
                                                            )?,
                                                            Val::None,
                                                            Val::Bool(true),
                                                        ]))
                                                        .await?;
                                                        continue 'l308_;
                                                    } else {
                                                        if p::truthy(&p::call_method(
                                                            &s,
                                                            S::startswith,
                                                            Args::from([__k(64)]),
                                                        )?)? {
                                                            p::augment(
                                                                p::Op::Add,
                                                                Val::Int(1i64),
                                                                &mut num_blanks_pending,
                                                            )?;
                                                            y__.give(Val::tuple([
                                                                Val::None,
                                                                p::call(
                                                                    &_make_line,
                                                                    Args::from([
                                                                        lines.clone(),
                                                                        __k(24),
                                                                        Val::Int(1i64),
                                                                    ]),
                                                                )?,
                                                                Val::Bool(true),
                                                            ]))
                                                            .await?;
                                                            continue 'l308_;
                                                        } else {
                                                            if p::truthy(&p::call_method(
                                                                &s,
                                                                S::startswith,
                                                                Args::from([__k(65)]),
                                                            )?)? {
                                                                let t317_ = Val::None;
                                                                let t318_ = p::call(
                                                                    &_make_line,
                                                                    Args::from([
                                                                        lines.clone(),
                                                                        __k(24),
                                                                        Val::Int(1i64),
                                                                    ]),
                                                                )?;
                                                                from_line = t317_;
                                                                to_line = t318_;
                                                                let t319_ = p::add(&num_blanks_pending, 1i64)?;
                                                                let t320_ = Val::Int(0i64);
                                                                num_blanks_to_yield = t319_;
                                                                num_blanks_pending = t320_;
                                                            } else {
                                                                if p::truthy(&p::call_method(
                                                                    &s,
                                                                    S::startswith,
                                                                    Args::from([__k(24)]),
                                                                )?)? {
                                                                    p::augment(
                                                                        p::Op::Add,
                                                                        Val::Int(1i64),
                                                                        &mut num_blanks_pending,
                                                                    )?;
                                                                    y__.give(Val::tuple([
                                                                        Val::None,
                                                                        p::call(
                                                                            &_make_line,
                                                                            Args::from([
                                                                                lines.clone(),
                                                                                __k(24),
                                                                                Val::Int(1i64),
                                                                            ]),
                                                                        )?,
                                                                        Val::Bool(true),
                                                                    ]))
                                                                    .await?;
                                                                    continue 'l308_;
                                                                } else {
                                                                    if p::truthy(&p::call_method(
                                                                        &s,
                                                                        S::startswith,
                                                                        Args::from([__k(25)]),
                                                                    )?)? {
                                                                        y__.give(Val::tuple([
                                                                            p::call(
                                                                                &_make_line,
                                                                                Args::from([
                                                                                    p::slice(
                                                                                        &lines,
                                                                                        &Val::None,
                                                                                        &Val::None,
                                                                                        &Val::None,
                                                                                    )?,
                                                                                    Val::None,
                                                                                    Val::Int(0i64),
                                                                                ]),
                                                                            )?,
                                                                            p::call(
                                                                                &_make_line,
                                                                                Args::from([
                                                                                    lines.clone(),
                                                                                    Val::None,
                                                                                    Val::Int(1i64),
                                                                                ]),
                                                                            )?,
                                                                            Val::Bool(false),
                                                                        ]))
                                                                        .await?;
                                                                        continue 'l308_;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'l321_: while p::lt(&num_blanks_to_yield, 0i64)? {
                                p::augment(p::Op::Add, Val::Int(1i64), &mut num_blanks_to_yield)?;
                                y__.give(__k(66)).await?;
                            }
                            'l322_: while p::gt(&num_blanks_to_yield, 0i64)? {
                                p::augment(p::Op::Sub, Val::Int(1i64), &mut num_blanks_to_yield)?;
                                y__.give(__k(67)).await?;
                            }
                            if p::truthy(&p::call_method(&s, S::startswith, Args::from([__k(57)]))?)? {
                                return Ok(Val::None);
                            } else {
                                y__.give(Val::tuple([
                                    (*p::bound(&from_line, "from_line")?).clone(),
                                    (*p::bound(&to_line, "to_line")?).clone(),
                                    Val::Bool(true),
                                ]))
                                .await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        _line_pair_iterator = {
            let _line_iterator = _line_iterator.clone();
            p::Func::closure(
                &_mdiff__line_pair_iterator_323__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut _line_iterator = _line_iterator.clone();
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut line_iterator = Val::Unbound;
                        let mut fromlines = Val::Unbound;
                        let mut tolines = Val::Unbound;
                        let mut from_line = Val::Unbound;
                        let mut to_line = Val::Unbound;
                        let mut found_diff = Val::Unbound;
                        let mut fromDiff = Val::Unbound;
                        let mut to_diff = Val::Unbound;
                        line_iterator = p::call(&_line_iterator, Args::default())?;
                        let t324_ = Val::list(vec![]);
                        let t325_ = Val::list(vec![]);
                        fromlines = t324_;
                        tolines = t325_;
                        'l326_: loop {
                            'l327_: while (p::eq(p::len(&fromlines)?, 0i64)? || p::eq(p::len(&tolines)?, 0i64)?) {
                                let r329_: R<()> = 'try328_: {
                                    let t331_ = p::t!('try328_, p::builtins::next(&line_iterator));
                                    let [t332_, t333_, t334_] = p::t!('try328_, p::unpack::<3>(&t331_));
                                    from_line = t332_;
                                    to_line = t333_;
                                    found_diff = t334_;
                                    #[allow(unreachable_code)]
                                    Ok(())
                                };
                                match r329_ {
                                    Ok(()) => {}
                                    Err(e330_) => {
                                        if e330_.is(T::StopIteration) {
                                            return Ok(Val::None);
                                        } else {
                                            return Err(e330_);
                                        }
                                    }
                                }
                                if !from_line.is_none() {
                                    p::call_method(
                                        &fromlines,
                                        S::append,
                                        Args::from([Val::tuple([from_line.clone(), found_diff.clone()])]),
                                    )?;
                                }
                                if !to_line.is_none() {
                                    p::call_method(
                                        &tolines,
                                        S::append,
                                        Args::from([Val::tuple([to_line.clone(), found_diff.clone()])]),
                                    )?;
                                }
                            }
                            let t335_ = p::call_method(&fromlines, S::pop, Args::from([Val::Int(0i64)]))?;
                            let [t336_, t337_] = p::unpack::<2>(&t335_)?;
                            from_line = t336_;
                            fromDiff = t337_;
                            let t338_ = p::call_method(&tolines, S::pop, Args::from([Val::Int(0i64)]))?;
                            let [t339_, t340_] = p::unpack::<2>(&t338_)?;
                            to_line = t339_;
                            to_diff = t340_;
                            y__.give(Val::tuple([from_line.clone(), to_line.clone(), {
                                let t341_ = fromDiff.clone();
                                if !p::truthy(&t341_)? { to_diff.clone() } else { t341_ }
                            }]))
                            .await?;
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        line_pair_iterator = p::call(&_line_pair_iterator, Args::default())?;
        if context.is_none() {
            y__.from(&line_pair_iterator).await?;
        } else {
            p::augment(p::Op::Add, Val::Int(1i64), &mut context)?;
            lines_to_write = Val::Int(0i64);
            'l342_: loop {
                let t343_ = Val::Int(0i64);
                let t344_ = p::mul(&Val::list(vec![Val::None]), &context)?;
                index = t343_;
                contextLines = t344_;
                found_diff = Val::Bool(false);
                'l345_: while p::same(&found_diff, &Val::Bool(false)) {
                    let r347_: R<()> = 'try346_: {
                        let t349_ = p::t!('try346_, p::builtins::next(&line_pair_iterator));
                        let [t350_, t351_, t352_] = p::t!('try346_, p::unpack::<3>(&t349_));
                        from_line = t350_;
                        to_line = t351_;
                        found_diff = t352_;
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r347_ {
                        Ok(()) => {}
                        Err(e348_) => {
                            if e348_.is(T::StopIteration) {
                                return Ok(Val::None);
                            } else {
                                return Err(e348_);
                            }
                        }
                    }
                    i = p::modulo(&index, &context)?;
                    let t353_ = Val::tuple([from_line.clone(), to_line.clone(), found_diff.clone()]);
                    p::setitem(&contextLines, &i, t353_)?;
                    p::augment(p::Op::Add, Val::Int(1i64), &mut index)?;
                }
                if p::gt(&index, &context)? {
                    y__.give(__k(68)).await?;
                    lines_to_write = context.clone();
                } else {
                    lines_to_write = index.clone();
                    index = Val::Int(0i64);
                }
                'l354_: while p::truthy(&lines_to_write)? {
                    i = p::modulo(&index, &context)?;
                    p::augment(p::Op::Add, Val::Int(1i64), &mut index)?;
                    y__.give(p::getitem(&contextLines, &i)?).await?;
                    p::augment(p::Op::Sub, Val::Int(1i64), &mut lines_to_write)?;
                }
                lines_to_write = p::sub(&context, 1i64)?;
                let r356_: R<()> = 'try355_: {
                    'l358_: while p::t!('try355_, p::truthy(&lines_to_write)) {
                        let t359_ = p::t!('try355_, p::builtins::next(&line_pair_iterator));
                        let [t360_, t361_, t362_] = p::t!('try355_, p::unpack::<3>(&t359_));
                        from_line = t360_;
                        to_line = t361_;
                        found_diff = t362_;
                        if p::t!('try355_, p::truthy(&found_diff)) {
                            lines_to_write = p::t!('try355_, p::sub(&context, 1i64));
                        } else {
                            p::t!('try355_, p::augment(p::Op::Sub, Val::Int(1i64), &mut lines_to_write));
                        }
                        p::t!('try355_, y__.give(Val::tuple([from_line.clone(), to_line.clone(), found_diff.clone()])).await);
                    }
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r356_ {
                    Ok(()) => {}
                    Err(e357_) => {
                        if e357_.is(T::StopIteration) {
                            return Ok(Val::None);
                        } else {
                            return Err(e357_);
                        }
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _mdiff__v(a: &mut [Val]) -> R {
    _mdiff(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _mdiff__D: p::FnDef = p::FnDef {
    name: "_mdiff",
    qualname: "_mdiff",
    module: __NAME,
    params: &[
        (S::fromlines, p::Kind::Normal),
        (S::tolines, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::linejunk, p::Kind::Normal),
        (S::charjunk, p::Kind::Normal),
    ],
};
pub fn _mdiff__f() -> Val {
    p::cached(&__G, 30, || {
        p::Func::plain(
            &_mdiff__D,
            _mdiff__v,
            vec![Val::Unbound, Val::Unbound, Val::None, Val::None, __g(29).unwrap_or_default()],
        )
    })
}
pub fn HtmlDiff___init___363(
    mut self_: Val,
    mut tabsize: Val,
    mut wrapcolumn: Val,
    mut linejunk: Val,
    mut charjunk: Val,
) -> R {
    let t364_ = tabsize.clone();
    p::set_attr(&self_, S::_tabsize, t364_)?;
    let t365_ = wrapcolumn.clone();
    p::set_attr(&self_, S::_wrapcolumn, t365_)?;
    let t366_ = linejunk.clone();
    p::set_attr(&self_, S::_linejunk, t366_)?;
    let t367_ = charjunk.clone();
    p::set_attr(&self_, S::_charjunk, t367_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff___init___363__v(a: &mut [Val]) -> R {
    HtmlDiff___init___363(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static HtmlDiff___init___363__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "HtmlDiff.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::tabsize, p::Kind::Normal),
        (S::wrapcolumn, p::Kind::Normal),
        (S::linejunk, p::Kind::Normal),
        (S::charjunk, p::Kind::Normal),
    ],
};
pub fn HtmlDiff_make_file_368(
    mut self_: Val,
    mut fromlines: Val,
    mut tolines: Val,
    mut fromdesc: Val,
    mut todesc: Val,
    mut context: Val,
    mut numlines: Val,
    mut charset: Val,
) -> R {
    return Ok(p::call_method(
        &p::call_method(
            &p::modulo(
                &p::attr(&self_, S::_file_template)?,
                &p::construct(
                    T::Dict,
                    Args::default()
                        .with(S::styles, p::attr(&self_, S::_styles)?)
                        .with(S::legend, p::attr(&self_, S::_legend)?)
                        .with(
                            S::table,
                            p::call_method(
                                &self_,
                                S::make_table,
                                Args::from([fromlines.clone(), tolines.clone(), fromdesc.clone(), todesc.clone()])
                                    .with(S::context, context.clone())
                                    .with(S::numlines, numlines.clone()),
                            )?,
                        )
                        .with(S::charset, charset.clone()),
                )?,
            )?,
            S::encode,
            Args::from([charset.clone(), __k(74)]),
        )?,
        S::decode,
        Args::from([charset.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff_make_file_368__v(a: &mut [Val]) -> R {
    HtmlDiff_make_file_368(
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
static HtmlDiff_make_file_368__D: p::FnDef = p::FnDef {
    name: "make_file",
    qualname: "HtmlDiff.make_file",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fromlines, p::Kind::Normal),
        (S::tolines, p::Kind::Normal),
        (S::fromdesc, p::Kind::Normal),
        (S::todesc, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::numlines, p::Kind::Normal),
        (S::charset, p::Kind::KeywordOnly),
    ],
};
static HtmlDiff__tab_newline_replace_expand_tabs_370__D: p::FnDef = p::FnDef {
    name: "expand_tabs",
    qualname: "HtmlDiff._tab_newline_replace.<locals>.expand_tabs",
    module: __NAME,
    params: &[(S::line, p::Kind::Normal)],
};
pub fn HtmlDiff__tab_newline_replace_369(mut self_: Val, mut fromlines: Val, mut tolines: Val) -> R {
    let mut expand_tabs = Val::Unbound;
    expand_tabs = {
        let self_ = self_.clone();
        p::Func::closure(
            &HtmlDiff__tab_newline_replace_expand_tabs_370__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut self_ = self_.clone();
                let mut line = std::mem::take(&mut a__[0]);
                line = p::call_method(&line, S::replace, Args::from([__k(25), __k(54)]))?;
                line = p::call_method(&line, S::expandtabs, Args::from([p::attr(&self_, S::_tabsize)?]))?;
                line = p::call_method(&line, S::replace, Args::from([__k(25), __k(76)]))?;
                return Ok(p::call_method(
                    &p::call_method(&line, S::replace, Args::from([__k(54), __k(25)]))?,
                    S::rstrip,
                    Args::from([__k(77)]),
                )?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    fromlines = {
        let mut v371_: Vec<Val> = vec![];
        let mut it372_ = p::iter(&fromlines)?;
        while let Some(t373_) = it372_.next()? {
            let mut line = Val::Unbound;
            line = t373_;
            v371_.push(p::call(&expand_tabs, Args::from([line.clone()]))?);
        }
        Val::list(v371_)
    };
    tolines = {
        let mut v374_: Vec<Val> = vec![];
        let mut it375_ = p::iter(&tolines)?;
        while let Some(t376_) = it375_.next()? {
            let mut line = Val::Unbound;
            line = t376_;
            v374_.push(p::call(&expand_tabs, Args::from([line.clone()]))?);
        }
        Val::list(v374_)
    };
    return Ok(Val::tuple([fromlines.clone(), tolines.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__tab_newline_replace_369__v(a: &mut [Val]) -> R {
    HtmlDiff__tab_newline_replace_369(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HtmlDiff__tab_newline_replace_369__D: p::FnDef = p::FnDef {
    name: "_tab_newline_replace",
    qualname: "HtmlDiff._tab_newline_replace",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fromlines, p::Kind::Normal), (S::tolines, p::Kind::Normal)],
};
pub fn HtmlDiff__split_line_377(mut self_: Val, mut data_list: Val, mut line_num: Val, mut text: Val) -> R {
    let mut size = Val::Unbound;
    let mut max = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut mark = Val::Unbound;
    let mut line1 = Val::Unbound;
    let mut line2 = Val::Unbound;
    if !p::truthy(&line_num)? {
        p::call_method(&data_list, S::append, Args::from([Val::tuple([line_num.clone(), text.clone()])]))?;
        return Ok(Val::None);
    }
    size = Val::Int(p::len(&text)?);
    max = p::attr(&self_, S::_wrapcolumn)?;
    if (p::le(&size, &max)?
        || p::le(&p::sub(&size, &p::mul(&p::call_method(&text, S::count, Args::from([__k(54)]))?, 3i64)?)?, &max)?)
    {
        p::call_method(&data_list, S::append, Args::from([Val::tuple([line_num.clone(), text.clone()])]))?;
        return Ok(Val::None);
    }
    i = Val::Int(0i64);
    n = Val::Int(0i64);
    mark = __k(13);
    'l378_: while (p::lt(&n, &max)? && p::lt(&i, &size)?) {
        if p::eq_str(&p::getitem(&text, &i)?, "\u{0}")? {
            p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
            mark = p::getitem(&text, &i)?;
            p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        } else {
            if p::eq_str(&p::getitem(&text, &i)?, "\u{1}")? {
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                mark = __k(13);
            } else {
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut n)?;
            }
        }
    }
    line1 = p::slice(&text, &Val::None, &i, &Val::None)?;
    line2 = p::slice(&text, &i, &Val::None, &Val::None)?;
    if p::truthy(&mark)? {
        line1 = p::add(&line1, &__k(55))?;
        line2 = p::add(&p::add(&__k(54), &mark)?, &line2)?;
    }
    p::call_method(&data_list, S::append, Args::from([Val::tuple([line_num.clone(), line1.clone()])]))?;
    p::call_method(&self_, S::_split_line, Args::from([data_list.clone(), __k(78), line2.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__split_line_377__v(a: &mut [Val]) -> R {
    HtmlDiff__split_line_377(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static HtmlDiff__split_line_377__D: p::FnDef = p::FnDef {
    name: "_split_line",
    qualname: "HtmlDiff._split_line",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::data_list, p::Kind::Normal),
        (S::line_num, p::Kind::Normal),
        (S::text, p::Kind::Normal),
    ],
};
pub fn HtmlDiff__line_wrapper_379(mut self_: Val, mut diffs: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut fromdata = Val::Unbound;
        let mut todata = Val::Unbound;
        let mut flag = Val::Unbound;
        let mut fromline = Val::Unbound;
        let mut fromtext = Val::Unbound;
        let mut toline = Val::Unbound;
        let mut totext = Val::Unbound;
        let mut fromlist = Val::Unbound;
        let mut tolist = Val::Unbound;
        let mut it380_ = p::iter(&diffs)?;
        'l382_: while let Some(t381_) = it380_.next()? {
            let [t383_, t384_, t385_] = p::unpack::<3>(&t381_)?;
            fromdata = t383_;
            todata = t384_;
            flag = t385_;
            if flag.is_none() {
                y__.give(Val::tuple([fromdata.clone(), todata.clone(), flag.clone()])).await?;
                continue 'l382_;
            }
            let t386_ = fromdata.clone();
            let t387_ = todata.clone();
            let [t388_, t389_] = p::unpack::<2>(&t386_)?;
            fromline = t388_;
            fromtext = t389_;
            let [t390_, t391_] = p::unpack::<2>(&t387_)?;
            toline = t390_;
            totext = t391_;
            let t392_ = Val::list(vec![]);
            let t393_ = Val::list(vec![]);
            fromlist = t392_;
            tolist = t393_;
            p::call_method(&self_, S::_split_line, Args::from([fromlist.clone(), fromline.clone(), fromtext.clone()]))?;
            p::call_method(&self_, S::_split_line, Args::from([tolist.clone(), toline.clone(), totext.clone()]))?;
            'l394_: while (p::truthy(&fromlist)? || p::truthy(&tolist)?) {
                if p::truthy(&fromlist)? {
                    fromdata = p::call_method(&fromlist, S::pop, Args::from([Val::Int(0i64)]))?;
                } else {
                    fromdata = __k(79);
                }
                if p::truthy(&tolist)? {
                    todata = p::call_method(&tolist, S::pop, Args::from([Val::Int(0i64)]))?;
                } else {
                    todata = __k(79);
                }
                y__.give(Val::tuple([fromdata.clone(), todata.clone(), flag.clone()])).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn HtmlDiff__line_wrapper_379__v(a: &mut [Val]) -> R {
    HtmlDiff__line_wrapper_379(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HtmlDiff__line_wrapper_379__D: p::FnDef = p::FnDef {
    name: "_line_wrapper",
    qualname: "HtmlDiff._line_wrapper",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::diffs, p::Kind::Normal)],
};
pub fn HtmlDiff__collect_lines_395(mut self_: Val, mut diffs: Val) -> R {
    let mut fromlist = Val::Unbound;
    let mut tolist = Val::Unbound;
    let mut flaglist = Val::Unbound;
    let mut fromdata = Val::Unbound;
    let mut todata = Val::Unbound;
    let mut flag = Val::Unbound;
    let t396_ = Val::list(vec![]);
    let t397_ = Val::list(vec![]);
    let t398_ = Val::list(vec![]);
    fromlist = t396_;
    tolist = t397_;
    flaglist = t398_;
    let mut it399_ = p::iter(&diffs)?;
    'l401_: while let Some(t400_) = it399_.next()? {
        let [t402_, t403_, t404_] = p::unpack::<3>(&t400_)?;
        fromdata = t402_;
        todata = t403_;
        flag = t404_;
        let r406_: R<()> = 'try405_: {
            p::t!('try405_, p::call_method(&fromlist, S::append, Args::from([p::t!('try405_, p::call_method(&self_, S::_format_line, { let mut a408_ = Args::default(); a408_.push(Val::Int(0i64)); a408_.push(flag.clone()); p::t!('try405_, a408_.extend(&fromdata)); a408_ }))])));
            p::t!('try405_, p::call_method(&tolist, S::append, Args::from([p::t!('try405_, p::call_method(&self_, S::_format_line, { let mut a409_ = Args::default(); a409_.push(Val::Int(1i64)); a409_.push(flag.clone()); p::t!('try405_, a409_.extend(&todata)); a409_ }))])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r406_ {
            Ok(()) => {}
            Err(e407_) => {
                if e407_.is(T::TypeError) {
                    p::call_method(&fromlist, S::append, Args::from([Val::None]))?;
                    p::call_method(&tolist, S::append, Args::from([Val::None]))?;
                } else {
                    return Err(e407_);
                }
            }
        }
        p::call_method(&flaglist, S::append, Args::from([flag.clone()]))?;
    }
    return Ok(Val::tuple([fromlist.clone(), tolist.clone(), flaglist.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__collect_lines_395__v(a: &mut [Val]) -> R {
    HtmlDiff__collect_lines_395(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static HtmlDiff__collect_lines_395__D: p::FnDef = p::FnDef {
    name: "_collect_lines",
    qualname: "HtmlDiff._collect_lines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::diffs, p::Kind::Normal)],
};
pub fn HtmlDiff__format_line_410(mut self_: Val, mut side: Val, mut flag: Val, mut linenum: Val, mut text: Val) -> R {
    let mut id = Val::Unbound;
    let r412_: R<()> = 'try411_: {
        linenum = p::t!('try411_, p::modulo(&__k(80), &linenum));
        id = p::t!('try411_, p::modulo(&__k(81), &Val::tuple([p::t!('try411_, p::getitem(&p::t!('try411_, p::attr(&self_, S::_prefix)), &side)), linenum.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r412_ {
        Ok(()) => {}
        Err(e413_) => {
            if e413_.is(T::TypeError) {
                id = __k(13);
            } else {
                return Err(e413_);
            }
        }
    }
    text = p::call_method(
        &p::call_method(
            &p::call_method(&text, S::replace, Args::from([__k(82), __k(83)]))?,
            S::replace,
            Args::from([__k(78), __k(84)]),
        )?,
        S::replace,
        Args::from([__k(85), __k(86)]),
    )?;
    text = p::call_method(
        &p::call_method(&text, S::replace, Args::from([__k(25), __k(87)]))?,
        S::rstrip,
        Args::default(),
    )?;
    return Ok(p::modulo(&__k(88), &Val::tuple([id.clone(), linenum.clone(), text.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__format_line_410__v(a: &mut [Val]) -> R {
    HtmlDiff__format_line_410(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static HtmlDiff__format_line_410__D: p::FnDef = p::FnDef {
    name: "_format_line",
    qualname: "HtmlDiff._format_line",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::side, p::Kind::Normal),
        (S::flag, p::Kind::Normal),
        (S::linenum, p::Kind::Normal),
        (S::text, p::Kind::Normal),
    ],
};
pub fn HtmlDiff__make_prefix_414(mut self_: Val) -> R {
    let mut fromprefix = Val::Unbound;
    let mut toprefix = Val::Unbound;
    fromprefix = p::modulo(&__k(89), &p::attr(&__g(9)?, S::_default_prefix)?)?;
    toprefix = p::modulo(&__k(90), &p::attr(&__g(9)?, S::_default_prefix)?)?;
    let t415_ = __g(9)?;
    let t416_ = p::attr(&t415_, S::_default_prefix)?;
    let t416_ = p::inplace(p::Op::Add, &t416_, 1i64)?;
    p::set_attr(&t415_, S::_default_prefix, t416_)?;
    let t417_ = Val::list(vec![fromprefix.clone(), toprefix.clone()]);
    p::set_attr(&self_, S::_prefix, t417_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__make_prefix_414__v(a: &mut [Val]) -> R {
    HtmlDiff__make_prefix_414(std::mem::take(&mut a[0]))
}
static HtmlDiff__make_prefix_414__D: p::FnDef = p::FnDef {
    name: "_make_prefix",
    qualname: "HtmlDiff._make_prefix",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn HtmlDiff__convert_flags_418(
    mut self_: Val,
    mut fromlist: Val,
    mut tolist: Val,
    mut flaglist: Val,
    mut context: Val,
    mut numlines: Val,
) -> R {
    let mut toprefix = Val::Unbound;
    let mut next_id = Val::Unbound;
    let mut next_href = Val::Unbound;
    let mut num_chg = Val::Unbound;
    let mut in_change = Val::Unbound;
    let mut last = Val::Unbound;
    let mut i = Val::Unbound;
    let mut flag = Val::Unbound;
    toprefix = p::at(&p::attr(&self_, S::_prefix)?, 1i64)?;
    next_id = p::mul(&Val::list(vec![__k(13)]), p::len(&flaglist)?)?;
    next_href = p::mul(&Val::list(vec![__k(13)]), p::len(&flaglist)?)?;
    let t419_ = Val::Int(0i64);
    let t420_ = Val::Bool(false);
    num_chg = t419_;
    in_change = t420_;
    last = Val::Int(0i64);
    let mut it421_ = p::builtins::enumerate(&flaglist, &Val::Unbound)?;
    'l423_: while let Some(t422_) = it421_.next()? {
        let [t424_, t425_] = p::unpack::<2>(&t422_)?;
        i = t424_;
        flag = t425_;
        if p::truthy(&flag)? {
            if !p::truthy(&in_change)? {
                in_change = Val::Bool(true);
                last = i.clone();
                i = p::builtins::max(Args::from([Val::list(vec![Val::Int(0i64), p::sub(&i, &numlines)?])]))?;
                let t426_ = p::modulo(&__k(91), &Val::tuple([toprefix.clone(), num_chg.clone()]))?;
                p::setitem(&next_id, &i, t426_)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut num_chg)?;
                let t427_ = p::modulo(&__k(92), &Val::tuple([toprefix.clone(), num_chg.clone()]))?;
                p::setitem(&next_href, &last, t427_)?;
            }
        } else {
            in_change = Val::Bool(false);
        }
    }
    if !p::truthy(&flaglist)? {
        flaglist = Val::list(vec![Val::Bool(false)]);
        next_id = Val::list(vec![__k(13)]);
        next_href = Val::list(vec![__k(13)]);
        last = Val::Int(0i64);
        if p::truthy(&context)? {
            fromlist = Val::list(vec![__k(93)]);
            tolist = fromlist.clone();
        } else {
            let t428_ = Val::list(vec![__k(94)]);
            fromlist = t428_.clone();
            tolist = t428_;
        }
    }
    if !p::truthy(&p::at(&flaglist, 0i64)?)? {
        let t429_ = p::modulo(&__k(95), &toprefix)?;
        p::setitem(&next_href, &Val::Int(0i64), t429_)?;
    }
    let t430_ = p::modulo(&__k(96), &toprefix)?;
    p::setitem(&next_href, &last, t430_)?;
    return Ok(Val::tuple([fromlist.clone(), tolist.clone(), flaglist.clone(), next_href.clone(), next_id.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff__convert_flags_418__v(a: &mut [Val]) -> R {
    HtmlDiff__convert_flags_418(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static HtmlDiff__convert_flags_418__D: p::FnDef = p::FnDef {
    name: "_convert_flags",
    qualname: "HtmlDiff._convert_flags",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fromlist, p::Kind::Normal),
        (S::tolist, p::Kind::Normal),
        (S::flaglist, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::numlines, p::Kind::Normal),
    ],
};
pub fn HtmlDiff_make_table_431(
    mut self_: Val,
    mut fromlines: Val,
    mut tolines: Val,
    mut fromdesc: Val,
    mut todesc: Val,
    mut context: Val,
    mut numlines: Val,
) -> R {
    let mut context_lines = Val::Unbound;
    let mut diffs = Val::Unbound;
    let mut fromlist = Val::Unbound;
    let mut tolist = Val::Unbound;
    let mut flaglist = Val::Unbound;
    let mut next_href = Val::Unbound;
    let mut next_id = Val::Unbound;
    let mut s = Val::Unbound;
    let mut fmt = Val::Unbound;
    let mut i = Val::Unbound;
    let mut header_row = Val::Unbound;
    let mut table = Val::Unbound;
    p::call_method(&self_, S::_make_prefix, Args::default())?;
    let t432_ = p::call_method(&self_, S::_tab_newline_replace, Args::from([fromlines.clone(), tolines.clone()]))?;
    let [t433_, t434_] = p::unpack::<2>(&t432_)?;
    fromlines = t433_;
    tolines = t434_;
    if p::truthy(&context)? {
        context_lines = numlines.clone();
    } else {
        context_lines = Val::None;
    }
    diffs = _mdiff(
        fromlines.clone(),
        tolines.clone(),
        context_lines.clone(),
        p::attr(&self_, S::_linejunk)?,
        p::attr(&self_, S::_charjunk)?,
    )?;
    if p::truthy(&p::attr(&self_, S::_wrapcolumn)?)? {
        diffs = p::call_method(&self_, S::_line_wrapper, Args::from([diffs.clone()]))?;
    }
    let t435_ = p::call_method(&self_, S::_collect_lines, Args::from([diffs.clone()]))?;
    let [t436_, t437_, t438_] = p::unpack::<3>(&t435_)?;
    fromlist = t436_;
    tolist = t437_;
    flaglist = t438_;
    let t439_ = p::call_method(
        &self_,
        S::_convert_flags,
        Args::from([fromlist.clone(), tolist.clone(), flaglist.clone(), context.clone(), numlines.clone()]),
    )?;
    let [t440_, t441_, t442_, t443_, t444_] = p::unpack::<5>(&t439_)?;
    fromlist = t440_;
    tolist = t441_;
    flaglist = t442_;
    next_href = t443_;
    next_id = t444_;
    s = Val::list(vec![]);
    fmt = p::add(&__k(97), &__k(98))?;
    let mut it445_ = p::range_iter(&[Val::Int(p::len(&flaglist)?)])?;
    'l447_: while let Some(t446_) = it445_.next()? {
        i = t446_;
        if p::getitem(&flaglist, &i)?.is_none() {
            if p::gt(&i, 0i64)? {
                p::call_method(&s, S::append, Args::from([__k(99)]))?;
            }
        } else {
            p::call_method(
                &s,
                S::append,
                Args::from([p::modulo(
                    &fmt,
                    &Val::tuple([
                        p::getitem(&next_id, &i)?,
                        p::getitem(&next_href, &i)?,
                        p::getitem(&fromlist, &i)?,
                        p::getitem(&next_href, &i)?,
                        p::getitem(&tolist, &i)?,
                    ]),
                )?]),
            )?;
        }
    }
    if (p::truthy(&fromdesc)? || p::truthy(&todesc)?) {
        header_row = p::modulo(
            &__k(102),
            &Val::tuple([__k(100), p::modulo(&__k(101), &fromdesc)?, __k(100), p::modulo(&__k(101), &todesc)?]),
        )?;
    } else {
        header_row = __k(13);
    }
    table = p::modulo(
        &p::attr(&self_, S::_table_template)?,
        &p::construct(
            T::Dict,
            Args::default()
                .with(S::data_rows, p::strs::join("", &s)?)
                .with(S::header_row, header_row.clone())
                .with(S::prefix, p::at(&p::attr(&self_, S::_prefix)?, 1i64)?),
        )?,
    )?;
    return Ok(p::call_method(
        &p::call_method(
            &p::call_method(
                &p::call_method(
                    &p::call_method(&table, S::replace, Args::from([__k(103), __k(104)]))?,
                    S::replace,
                    Args::from([__k(105), __k(106)]),
                )?,
                S::replace,
                Args::from([__k(107), __k(108)]),
            )?,
            S::replace,
            Args::from([__k(55), __k(109)]),
        )?,
        S::replace,
        Args::from([__k(76), __k(87)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HtmlDiff_make_table_431__v(a: &mut [Val]) -> R {
    HtmlDiff_make_table_431(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static HtmlDiff_make_table_431__D: p::FnDef = p::FnDef {
    name: "make_table",
    qualname: "HtmlDiff.make_table",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fromlines, p::Kind::Normal),
        (S::tolines, p::Kind::Normal),
        (S::fromdesc, p::Kind::Normal),
        (S::todesc, p::Kind::Normal),
        (S::context, p::Kind::Normal),
        (S::numlines, p::Kind::Normal),
    ],
};
pub fn restore(mut delta: Val, mut which: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut tag = Val::Unbound;
        let mut prefixes = Val::Unbound;
        let mut line = Val::Unbound;
        let r449_: R<()> = 'try448_: {
            tag = p::t!('try448_, p::getitem(&{ let mut d451_ = p::Dict::with_capacity(2); p::t!('try448_, d451_.insert(Val::Int(1i64), __k(30))); p::t!('try448_, d451_.insert(Val::Int(2i64), __k(31))); Val::dict(d451_) }, &p::t!('try448_, p::builtins::to_int(&which))));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r449_ {
            Ok(()) => {}
            Err(e450_) => {
                if e450_.is(T::KeyError) {
                    {
                        let e = p::raised_from(
                            p::construct(T::ValueError, Args::from([p::modulo(&__k(110), &which)?]))?,
                            Val::None,
                        )
                        .during(&e450_);
                        return Err(e);
                    }
                } else {
                    return Err(e450_);
                }
            }
        }
        prefixes = Val::tuple([__k(29), tag.clone()]);
        let mut it452_ = p::iter(&delta)?;
        'l454_: while let Some(t453_) = it452_.next()? {
            line = t453_;
            if p::contains(&prefixes, &p::slice(&line, &Val::None, &Val::Int(2i64), &Val::None)?)? {
                y__.give(p::slice(&line, &Val::Int(2i64), &Val::None, &Val::None)?).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn restore__v(a: &mut [Val]) -> R {
    restore(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static restore__D: p::FnDef = p::FnDef {
    name: "restore",
    qualname: "restore",
    module: __NAME,
    params: &[(S::delta, p::Kind::Normal), (S::which, p::Kind::Normal)],
};
pub fn restore__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&restore__D, restore__v, vec![]))
}
pub fn _test() -> R {
    __init()?;
    return Ok(p::call(&__k(111), Args::from([module()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _test__v(a: &mut [Val]) -> R {
    _test()
}
static _test__D: p::FnDef = p::FnDef { name: "_test", qualname: "_test", module: __NAME, params: &[] };
pub fn _test__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_test__D, _test__v, vec![]))
}
