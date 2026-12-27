//! `checks.library`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.library";
fn __part0() -> R<()> {
    ::pystd::datetime::__init()?;
    ::pystd::difflib::__init()?;
    ::pystd::html::__init()?;
    ::pystd::html::__init()?;
    ::pystd::html::parser::__init()?;
    ::pystd::ipaddress::__init()?;
    ::pystd::pathlib::__init()?;
    ::pystd::posixpath::__init()?;
    ::pystd::textwrap::__init()?;
    ::pystd::urllib::__init()?;
    ::pystd::urllib::parse::__init()?;
    ::pystd::uuid::__init()?;
    ::pystd::decimal::__init()?;
    __set(0, ::pystd::decimal::g__ROUND_HALF_UP()?);
    __set(1, ::pystd::decimal::g__Decimal()?);
    __set(2, ::pystd::decimal::g__InvalidOperation()?);
    ::pystd::fractions::__init()?;
    __set(3, ::pystd::fractions::g__Fraction()?);
    __set(4, {
        let mut s1_ = String::new();
        s1_.push_str("target/check-tmp-");
        p::piece(&mut s1_, &p::os::getpid(Args::default())?, ' ', "")?;
        Val::str(s1_)
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Tags___init___7__D, Tags___init___7__v, vec![]));
        ns.set(S::handle_starttag, p::Func::plain(&Tags_handle_starttag_10__D, Tags_handle_starttag_10__v, vec![]));
        ns.set(
            S::handle_startendtag,
            p::Func::plain(&Tags_handle_startendtag_11__D, Tags_handle_startendtag_11__v, vec![]),
        );
        ns.set(S::handle_endtag, p::Func::plain(&Tags_handle_endtag_12__D, Tags_handle_endtag_12__v, vec![]));
        ns.set(S::handle_data, p::Func::plain(&Tags_handle_data_13__D, Tags_handle_data_13__v, vec![]));
        ns.set(S::handle_entityref, p::Func::plain(&Tags_handle_entityref_14__D, Tags_handle_entityref_14__v, vec![]));
        ns.set(S::handle_charref, p::Func::plain(&Tags_handle_charref_15__D, Tags_handle_charref_15__v, vec![]));
        ns.set(S::handle_comment, p::Func::plain(&Tags_handle_comment_16__D, Tags_handle_comment_16__v, vec![]));
        ns.set(S::handle_decl, p::Func::plain(&Tags_handle_decl_17__D, Tags_handle_decl_17__v, vec![]));
        ns.set(S::handle_pi, p::Func::plain(&Tags_handle_pi_18__D, Tags_handle_pi_18__v, vec![]));
        ns.set(S::unknown_decl, p::Func::plain(&Tags_unknown_decl_19__D, Tags_unknown_decl_19__v, vec![]));
        let made = p::build_class("Tags", "Tags", __NAME, vec![::pystd::html::parser::g__HTMLParser()?], ns)?;
        made
    });
    __set(
        6,
        Val::list(vec![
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
        7,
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
        ]),
    );
    __set(
        8,
        Val::list(vec![
            __k(26),
            __k(37),
            __k(38),
            __k(39),
            __k(40),
            __k(41),
            __k(42),
            __k(43),
            __k(44),
            __k(45),
            __k(46),
            __k(47),
            __k(48),
            __k(49),
            __k(50),
        ]),
    );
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
pub fn g__ROUND_HALF_UP() -> R {
    __g(0)
}
pub fn g__Decimal() -> R {
    __g(1)
}
pub fn g__InvalidOperation() -> R {
    __g(2)
}
pub fn g__Fraction() -> R {
    __g(3)
}
pub fn g__TMP() -> R {
    __g(4)
}
pub fn g__Tags() -> R {
    __g(5)
}
pub fn g__PAGES() -> R {
    __g(6)
}
pub fn g__URLS() -> R {
    __g(7)
}
pub fn g__PATHS() -> R {
    __g(8)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "calendar" => p::time::calendar::module(),
        "datetime" => ::pystd::datetime::module(),
        "difflib" => ::pystd::difflib::module(),
        "hashlib" => p::hashlib::module(),
        "html" => ::pystd::html::module(),
        "ipaddress" => ::pystd::ipaddress::module(),
        "os" => p::os::module(),
        "pathlib" => ::pystd::pathlib::module(),
        "posixpath" => ::pystd::posixpath::module(),
        "struct" => p::structs::module(),
        "textwrap" => ::pystd::textwrap::module(),
        "time" => p::time::module(),
        "urllib" => ::pystd::urllib::module(),
        "uuid" => ::pystd::uuid::module(),
        "zlib" => p::zlib::module(),
        "localcontext" => ::pystd::decimal::localcontext__f(),
        "attempt" => attempt__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(11); static __K: p::Globals = p::Globals::new(207); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("start"),
    || Val::str("both"),
    || Val::str("end"),
    || Val::str("data"),
    || Val::str("entity"),
    || Val::str("char"),
    || Val::str("comment"),
    || Val::str("decl"),
    || Val::str("pi"),
    || Val::str("unknown"),
    || Val::str("<p class=a id='b' c=\"d &amp; e\" f>x &lt; y &copy &#65;&#x42; &nosuch; &amp</p>"),
    || Val::str("<br/><img src=x/>text<!-- c --><!DOCTYPE html><?php x ?>"),
    || Val::str("<a href='x>y'>1 < 2 <3> </a"),
    || Val::str("<script>if (a<b) '</p>'</script><style>x</style>"),
    || Val::str("<![CDATA[x]]><![if x]>"),
    || Val::str("<"),
    || Val::str("a<b c"),
    || Val::str("</>x</p x>"),
    || Val::str("<p/ a=1 b = 2>"),
    || Val::str("<table><tr><td>1<td>2</table>"),
    || Val::str("&#0;&#128;&#xD800;&#1114112;"),
    || Val::str("http://u:p@h.com:80/a/b;c?q=1&r=%20#f"),
    || Val::str("//h/p"),
    || Val::str("a/b?c"),
    || Val::str("?q"),
    || Val::str("#f"),
    || Val::str(""),
    || Val::str("mailto:a@b"),
    || Val::str("HTTP://H/%7e"),
    || Val::str("file:///x y"),
    || Val::str("http://[::1]:8/x"),
    || Val::str("http://h:x/"),
    || Val::str("a:b:c"),
    || Val::str("/a//b/../c/./d"),
    || Val::str("data:text/plain;base64,xx"),
    || Val::str("http://h?x=/#/y"),
    || Val::str("\u{0}http://x\n/y"),
    || Val::str("."),
    || Val::str("/"),
    || Val::str("//"),
    || Val::str("///a"),
    || Val::str("a/b/c.txt"),
    || Val::str("/a/./b/../c/"),
    || Val::str("../x"),
    || Val::str("a//b"),
    || Val::str("~/x"),
    || Val::str(".bashrc"),
    || Val::str("a.tar.gz"),
    || Val::str("a/.b.c"),
    || Val::str("x."),
    || Val::str("/a/b/"),
    || Val::str("<IHB"),
    || Val::str(">hhl"),
    || Val::str("<4sI2x"),
    || Val::str("=qQ"),
    || Val::str("bB?"),
    || Val::str("@bI"),
    || Val::str("<f"),
    || Val::str(">d"),
    || Val::str("3s"),
    || Val::str("5p"),
    || Val::str("<e"),
    || Val::str("<2H3B"),
    || Val::str("!I"),
    || Val::str("n"),
    || Val::str("<x"),
    || p::native_attr(&p::structs::module(), S::calcsize),
    || p::native_attr(&p::structs::module(), S::unpack_from),
    || p::native_attr(&p::structs::module(), S::unpack),
    || Val::tuple([Val::str("<IHB"), Val::tuple([Val::Int(1i64), Val::Int(2i64), Val::Int(3i64)])]),
    || Val::tuple([Val::str("<B"), Val::tuple([Val::Int(256i64)])]),
    || Val::tuple([Val::str("<b"), Val::tuple([Val::Int((-129i64))])]),
    || Val::tuple([Val::str("<H"), Val::tuple([Val::Int((-1i64))])]),
    || Val::tuple([Val::str("<h"), Val::tuple([Val::Int(40000i64)])]),
    || Val::str("<I"),
    || Val::str("<i"),
    || Val::str("<Q"),
    || Val::str("<q"),
    || Val::tuple([Val::str("<f"), Val::tuple([Val::Float(1.1f64)])]),
    || Val::tuple([Val::str(">d"), Val::tuple([Val::Float(0.1f64)])]),
    || Val::str("4s"),
    || Val::bytes(b"ab"),
    || Val::tuple([Val::str("4s"), Val::tuple([Val::str("ab")])]),
    || Val::bytes(b"abcdefgh"),
    || Val::str("c"),
    || Val::bytes(b"x"),
    || Val::bytes(b"xy"),
    || Val::str("?"),
    || Val::tuple([Val::str("<I"), Val::tuple([Val::Float(1.5f64)])]),
    || Val::tuple([Val::str("<I"), Val::tuple([])]),
    || Val::tuple([Val::str("<II"), Val::tuple([Val::Int(1i64)])]),
    || Val::tuple([Val::str("Z"), Val::tuple([Val::Int(1i64)])]),
    || Val::tuple([Val::str("<f"), Val::tuple([Val::str("x")])]),
    || Val::tuple([Val::str("3"), Val::tuple([])]),
    || p::native_attr(&p::structs::module(), S::pack),
    || Val::bytes(b""),
    || Val::bytes(b"line %d of some text %d\x0a"),
    || Val::tuple([Val::Int(15i64), Val::Int((-15i64)), Val::Int(31i64), Val::Int(9i64)]),
    || p::native_attr(&p::zlib::module(), S::DEFLATED),
    || Val::bytes(b"rest"),
    || Val::bytes(b"a"),
    || p::native_attr(&p::zlib::module(), S::decompress),
    || Val::bytes(b"abc"),
    || Val::bytes(b"xyz"),
    || Val::bytes(b"\xff\xff"),
    || Val::bytes(b"b"),
    || Val::str("sha512"),
    || p::native_attr(&p::hashlib::module(), S::sha256),
    || Val::str("x"),
    || Val::tuple([Val::Bool(true), Val::Bool(false)]),
    || Val::str(" "),
    || Val::str("utf-8"),
    || Val::str("replace"),
    || Val::str("a=1&b=2&a=3&c="),
    || Val::str("&"),
    || Val::str("a=%C3%A9&b"),
    || Val::str("a"),
    || Val::str("é b"),
    || Val::str("%E6%B1%89%ff%zz"),
    || Val::str("%41b"),
    || Val::tuple([Val::str("http"), Val::str("h"), Val::str("/p"), Val::str("q"), Val::str("f")]),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::tval(T::Str),
    || Val::str(".x"),
    || Val::str("a/b.txt"),
    || Val::str("*.txt"),
    || Val::str("b"),
    || Val::str("C:\\a\\b.c"),
    || Val::str("/a/b/c"),
    || Val::str("/a/b/d"),
    || Val::str("abc"),
    || Val::str("abd"),
    || Val::str("1.10"),
    || Val::str("-0.005"),
    || Val::str("1E+3"),
    || Val::str("1e-7"),
    || Val::str("NaN"),
    || Val::str("Infinity"),
    || Val::str("123456789.987654321"),
    || Val::str("0"),
    || Val::str("-0"),
    || Val::str("2.5"),
    || Val::str("3.5"),
    || Val::str("InvalidOperation"),
    || p::tval(T::Float),
    || p::tval(T::Int),
    || Val::str("0.01"),
    || Val::str("rounding"),
    || Val::str("1.5"),
    || p::builtins::function(S::format).unwrap_or_default(),
    || Val::str("f"),
    || Val::str(",.2f"),
    || p::builtins::function(S::round).unwrap_or_default(),
    || p::builtins::function(S::hash).unwrap_or_default(),
    || Val::str("1.23456789"),
    || Val::str("3/4"),
    || Val::str("1.25"),
    || Val::str("2024-02-29"),
    || Val::str("2024-02-29T10:11:12"),
    || Val::str("2024-02-29T10:11:12.123456+02:00"),
    || Val::str("20240229T101112Z"),
    || Val::str("2024-W09-4"),
    || Val::str("nope"),
    || Val::str("2023-02-29"),
    || Val::str("2024-01-01 00:00"),
    || Val::str("+"),
    || Val::str("%Y/%m/%d %H:%M:%S.%f %z %a %j"),
    || Val::str("03/04/21"),
    || Val::str("%d/%m/%y"),
    || Val::str("%Y-%m-%dT%H:%M:%S"),
    || Val::tuple([Val::Int(2020i64), Val::Int(1i64), Val::Int(1i64), Val::Int(0i64), Val::Int(0i64), Val::Int(0i64)]),
    || Val::str("the quick brown fox jumps"),
    || Val::str("the quack brown dog jumps high"),
    || Val::str("abcdxyz abcd"),
    || Val::str("bcdx abcdyz"),
    || Val::str("appel"),
    || Val::str("ape"),
    || Val::str("apple"),
    || Val::str("peach"),
    || Val::str("The quick brown fox jumped over the lazy dog, a-b-c."),
    || Val::str("x "),
    || Val::str("  a\n    b\n  c"),
    || Val::str("Hello  world!"),
    || Val::str("a\nb\n\n"),
    || Val::str("> "),
    || Val::str("12345678123456781234567812345678"),
    || Val::str("http://x"),
    || Val::str("127.0.0.1"),
    || Val::str("10.1.2.3"),
    || Val::str("::1"),
    || Val::str("1.2.3"),
    || Val::str("fe80::1"),
    || Val::str("10.0.0.0/8"),
    || Val::str("/a/b"),
    || Val::str("x.txt"),
    || Val::str("héllo\nline 2\n"),
    || Val::str("y.bin"),
    || Val::bytes(b"\x00\x01"),
    || Val::str("*"),
    || Val::str("a/x.txt"),
    || Val::str("a/b/y.bin"),
    || Val::str("none"),
    || Val::str("TMP"),
    || p::native_attr(&p::os::module(), S::mkdir),
    || p::native_attr(&p::os::module(), S::path),
    || p::native_attr(&p::os::module(), S::stat),
    || Val::str("z.txt"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "ROUND_HALF_UP",
    "Decimal",
    "InvalidOperation",
    "Fraction",
    "TMP",
    "Tags",
    "PAGES",
    "URLS",
    "PATHS",
    "attempt",
    "run",
];
pub fn attempt(mut f: Val, mut args: Val, mut kw: Val) -> R {
    let mut e = Val::Unbound;
    let r3_: R<()> = 'try2_: {
        return Ok(Val::Str(
            p::t!('try2_, p::repr(&p::t!('try2_, p::call(&f, { let mut a5_ = Args::default(); p::t!('try2_, a5_.extend(&args)); p::t!('try2_, a5_.extend_kw(&kw)); a5_ })))),
        ));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r3_ {
        Ok(()) => {}
        Err(e4_) => {
            if e4_.is(T::Exception) {
                e = e4_.val();
                return Ok({
                    let mut s6_ = String::new();
                    p::piece(&mut s6_, &p::attr(&Val::Class(p::class_of(&e)), S::__name__)?, ' ', "")?;
                    s6_.push_str(": ");
                    p::piece(&mut s6_, &e, ' ', "")?;
                    Val::str(s6_)
                });
            } else {
                return Err(e4_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn attempt__v(a: &mut [Val]) -> R {
    attempt(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static attempt__D: p::FnDef = p::FnDef {
    name: "attempt",
    qualname: "attempt",
    module: __NAME,
    params: &[(S::f, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn attempt__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&attempt__D, attempt__v, vec![]))
}
pub fn Tags___init___7(mut self_: Val, mut kw: Val) -> R {
    p::super_call(&__g(5)?, &self_, S::__init__, {
        let mut a8_ = Args::default();
        a8_.extend_kw(&kw)?;
        a8_
    })?;
    let t9_ = Val::list(vec![]);
    p::set_attr(&self_, S::seen, t9_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags___init___7__v(a: &mut [Val]) -> R {
    Tags___init___7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Tags.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::kw, p::Kind::Keywords)],
};
pub fn Tags_handle_starttag_10(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    p::call_method(
        &p::attr(&self_, S::seen)?,
        S::append,
        Args::from([Val::tuple([
            __k(0),
            tag.clone(),
            attrs.clone(),
            p::call_method(&self_, S::getpos, Args::default())?,
            p::call_method(&self_, S::get_starttag_text, Args::default())?,
        ])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_starttag_10__v(a: &mut [Val]) -> R {
    Tags_handle_starttag_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Tags_handle_starttag_10__D: p::FnDef = p::FnDef {
    name: "handle_starttag",
    qualname: "Tags.handle_starttag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn Tags_handle_startendtag_11(mut self_: Val, mut tag: Val, mut attrs: Val) -> R {
    p::call_method(
        &p::attr(&self_, S::seen)?,
        S::append,
        Args::from([Val::tuple([__k(1), tag.clone(), attrs.clone()])]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_startendtag_11__v(a: &mut [Val]) -> R {
    Tags_handle_startendtag_11(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Tags_handle_startendtag_11__D: p::FnDef = p::FnDef {
    name: "handle_startendtag",
    qualname: "Tags.handle_startendtag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal), (S::attrs, p::Kind::Normal)],
};
pub fn Tags_handle_endtag_12(mut self_: Val, mut tag: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(2), tag.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_endtag_12__v(a: &mut [Val]) -> R {
    Tags_handle_endtag_12(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_endtag_12__D: p::FnDef = p::FnDef {
    name: "handle_endtag",
    qualname: "Tags.handle_endtag",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::tag, p::Kind::Normal)],
};
pub fn Tags_handle_data_13(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(3), data.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_data_13__v(a: &mut [Val]) -> R {
    Tags_handle_data_13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_data_13__D: p::FnDef = p::FnDef {
    name: "handle_data",
    qualname: "Tags.handle_data",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn Tags_handle_entityref_14(mut self_: Val, mut name: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(4), name.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_entityref_14__v(a: &mut [Val]) -> R {
    Tags_handle_entityref_14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_entityref_14__D: p::FnDef = p::FnDef {
    name: "handle_entityref",
    qualname: "Tags.handle_entityref",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Tags_handle_charref_15(mut self_: Val, mut name: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(5), name.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_charref_15__v(a: &mut [Val]) -> R {
    Tags_handle_charref_15(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_charref_15__D: p::FnDef = p::FnDef {
    name: "handle_charref",
    qualname: "Tags.handle_charref",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Tags_handle_comment_16(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(6), data.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_comment_16__v(a: &mut [Val]) -> R {
    Tags_handle_comment_16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_comment_16__D: p::FnDef = p::FnDef {
    name: "handle_comment",
    qualname: "Tags.handle_comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn Tags_handle_decl_17(mut self_: Val, mut decl: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(7), decl.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_decl_17__v(a: &mut [Val]) -> R {
    Tags_handle_decl_17(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_decl_17__D: p::FnDef = p::FnDef {
    name: "handle_decl",
    qualname: "Tags.handle_decl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::decl, p::Kind::Normal)],
};
pub fn Tags_handle_pi_18(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(8), data.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_handle_pi_18__v(a: &mut [Val]) -> R {
    Tags_handle_pi_18(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_handle_pi_18__D: p::FnDef = p::FnDef {
    name: "handle_pi",
    qualname: "Tags.handle_pi",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn Tags_unknown_decl_19(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::seen)?, S::append, Args::from([Val::tuple([__k(9), data.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Tags_unknown_decl_19__v(a: &mut [Val]) -> R {
    Tags_unknown_decl_19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Tags_unknown_decl_19__D: p::FnDef = p::FnDef {
    name: "unknown_decl",
    qualname: "Tags.unknown_decl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
static run_lambda_23__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_39() -> R {
    Ok(p::call_method(&p::zlib::decompressobj(Args::default())?, S::decompress, Args::from([__k(103)]))?)
}
fn run_lambda_39__v(a: &mut [Val]) -> R {
    run_lambda_39()
}
static run_lambda_39__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_40() -> R {
    Ok(p::call_method(
        &p::zlib::decompressobj(Args::from([Val::Int((-15i64))]))?,
        S::decompress,
        Args::from([__k(104)]),
    )?)
}
fn run_lambda_40__v(a: &mut [Val]) -> R {
    run_lambda_40()
}
static run_lambda_40__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_41__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_51__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_52__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_53__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_64__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_71__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_72__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_73__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_74__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_80() -> R {
    Ok(p::div(&p::call(&::pystd::decimal::g__Decimal()?, Args::from([Val::Int(1i64)]))?, 0i64)?)
}
fn run_lambda_80__v(a: &mut [Val]) -> R {
    run_lambda_80()
}
static run_lambda_80__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_84__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run() -> R {
    let fmt = p::Cell::empty();
    let mut size = Val::Unbound;
    let data = p::Cell::empty();
    let mut args = Val::Unbound;
    let mut text = Val::Unbound;
    let mut level = Val::Unbound;
    let mut bits = Val::Unbound;
    let mut c = Val::Unbound;
    let made = p::Cell::empty();
    let d = p::Cell::empty();
    let mut h = Val::Unbound;
    let mut t = Val::Unbound;
    let mut convert = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut before = Val::Unbound;
    let u = p::Cell::empty();
    let mut v = Val::Unbound;
    let a = p::Cell::empty();
    let b = p::Cell::empty();
    let s = p::Cell::empty();
    let mut m = Val::Unbound;
    let mut root = Val::Unbound;
    let mut it20_ = p::iter(&Val::list(vec![
        __k(51),
        __k(52),
        __k(53),
        __k(54),
        __k(55),
        __k(56),
        __k(57),
        __k(58),
        __k(59),
        __k(60),
        __k(61),
        __k(26),
        __k(62),
        __k(63),
        __k(64),
        __k(65),
    ]))?;
    'l22_: while let Some(t21_) = it20_.next()? {
        fmt.set(t21_);
        size = attempt(__k(66), Val::tuple(vec![fmt.get("fmt")?]), Val::dict(Default::default()))?;
        data.set(p::construct(
            T::Bytes,
            Args::from([p::construct(T::Range, Args::from([Val::Int(130i64), Val::Int(170i64)]))?]),
        )?);
        p::builtins::print(Args::from([
            fmt.get("fmt")?,
            size.clone(),
            attempt(__k(67), Val::tuple(vec![fmt.get("fmt")?, data.get("data")?]), Val::dict(Default::default()))?,
            attempt(
                __k(67),
                Val::tuple(vec![fmt.get("fmt")?, data.get("data")?, Val::Int(3i64)]),
                Val::dict(Default::default()),
            )?,
            attempt(
                __k(67),
                Val::tuple(vec![fmt.get("fmt")?, data.get("data")?, Val::Int((-4i64))]),
                Val::dict(Default::default()),
            )?,
            attempt(__k(68), Val::tuple(vec![fmt.get("fmt")?, data.get("data")?]), Val::dict(Default::default()))?,
            attempt(
                {
                    let data = data.clone();
                    let fmt = fmt.clone();
                    p::Func::closure(
                        &run_lambda_23__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut data = data.clone();
                            let mut fmt = fmt.clone();
                            Ok(Val::list(p::to_vec(&p::structs::iter_unpack(Args::from([
                                fmt.get("fmt")?,
                                p::slice(&data.get("data")?, &Val::None, &Val::Int(24i64), &Val::None)?,
                            ]))?)?))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
        ]))?;
    }
    let mut it24_ = p::iter(&Val::list(vec![
        __k(69),
        __k(70),
        __k(71),
        __k(72),
        __k(73),
        Val::tuple([__k(74), Val::tuple([Val::Int(4294967296i64)])]),
        Val::tuple([__k(75), Val::tuple([Val::Int(2147483648i64)])]),
        Val::tuple([__k(76), Val::tuple([p::pow(2i64, 64i64)?])]),
        Val::tuple([__k(77), Val::tuple([p::pow(2i64, 63i64)?])]),
        __k(78),
        __k(79),
        Val::tuple([__k(80), Val::tuple([__k(81)])]),
        __k(82),
        Val::tuple([__k(60), Val::tuple([__k(83)])]),
        Val::tuple([__k(84), Val::tuple([__k(85)])]),
        Val::tuple([__k(84), Val::tuple([__k(86)])]),
        Val::tuple([__k(87), Val::tuple([Val::list(vec![])])]),
        __k(88),
        __k(89),
        __k(90),
        __k(91),
        __k(92),
        __k(93),
    ]))?;
    'l26_: while let Some(t25_) = it24_.next()? {
        let [t27_, t28_] = p::unpack::<2>(&t25_)?;
        fmt.set(t27_);
        args = t28_;
        p::builtins::print(Args::from([
            fmt.get("fmt")?,
            args.clone(),
            p::call(&attempt__f(), {
                let mut a29_ = Args::default();
                a29_.push(__k(94));
                a29_.push(fmt.get("fmt")?);
                a29_.extend(&args)?;
                a29_
            })?,
        ]))?;
    }
    text = p::call_method(
        &__k(95),
        S::join,
        Args::from([Val::list({
            let mut v30_: Vec<Val> = vec![];
            let mut it31_ = p::range_iter(&[Val::Int(400i64)])?;
            while let Some(t32_) = it31_.next()? {
                let mut i = Val::Unbound;
                i = t32_;
                v30_.push(p::modulo(&__k(96), &Val::tuple([i.clone(), p::modulo(&p::mul(&i, &i)?, 97i64)?]))?);
            }
            v30_
        })]),
    )?;
    let mut it33_ = p::range_iter(&[Val::Int((-1i64)), Val::Int(10i64)])?;
    'l35_: while let Some(t34_) = it33_.next()? {
        level = t34_;
        let mut it36_ = p::iter(&__k(97))?;
        'l38_: while let Some(t37_) = it36_.next()? {
            bits = t37_;
            c = p::zlib::compressobj(Args::from([level.clone(), __k(98), bits.clone()]))?;
            made.set(p::add(
                &p::add(
                    &p::call_method(
                        &c,
                        S::compress,
                        Args::from([p::slice(&text, &Val::None, &Val::Int(3000i64), &Val::None)?]),
                    )?,
                    &p::call_method(
                        &c,
                        S::compress,
                        Args::from([p::slice(&text, &Val::Int(3000i64), &Val::None, &Val::None)?]),
                    )?,
                )?,
                &p::call_method(&c, S::flush, Args::default())?,
            )?);
            p::builtins::print(Args::from([
                level.clone(),
                bits.clone(),
                Val::Int(p::len(&made.get("made")?)?),
                p::call_method(&p::hashlib::sha256(Args::from([made.get("made")?]))?, S::hexdigest, Args::default())?,
                p::eq_v(&p::zlib::decompress(Args::from([made.get("made")?, bits.clone()]))?, &text)?,
            ]))?;
        }
    }
    made.set(p::zlib::compress(Args::from([text.clone()]))?);
    d.set(p::zlib::decompressobj(Args::default())?);
    p::builtins::print(Args::from([
        p::call_method(&p::hashlib::md5(Args::from([made.get("made")?]))?, S::hexdigest, Args::default())?,
        p::call_method(
            &d.get("d")?,
            S::decompress,
            Args::from([p::add(&made.get("made")?, &__k(99))?, Val::Int(50i64)]),
        )?,
        p::slice(&p::attr(&d.get("d")?, S::unconsumed_tail)?, &Val::None, &Val::Int(9i64), &Val::None)?,
        p::attr(&d.get("d")?, S::eof)?,
        Val::Int(p::len(&p::call_method(&d.get("d")?, S::flush, Args::default())?)?),
        p::attr(&d.get("d")?, S::unused_data)?,
        p::attr(&d.get("d")?, S::eof)?,
        p::zlib::crc32(Args::from([text.clone()]))?,
        p::zlib::adler32(Args::from([text.clone()]))?,
        p::zlib::crc32(Args::from([__k(100), Val::Int(5i64)]))?,
    ]))?;
    p::builtins::print(Args::from([
        attempt(__k(101), Val::tuple(vec![__k(102)]), Val::dict(Default::default()))?,
        attempt(
            __k(101),
            Val::tuple(vec![p::slice(&made.get("made")?, &Val::None, &Val::Int(50i64), &Val::None)?]),
            Val::dict(Default::default()),
        )?,
        attempt(__k(101), Val::tuple(vec![__k(95)]), Val::dict(Default::default()))?,
        attempt(
            p::Func::plain(&run_lambda_39__D, run_lambda_39__v, vec![]),
            Val::tuple([]),
            Val::dict(Default::default()),
        )?,
        attempt(
            p::Func::plain(&run_lambda_40__D, run_lambda_40__v, vec![]),
            Val::tuple([]),
            Val::dict(Default::default()),
        )?,
        attempt(
            {
                let made = made.clone();
                p::Func::closure(
                    &run_lambda_41__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut made = made.clone();
                        Ok(p::slice(
                            &p::call_method(
                                &p::zlib::decompressobj(Args::from([Val::Int(47i64)]))?,
                                S::decompress,
                                Args::from([made.get("made")?]),
                            )?,
                            &Val::None,
                            &Val::Int(9i64),
                            &Val::None,
                        )?)
                    },
                    vec![],
                )
            },
            Val::tuple([]),
            Val::dict(Default::default()),
        )?,
    ]))?;
    h = p::hashlib::sha1(Args::from([__k(100)]))?;
    p::call_method(&h, S::update, Args::from([__k(105)]))?;
    p::builtins::print(Args::from([
        p::call_method(&h, S::hexdigest, Args::default())?,
        p::attr(&h, S::digest_size)?,
        p::attr(&h, S::name)?,
        p::eq_v(
            &p::call_method(&p::call_method(&h, S::copy, Args::default())?, S::digest, Args::default())?,
            &p::call_method(&h, S::digest, Args::default())?,
        )?,
        p::call_method(&p::hashlib::new(Args::from([__k(106), __k(85)]))?, S::hexdigest, Args::default())?,
        attempt(__k(107), Val::tuple(vec![__k(108)]), Val::dict(Default::default()))?,
    ]))?;
    let mut it42_ = p::iter(&__g(6)?)?;
    'l44_: while let Some(t43_) = it42_.next()? {
        t = t43_;
        let mut it45_ = p::iter(&__k(109))?;
        'l47_: while let Some(t46_) = it45_.next()? {
            convert = t46_;
            p_ = p::call(&__g(5)?, Args::default().with(S::convert_charrefs, convert.clone()))?;
            p::call_method(&p_, S::feed, Args::from([t.clone()]))?;
            before = Val::Int(p::len(&p::attr(&p_, S::seen)?)?);
            p::call_method(&p_, S::close, Args::default())?;
            p::builtins::print(Args::from([Val::Str(p::repr(&t)?), before.clone(), p::attr(&p_, S::seen)?]))?;
        }
        p::builtins::print(Args::from([
            ::pystd::html::escape(t.clone(), Val::Bool(true))?,
            ::pystd::html::escape(t.clone(), Val::Bool(false))?,
            ::pystd::html::unescape(t.clone())?,
        ]))?;
    }
    let mut it48_ = p::iter(&__g(7)?)?;
    'l50_: while let Some(t49_) = it48_.next()? {
        u.set(t49_);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&u.get("u")?)?),
            attempt(
                ::pystd::urllib::parse::g__urlsplit()?,
                Val::tuple(vec![u.get("u")?]),
                Val::dict(Default::default()),
            )?,
            attempt(
                ::pystd::urllib::parse::urlparse__f(),
                Val::tuple(vec![u.get("u")?]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let u = u.clone();
                    p::Func::closure(
                        &run_lambda_51__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut u = u.clone();
                            Ok(p::attr(
                                &p::call(&::pystd::urllib::parse::g__urlsplit()?, Args::from([u.get("u")?]))?,
                                S::port,
                            )?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let u = u.clone();
                    p::Func::closure(
                        &run_lambda_52__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut u = u.clone();
                            Ok(p::attr(
                                &p::call(&::pystd::urllib::parse::g__urlsplit()?, Args::from([u.get("u")?]))?,
                                S::hostname,
                            )?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let u = u.clone();
                    p::Func::closure(
                        &run_lambda_53__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut u = u.clone();
                            Ok(p::call_method(
                                &p::call(&::pystd::urllib::parse::g__urlsplit()?, Args::from([u.get("u")?]))?,
                                S::geturl,
                                Args::default(),
                            )?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                ::pystd::urllib::parse::urldefrag__f(),
                Val::tuple(vec![u.get("u")?]),
                Val::dict(Default::default()),
            )?,
        ]))?;
        let mut it54_ = p::iter(&__g(7)?)?;
        'l56_: while let Some(t55_) = it54_.next()? {
            v = t55_;
            p::builtins::print(
                Args::from([attempt(
                    ::pystd::urllib::parse::urljoin__f(),
                    Val::tuple(vec![u.get("u")?, v.clone()]),
                    Val::dict(Default::default()),
                )?])
                .with(S::end, __k(110)),
            )?;
        }
        p::builtins::print(Args::from([
            ::pystd::urllib::parse::quote(u.get("u")?, __k(38), Val::None, Val::None)?,
            ::pystd::urllib::parse::quote(u.get("u")?, __k(26), Val::None, Val::None)?,
            ::pystd::urllib::parse::unquote(u.get("u")?, __k(111), __k(112))?,
            ::pystd::urllib::parse::quote_plus(u.get("u")?, __k(26), Val::None, Val::None)?,
        ]))?;
    }
    p::builtins::print(Args::from([
        ::pystd::urllib::parse::parse_qs(
            __k(113),
            Val::Bool(false),
            Val::Bool(false),
            __k(111),
            __k(112),
            Val::None,
            __k(114),
        )?,
        ::pystd::urllib::parse::parse_qsl(
            __k(115),
            Val::Bool(true),
            Val::Bool(false),
            __k(111),
            __k(112),
            Val::None,
            __k(114),
        )?,
        ::pystd::urllib::parse::urlencode(
            {
                let mut d57_ = p::Dict::with_capacity(2);
                d57_.insert(__k(116), __k(117))?;
                d57_.insert(__k(84), Val::list(vec![Val::Int(1i64), Val::Int(2i64)]))?;
                Val::dict(d57_)
            },
            Val::Bool(true),
            __k(26),
            Val::None,
            Val::None,
            ::pystd::urllib::parse::__default("urlencode.quote_via")?,
        )?,
        ::pystd::urllib::parse::unquote(__k(118), __k(111), __k(112))?,
        ::pystd::urllib::parse::unquote_to_bytes(__k(119))?,
        ::pystd::urllib::parse::urlunsplit(__k(120))?,
    ]))?;
    let mut it58_ = p::iter(&__g(8)?)?;
    'l60_: while let Some(t59_) = it58_.next()? {
        a.set(t59_);
        p_ = p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([a.get("a")?]))?;
        p::builtins::print(Args::from([
            Val::Str(p::repr(&a.get("a")?)?),
            p::call(&::pystd::posixpath::g__normpath()?, Args::from([a.get("a")?]))?,
            ::pystd::posixpath::split(a.get("a")?)?,
            ::pystd::posixpath::splitext(a.get("a")?)?,
            ::pystd::posixpath::dirname(a.get("a")?)?,
            ::pystd::posixpath::basename(a.get("a")?)?,
            ::pystd::posixpath::isabs(a.get("a")?)?,
            p_.clone(),
            p::attr(&p_, S::parts)?,
            p::attr(&p_, S::name)?,
            p::attr(&p_, S::stem)?,
            p::attr(&p_, S::suffix)?,
            p::attr(&p_, S::suffixes)?,
            p::attr(&p_, S::parent)?,
            Val::list(p::to_vec(&p::call(&__k(121), Args::from([__k(122), p::attr(&p_, S::parents)?]))?)?),
            p::call_method(&p_, S::as_posix, Args::default())?,
            p::call_method(&p_, S::is_absolute, Args::default())?,
            attempt(p::attr(&p_, S::with_suffix)?, Val::tuple(vec![__k(123)]), Val::dict(Default::default()))?,
            attempt(p::attr(&p_, S::with_name)?, Val::tuple(vec![__k(64)]), Val::dict(Default::default()))?,
        ]))?;
        let mut it61_ = p::iter(&__g(8)?)?;
        'l63_: while let Some(t62_) = it61_.next()? {
            b.set(t62_);
            p::builtins::print(
                Args::from([
                    ::pystd::posixpath::join(a.get("a")?, Val::tuple(vec![b.get("b")?]))?,
                    p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([a.get("a")?, b.get("b")?]))?,
                    attempt(
                        {
                            let a = a.clone();
                            let b = b.clone();
                            p::Func::closure(
                                &run_lambda_64__D,
                                move |this__: &Val, a__: &mut [Val]| -> R {
                                    let mut a = a.clone();
                                    let mut b = b.clone();
                                    Ok((if (p::truthy(&a.get("a")?)?
                                        && p::truthy(&b.get("b")?)?
                                        && ({
                                            let t65_ = __k(37);
                                            let t66_ = p::at(&a.get("a")?, 0i64)?;
                                            if !p::ne(&t65_, &t66_)? { false } else { !p::eq_str(&t66_, "~")? }
                                        })) {
                                        ::pystd::posixpath::relpath(a.get("a")?, b.get("b")?)?
                                    } else {
                                        __k(26)
                                    }))
                                },
                                vec![],
                            )
                        },
                        Val::tuple([]),
                        Val::dict(Default::default()),
                    )?,
                    p::eq_v(
                        &p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([a.get("a")?]))?,
                        &p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([b.get("b")?]))?,
                    )?,
                    attempt(
                        p::attr(
                            &p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([a.get("a")?]))?,
                            S::relative_to,
                        )?,
                        Val::tuple(vec![b.get("b")?]),
                        Val::dict(Default::default()),
                    )?,
                ])
                .with(S::end, __k(110)),
            )?;
        }
        p::builtins::print(Args::default())?;
    }
    p::builtins::print(Args::from([
        p::call_method(
            &p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([__k(124)]))?,
            S::r#match,
            Args::from([__k(125)]),
        )?,
        p::div(&p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([__k(116)]))?, &__k(126))?,
        Val::Str(p::repr(&p::call(&::pystd::pathlib::g__PurePosixPath()?, Args::from([__k(116)]))?)?),
        p::attr(&p::call(&::pystd::pathlib::g__PureWindowsPath()?, Args::from([__k(127)]))?, S::parts)?,
        ::pystd::posixpath::commonpath(Val::list(vec![__k(128), __k(129)]))?,
        ::pystd::genericpath::commonprefix(Val::list(vec![__k(130), __k(131)]))?,
    ]))?;
    let mut it67_ = p::iter(&Val::list(vec![
        __k(132),
        __k(133),
        __k(134),
        __k(135),
        __k(136),
        __k(137),
        __k(138),
        __k(139),
        __k(140),
        __k(130),
        __k(141),
        __k(142),
    ]))?;
    'l69_: while let Some(t68_) = it67_.next()? {
        s.set(t68_);
        d.set(attempt(::pystd::decimal::g__Decimal()?, Val::tuple(vec![s.get("s")?]), Val::dict(Default::default()))?);
        if p::truthy(&p::call_method(&d.get("d")?, S::startswith, Args::from([__k(143)]))?)? {
            p::builtins::print(Args::from([d.get("d")?]))?;
            continue 'l69_;
        }
        d.set(p::call(&::pystd::decimal::g__Decimal()?, Args::from([s.get("s")?]))?);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&d.get("d")?)?),
            Val::Str(p::str(&d.get("d")?)?),
            attempt(__k(144), Val::tuple(vec![d.get("d")?]), Val::dict(Default::default()))?,
            attempt(__k(145), Val::tuple(vec![d.get("d")?]), Val::dict(Default::default()))?,
            attempt(
                p::attr(&d.get("d")?, S::quantize)?,
                Val::tuple(vec![p::call(&::pystd::decimal::g__Decimal()?, Args::from([__k(146)]))?]),
                {
                    let mut d70_ = p::Dict::with_capacity(1);
                    d70_.insert(__k(147), ::pystd::decimal::g__ROUND_HALF_UP()?)?;
                    Val::dict(d70_)
                },
            )?,
            attempt(
                p::attr(&d.get("d")?, S::quantize)?,
                Val::tuple(vec![p::call(&::pystd::decimal::g__Decimal()?, Args::from([Val::Int(1i64)]))?]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let d = d.clone();
                    p::Func::closure(
                        &run_lambda_71__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut d = d.clone();
                            Ok(p::add(&d.get("d")?, 1i64)?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let d = d.clone();
                    p::Func::closure(
                        &run_lambda_72__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut d = d.clone();
                            Ok(p::mul(
                                &d.get("d")?,
                                &p::call(&::pystd::decimal::g__Decimal()?, Args::from([__k(148)]))?,
                            )?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let d = d.clone();
                    p::Func::closure(
                        &run_lambda_73__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut d = d.clone();
                            Ok(p::div(&d.get("d")?, 3i64)?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let d = d.clone();
                    p::Func::closure(
                        &run_lambda_74__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut d = d.clone();
                            Ok(p::lt_v(&d.get("d")?, 2i64)?)
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            attempt(p::attr(&d.get("d")?, S::normalize)?, Val::tuple([]), Val::dict(Default::default()))?,
            attempt(p::attr(&d.get("d")?, S::as_tuple)?, Val::tuple([]), Val::dict(Default::default()))?,
            attempt(
                p::attr(&d.get("d")?, S::scaleb)?,
                Val::tuple(vec![Val::Int((-2i64))]),
                Val::dict(Default::default()),
            )?,
            p::call(&__k(149), Args::from([d.get("d")?, __k(150)]))?,
            (if p::truthy(&p::call_method(&d.get("d")?, S::is_finite, Args::default())?)? {
                p::call(&__k(149), Args::from([d.get("d")?, __k(151)]))?
            } else {
                __k(26)
            }),
            attempt(__k(152), Val::tuple(vec![d.get("d")?, Val::Int(1i64)]), Val::dict(Default::default()))?,
            (if !p::truthy(&p::call_method(&d.get("d")?, S::is_nan, Args::default())?)? {
                attempt(__k(153), Val::tuple(vec![d.get("d")?]), Val::dict(Default::default()))?
            } else {
                __k(26)
            }),
        ]))?;
    }
    let cm75_ = ::pystd::decimal::localcontext(Val::None, Val::dict(Default::default()))?;
    let t78_ = p::enter(&cm75_)?;
    let f77_ = 'fin76_: {
        c = t78_;
        let t79_ = Val::Int(5i64);
        p::f!('fin76_, p::set_attr(&c, S::prec, t79_));
        p::f!('fin76_, p::builtins::print(Args::from([p::f!('fin76_, p::div(&p::f!('fin76_, p::call(&p::f!('fin76_, ::pystd::decimal::g__Decimal()), Args::from([Val::Int(1i64)]))), 7i64)), p::f!('fin76_, p::mul(&p::f!('fin76_, p::call(&p::f!('fin76_, ::pystd::decimal::g__Decimal()), Args::from([__k(154)]))), 1i64)), p::f!('fin76_, attempt(p::Func::plain(&run_lambda_80__D, run_lambda_80__v, vec![]), Val::tuple([]), Val::dict(Default::default())))])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm75_, f77_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    p::builtins::print(Args::from([
        p::call(&::pystd::fractions::g__Fraction()?, Args::from([__k(155)]))?,
        p::call_method(
            &p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Float(0.1f64)]))?,
            S::limit_denominator,
            Args::from([Val::Int(100i64)]),
        )?,
        p::add(
            &p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(1i64), Val::Int(3i64)]))?,
            &p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(1i64), Val::Int(6i64)]))?,
        )?,
        p::floordiv(
            &p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(7i64), Val::Int(2i64)]))?,
            1i64,
        )?,
        p::builtins::float(&p::call(
            &::pystd::fractions::g__Fraction()?,
            Args::from([Val::Int(1i64), Val::Int(3i64)]),
        )?)?,
        p::call(&::pystd::fractions::g__Fraction()?, Args::from([__k(156)]))?,
        attempt(
            ::pystd::fractions::g__Fraction()?,
            Val::tuple(vec![Val::Int(1i64), Val::Int(0i64)]),
            Val::dict(Default::default()),
        )?,
        p::gt_v(&p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(3i64), Val::Int(4i64)]))?, 0.5f64)?,
        p::builtins::round(
            &p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(7i64), Val::Int(2i64)]))?,
            &Val::Unbound,
        )?,
        p::eq_v(
            p::hash_of(&p::call(&::pystd::fractions::g__Fraction()?, Args::from([Val::Int(1i64), Val::Int(2i64)]))?)?,
            p::hash_of(&Val::Float(0.5f64))?,
        )?,
    ]))?;
    let mut it81_ =
        p::iter(&Val::list(vec![__k(157), __k(158), __k(159), __k(160), __k(161), __k(162), __k(163), __k(164)]))?;
    'l83_: while let Some(t82_) = it81_.next()? {
        s.set(t82_);
        p::builtins::print(Args::from([
            s.get("s")?,
            attempt(
                p::attr(&::pystd::datetime::g__datetime()?, S::fromisoformat)?,
                Val::tuple(vec![s.get("s")?]),
                Val::dict(Default::default()),
            )?,
            attempt(
                p::attr(&::pystd::datetime::g__date()?, S::fromisoformat)?,
                Val::tuple(vec![s.get("s")?]),
                Val::dict(Default::default()),
            )?,
            attempt(
                {
                    let s = s.clone();
                    p::Func::closure(
                        &run_lambda_84__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut s = s.clone();
                            Ok((if p::contains(&s.get("s")?, &__k(165))? {
                                p::call_method(
                                    &p::call_method(
                                        &::pystd::datetime::g__datetime()?,
                                        S::fromisoformat,
                                        Args::from([s.get("s")?]),
                                    )?,
                                    S::timestamp,
                                    Args::default(),
                                )?
                            } else {
                                Val::Int(0i64)
                            }))
                        },
                        vec![],
                    )
                },
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
        ]))?;
    }
    t = p::call(
        &::pystd::datetime::g__datetime()?,
        Args::from([
            Val::Int(2024i64),
            Val::Int(2i64),
            Val::Int(29i64),
            Val::Int(23i64),
            Val::Int(59i64),
            Val::Int(58i64),
            Val::Int(5000i64),
            p::attr(&::pystd::datetime::g__timezone()?, S::utc)?,
        ]),
    )?;
    p::builtins::print(Args::from([
        t.clone(),
        p::call_method(&t, S::isoformat, Args::default())?,
        p::call_method(&t, S::strftime, Args::from([__k(166)]))?,
        p::add(
            &t,
            &p::call(
                &::pystd::datetime::g__timedelta()?,
                Args::default().with(S::days, Val::Float(1.5f64)).with(S::seconds, Val::Int(3i64)),
            )?,
        )?,
        p::sub(
            &t,
            &p::call(
                &::pystd::datetime::g__datetime()?,
                Args::from([Val::Int(2020i64), Val::Int(1i64), Val::Int(1i64)])
                    .with(S::tzinfo, p::attr(&::pystd::datetime::g__timezone()?, S::utc)?),
            )?,
        )?,
        p::call_method(&t, S::weekday, Args::default())?,
        p::call_method(&t, S::isocalendar, Args::default())?,
        p::call_method(&t, S::timestamp, Args::default())?,
        p::call_method(&t, S::replace, Args::default().with(S::microsecond, Val::Int(0i64)))?,
        p::call_method(&t, S::date, Args::default())?,
        p::call_method(&t, S::time, Args::default())?,
        p::call_method(
            &t,
            S::astimezone,
            Args::from([p::call(
                &::pystd::datetime::g__timezone()?,
                Args::from([p::call(
                    &::pystd::datetime::g__timedelta()?,
                    Args::default().with(S::hours, Val::Int((-5i64))),
                )?]),
            )?]),
        )?,
        p::call_method(
            &::pystd::datetime::g__datetime()?,
            S::fromtimestamp,
            Args::from([Val::Float(1000000000.0f64), p::attr(&::pystd::datetime::g__timezone()?, S::utc)?]),
        )?,
        p::sub(
            &p::call(&::pystd::datetime::g__date()?, Args::from([Val::Int(1900i64), Val::Int(3i64), Val::Int(1i64)]))?,
            &p::call(
                &::pystd::datetime::g__date()?,
                Args::from([Val::Int(1899i64), Val::Int(12i64), Val::Int(30i64)]),
            )?,
        )?,
        p::call(&::pystd::datetime::g__timedelta()?, Args::default().with(S::milliseconds, Val::Int(1500i64)))?,
        attempt(
            ::pystd::datetime::g__date()?,
            Val::tuple(vec![Val::Int(2024i64), Val::Int(13i64), Val::Int(1i64)]),
            Val::dict(Default::default()),
        )?,
        (if false {
            p::call_method(&::pystd::datetime::g__datetime()?, S::strptime, Args::from([__k(167), __k(168)]))?
        } else {
            __k(26)
        }),
        p::call_method(&::pystd::datetime::g__date()?, S::fromordinal, Args::from([Val::Int(738000i64)]))?,
    ]))?;
    p::builtins::print(Args::from([
        {
            let mut v85_: Vec<Val> = vec![];
            let mut it86_ = p::iter(&p::time::calendar::monthrange(Args::from([Val::Int(2024i64), Val::Int(2i64)]))?)?;
            while let Some(t87_) = it86_.next()? {
                let mut x = Val::Unbound;
                x = t87_;
                v85_.push(p::builtins::to_int(&x)?);
            }
            Val::list(v85_)
        },
        p::time::calendar::isleap(Args::from([Val::Int(1900i64)]))?,
        p::time::strftime(Args::from([__k(169), p::time::gmtime(Args::from([Val::Int(1700000000i64)]))?]))?,
        p::slice(&p::time::gmtime(Args::from([Val::Int(0i64)]))?, &Val::None, &Val::Int(6i64), &Val::None)?,
        p::time::calendar::timegm(Args::from([__k(170)]))?,
    ]))?;
    let t88_ = p::call_method(&__k(171), S::split, Args::default())?;
    let t89_ = p::call_method(&__k(172), S::split, Args::default())?;
    a.set(t88_);
    b.set(t89_);
    m = p::call(
        &::pystd::difflib::g__SequenceMatcher()?,
        Args::from([Val::None, __k(173), __k(174)]).with(S::autojunk, Val::Bool(false)),
    )?;
    p::builtins::print(Args::from([
        p::call_method(&m, S::ratio, Args::default())?,
        p::call_method(&m, S::quick_ratio, Args::default())?,
        p::call_method(&m, S::get_opcodes, Args::default())?,
        p::call_method(&m, S::get_matching_blocks, Args::default())?,
        p::call_method(
            &m,
            S::find_longest_match,
            Args::from([Val::Int(0i64), Val::Int(5i64), Val::Int(0i64), Val::Int(5i64)]),
        )?,
        Val::list(p::to_vec(&::pystd::difflib::unified_diff(
            a.get("a")?,
            b.get("b")?,
            __k(26),
            __k(26),
            __k(26),
            __k(26),
            Val::Int(3i64),
            __k(26),
        )?)?),
        Val::list(p::to_vec(&::pystd::difflib::ndiff(
            a.get("a")?,
            b.get("b")?,
            Val::None,
            ::pystd::difflib::__default("ndiff.charjunk")?,
        )?)?),
        ::pystd::difflib::get_close_matches(
            __k(175),
            Val::list(vec![__k(176), __k(177), __k(178)]),
            Val::Int(3i64),
            Val::Float(0.6f64),
        )?,
    ]))?;
    p::builtins::print(Args::from([
        ::pystd::textwrap::wrap(__k(179), Val::Int(12i64), Val::dict(Default::default()))?,
        ::pystd::textwrap::fill(p::mul(&__k(180), 30i64)?, Val::Int(20i64), Val::dict(Default::default()))?,
        Val::Str(p::repr(&::pystd::textwrap::dedent(__k(181))?)?),
        ::pystd::textwrap::shorten(__k(182), Val::Int(11i64), Val::dict(Default::default()))?,
        ::pystd::textwrap::indent(__k(183), __k(184), Val::None)?,
    ]))?;
    p::builtins::print(Args::from([
        p::call(&::pystd::uuid::g__UUID()?, Args::from([__k(185)]))?,
        ::pystd::uuid::uuid5(::pystd::uuid::g__NAMESPACE_URL()?, __k(186))?,
        p::attr(
            &p::call(
                &::pystd::uuid::g__UUID()?,
                Args::default().with(
                    S::bytes,
                    p::construct(T::Bytes, Args::from([p::construct(T::Range, Args::from([Val::Int(16i64)]))?]))?,
                ),
            )?,
            S::hex,
        )?,
        attempt(::pystd::uuid::g__UUID()?, Val::tuple(vec![__k(108)]), Val::dict(Default::default()))?,
    ]))?;
    p::builtins::print(Args::from([
        p::attr(&::pystd::ipaddress::ip_address(__k(187))?, S::is_loopback)?,
        p::attr(&::pystd::ipaddress::ip_address(__k(188))?, S::is_private)?,
        ::pystd::ipaddress::ip_address(__k(189))?,
        attempt(::pystd::ipaddress::ip_address__f(), Val::tuple(vec![__k(190)]), Val::dict(Default::default()))?,
        p::attr(&::pystd::ipaddress::ip_address(__k(191))?, S::is_link_local)?,
        p::attr(&::pystd::ipaddress::ip_network(__k(192), Val::Bool(true))?, S::num_addresses)?,
    ]))?;
    p::os::makedirs(Args::from([p::add(&__g(4)?, &__k(193))?]).with(S::exist_ok, Val::Bool(true)))?;
    root = p::call(&::pystd::pathlib::g__Path()?, Args::from([__g(4)?]))?;
    p::call_method(
        &p::div(&p::div(&root, &__k(116))?, &__k(194))?,
        S::write_text,
        Args::from([__k(195)]).with(S::encoding, __k(111)),
    )?;
    p::call_method(
        &p::div(&p::div(&p::div(&root, &__k(116))?, &__k(126))?, &__k(196))?,
        S::write_bytes,
        Args::from([__k(197)]),
    )?;
    p::builtins::print(Args::from([
        {
            let mut v90_: Vec<Val> = vec![];
            let mut it91_ =
                p::iter(&p::builtins::sorted(Args::from([p::call_method(&root, S::rglob, Args::from([__k(198)]))?]))?)?;
            while let Some(t92_) = it91_.next()? {
                let mut p_ = Val::Unbound;
                p_ = t92_;
                v90_.push(p::call_method(
                    &p::call_method(&p_, S::relative_to, Args::from([root.clone()]))?,
                    S::as_posix,
                    Args::default(),
                )?);
            }
            Val::list(v90_)
        },
        p::call_method(&p::div(&root, &__k(199))?, S::read_text, Args::default().with(S::encoding, __k(111)))?,
        p::attr(&p::call_method(&p::div(&root, &__k(199))?, S::stat, Args::default())?, S::st_size)?,
        p::call_method(&p::div(&root, &__k(200))?, S::read_bytes, Args::default())?,
        p::call_method(&p::div(&root, &__k(201))?, S::exists, Args::default())?,
        p::call_method(&root, S::is_dir, Args::default())?,
        p::call_method(
            &attempt(
                p::attr(&p::div(&root, &__k(201))?, S::read_text)?,
                Val::tuple([]),
                Val::dict(Default::default()),
            )?,
            S::replace,
            Args::from([__g(4)?, __k(202)]),
        )?,
        p::builtins::sorted(Args::from([Val::list({
            let mut v93_: Vec<Val> = vec![];
            let mut it94_ = p::iter(&p::call_method(&p::div(&root, &__k(116))?, S::iterdir, Args::default())?)?;
            while let Some(t95_) = it94_.next()? {
                let mut p_ = Val::Unbound;
                p_ = t95_;
                v93_.push(p::attr(&p_, S::name)?);
            }
            v93_
        })]))?,
        p::builtins::sorted(Args::from([p::os::listdir(Args::from([root.clone()]))?]))?,
        p::call_method(
            &attempt(__k(203), Val::tuple(vec![root.clone()]), Val::dict(Default::default()))?,
            S::replace,
            Args::from([__g(4)?, __k(202)]),
        )?,
        {
            let mut v96_: Vec<Val> = vec![];
            let mut it97_ = p::iter(&p::os::walk(Args::from([root.clone()]))?)?;
            while let Some(t98_) = it97_.next()? {
                let mut a = Val::Unbound;
                let mut b = Val::Unbound;
                let mut c = Val::Unbound;
                let [t99_, t100_, t101_] = p::unpack::<3>(&t98_)?;
                a = t99_;
                b = t100_;
                c = t101_;
                v96_.push(Val::tuple([
                    p::call_method(&Val::Str(p::str(&a)?), S::replace, Args::from([__g(4)?, __k(202)]))?,
                    p::builtins::sorted(Args::from([b.clone()]))?,
                    p::builtins::sorted(Args::from([c.clone()]))?,
                ]));
            }
            Val::list(v96_)
        },
        p::call_method(&__k(204), S::getsize, Args::from([p::div(&root, &__k(199))?]))?,
        p::call_method(&__k(204), S::exists, Args::from([__k(108)]))?,
        p::call_method(&__k(204), S::isdir, Args::from([root.clone()]))?,
        attempt(__k(205), Val::tuple(vec![__k(108)]), Val::dict(Default::default()))?,
        p::eq_v(&p::os::fspath(Args::from([root.clone()]))?, &__g(4)?)?,
    ]))?;
    p::call_method(
        &p::div(&p::div(&root, &__k(116))?, &__k(194))?,
        S::rename,
        Args::from([p::div(&root, &__k(206))?]),
    )?;
    p::call_method(&p::div(&root, &__k(206))?, S::unlink, Args::default())?;
    p::builtins::print(Args::from([
        p::builtins::sorted(Args::from([p::os::listdir(Args::from([root.clone()]))?]))?,
        p::call_method(
            &attempt(p::attr(&p::div(&root, &__k(206))?, S::unlink)?, Val::tuple([]), Val::dict(Default::default()))?,
            S::replace,
            Args::from([__g(4)?, __k(202)]),
        )?,
        p::call_method(&p::div(&root, &__k(206))?, S::unlink, Args::default().with(S::missing_ok, Val::Bool(true)))?,
    ]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&run__D, run__v, vec![]))
}
