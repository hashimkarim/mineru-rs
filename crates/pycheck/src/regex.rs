//! `checks.regex`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "checks.regex";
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
        ]),
    );
    __set(
        1,
        Val::list(vec![
            __k(23),
            __k(24),
            __k(25),
            __k(26),
            __k(27),
            __k(28),
            __k(29),
            __k(30),
            __k(31),
            Val::tuple([__k(32), __k(33)]),
            Val::tuple([__k(34), __k(33)]),
            __k(35),
            __k(36),
            __k(37),
            __k(38),
            Val::tuple([__k(39), __k(40)]),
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
            Val::tuple([__k(62), __k(63)]),
            __k(64),
            Val::tuple([__k(65), __k(63)]),
            __k(66),
            Val::tuple([__k(67), __k(63)]),
            __k(68),
            __k(69),
            __k(70),
            __k(71),
            __k(72),
            __k(73),
            Val::tuple([__k(74), __k(40)]),
            Val::tuple([__k(75), __k(40)]),
            Val::tuple([__k(76), __k(40)]),
            Val::tuple([__k(77), __k(40)]),
            Val::tuple([__k(78), __k(40)]),
            Val::tuple([__k(79), __k(40)]),
            Val::tuple([__k(80), __k(40)]),
            Val::tuple([__k(80), p::bitor(&__k(40), &__k(63))?]),
            Val::tuple([__k(81), __k(40)]),
            Val::tuple([__k(82), __k(40)]),
            Val::tuple([__k(83), __k(40)]),
            __k(84),
            __k(85),
            Val::tuple([__k(86), __k(40)]),
            __k(87),
            __k(88),
            __k(89),
            Val::tuple([__k(90), __k(91)]),
            __k(92),
            Val::tuple([__k(93), __k(94)]),
            Val::tuple([__k(95), __k(94)]),
            __k(96),
            __k(97),
            __k(98),
            __k(99),
            __k(100),
            __k(101),
            __k(102),
            __k(103),
            __k(104),
            __k(105),
            __k(106),
            __k(107),
            __k(108),
            __k(109),
            __k(110),
            __k(111),
            __k(112),
            __k(113),
            __k(114),
            __k(115),
            __k(116),
        ]),
    );
    __set(
        2,
        Val::list(vec![
            __k(117),
            __k(118),
            __k(119),
            __k(120),
            __k(121),
            __k(122),
            __k(123),
            __k(124),
            __k(125),
            __k(126),
            __k(127),
            __k(128),
            __k(129),
            __k(130),
            __k(131),
            __k(132),
            __k(133),
            __k(134),
            __k(135),
            __k(136),
            __k(137),
            __k(138),
            __k(139),
            __k(140),
            __k(141),
            __k(142),
            __k(143),
            __k(144),
            __k(145),
            __k(146),
            __k(147),
            __k(148),
            __k(149),
            __k(150),
            __k(151),
            __k(152),
            __k(153),
            __k(154),
            __k(155),
            __k(156),
            __k(157),
            __k(158),
            __k(159),
            __k(160),
            __k(161),
            __k(162),
            __k(163),
            __k(164),
            __k(165),
            __k(166),
            __k(167),
            __k(168),
            __k(169),
            __k(170),
        ]),
    );
    __set(
        3,
        Val::list(vec![
            __k(0),
            __k(171),
            __k(172),
            __k(173),
            __k(174),
            __k(175),
            __k(176),
            __k(177),
            __k(178),
            __k(179),
            __k(147),
            __k(180),
            __k(181),
            __k(182),
            __k(183),
            __k(184),
            __k(142),
            __k(185),
            __k(141),
            __k(186),
            __k(187),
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
pub fn g__TEXTS() -> R {
    __g(0)
}
pub fn g__CHOSEN() -> R {
    __g(1)
}
pub fn g__WRONG() -> R {
    __g(2)
}
pub fn g__SUBS() -> R {
    __g(3)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "json" => p::json::module(),
        "re" => p::re::module(),
        "show" => show__f(),
        "attempt" => attempt__f(),
        "use" => r#use__f(),
        "random_pattern" => random_pattern__f(),
        "run" => run__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(9); static __K: p::Globals = p::Globals::new(262); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str(""),
    || Val::str("a"),
    || Val::str("aab"),
    || Val::str("Hello, World 123 foo_bar"),
    || Val::str("  x = 3.14e-10; y=-2\n\tz"),
    || Val::str("one two  two three three"),
    || Val::str("ÀÉ straße İstanbul ſ K ıi"),
    || Val::str("\\frac{a}{b} + \\sqrt[3]{x^2} \\begin{matrix} 1 & 2 \\\\ 3 & 4 \\end{matrix}"),
    || Val::str("<table><tr><td colspan='2'>x</td></tr></table>"),
    || Val::str("图 1-2: 测试。Fig. 3a， 第3章（一）"),
    || Val::str("a@b.com http://x.org/?q=1&r=%20#frag"),
    || Val::str("line1\nline2\r\nline3\n"),
    || Val::str("1. item\n2) item\n(3) x\n• bullet"),
    || Val::str("$x_i$ and $$E=mc^2$$ [12, 13] {a,b}"),
    || Val::str("abababab"),
    || Val::str("aaaaaaaaaaaaab"),
    || Val::str("\u{663}\u{664} ² Ⅰ ①"),
    || Val::str("((a)(b))"),
    || Val::str("\u{1c}\u{85}\u{a0} tab\tend "),
    || Val::str("ISBN 978-3-16-148410-0 2024-01-05T10:00:00Z"),
    || Val::str("𝐀𝐁 𐐀𐐨 😀"),
    || p::native_attr(&p::re::module(), S::error),
    || Val::str("<\\g<0>>"),
    || Val::tuple([Val::str("(a)|b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:a|ab)(?:c|bcd)*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a*)*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a*)+b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:a?)*?b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a|b)*?c|(ab)+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("x*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("\\b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("\\B"), Val::Int(0i64)]),
    || Val::str("^"),
    || p::native_attr(&p::re::module(), S::M),
    || Val::str("$"),
    || Val::tuple([Val::str("$"), Val::Int(0i64)]),
    || Val::tuple([Val::str("\\Z"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?P<q>['\"])(?P<v>.*?)(?P=q)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(\\w+)\\s+\\1"), Val::Int(0i64)]),
    || Val::str("(\\w+)\\s+\\1"),
    || p::native_attr(&p::re::module(), S::I),
    || Val::tuple([Val::str("(?<=a)b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?<!a)b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?<=\\d{2})\\D"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a(?=b)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a(?!b)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?=(a+))a*b\\1"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?>a+)b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a++b"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a*+a"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:ab)++"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:ab)?+a"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{2,3}"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{2,3}?"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{,2}"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{2,}"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{x}"), Val::Int(0i64)]),
    || Val::tuple([Val::str("a{}"), Val::Int(0i64)]),
    || Val::tuple([Val::str("{"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a)?(?(1)b|c)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?P<x>a)?(?(x)b)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[^\\W\\d_]+"), Val::Int(0i64)]),
    || Val::str("[^\\W\\d_]+"),
    || p::native_attr(&p::re::module(), S::A),
    || Val::tuple([Val::str("\\d+"), Val::Int(0i64)]),
    || Val::str("\\d+"),
    || Val::tuple([Val::str("\\s+"), Val::Int(0i64)]),
    || Val::str("\\s+"),
    || Val::tuple([Val::str("[]a]"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[^]a]"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[a-]"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[-a]"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[\\w-]+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("[a\\-z]"), Val::Int(0i64)]),
    || Val::str("straSSe|STRASSE|straße"),
    || Val::str("i"),
    || Val::str("İ"),
    || Val::str("ı"),
    || Val::str("k"),
    || Val::str("S"),
    || Val::str("[a-z]+"),
    || Val::str("[^a-z]+"),
    || Val::str("𐐀"),
    || Val::str("[𐐀-𐐧]+"),
    || Val::tuple([Val::str("(?i)hello"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?i:h)ello"), Val::Int(0i64)]),
    || Val::str("(?-i:h)ello"),
    || Val::tuple([Val::str("(?x) a b # c\n c?"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?s).+"), Val::Int(0i64)]),
    || Val::tuple([Val::str(".+"), Val::Int(0i64)]),
    || Val::str(".+"),
    || p::native_attr(&p::re::module(), S::S),
    || Val::tuple([Val::str("(?m)^.*$"), Val::Int(0i64)]),
    || Val::str("a b[ ]c"),
    || p::native_attr(&p::re::module(), S::X),
    || Val::str("\\#\\ "),
    || Val::tuple([Val::str("(?a:\\w)+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?#note)a"), Val::Int(0i64)]),
    || Val::tuple([Val::str("\\x41|\\u00c0|\\U0001f600|\\101|\\0|\\n"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(((((((((((a)))))))))))\\11"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:(a)|(b)|(c))+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:(a)|b)*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("((a)|b)*?$"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?=a)*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:)*"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(|a)+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a|)+"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:a|(b))*\\1"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?!)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:x|y|z)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:ab|ac|ad)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:foo|foobar)$"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?<![\\w])(?:one|two)(?![\\w])"), Val::Int(0i64)]),
    || Val::tuple([Val::str("\\\\(?:frac|sqrt)(?:\\[[^\\]]*\\])?\\{"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(.)(.)(.)"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(a+)+$"), Val::Int(0i64)]),
    || Val::tuple([Val::str("(?:a|a)*?b"), Val::Int(0i64)]),
    || Val::str("("),
    || Val::str(")"),
    || Val::str("a)"),
    || Val::str("(a"),
    || Val::str("[a"),
    || Val::str("[a-"),
    || Val::str("a**"),
    || Val::str("*a"),
    || Val::str("+"),
    || Val::str("a{3,2}"),
    || Val::str("(?P<a>x)(?P<a>y)"),
    || Val::str("(?P<1>x)"),
    || Val::str("(?P<a"),
    || Val::str("(?P<>x)"),
    || Val::str("(?P=b)"),
    || Val::str("(?Px)"),
    || Val::str("(?<x)"),
    || Val::str("(?"),
    || Val::str("(?z)"),
    || Val::str("(?i"),
    || Val::str("a(?i)b"),
    || Val::str("(?i-i:a)"),
    || Val::str("(?-a:x)"),
    || Val::str("(?au:x)"),
    || Val::str("\\"),
    || Val::str("\\q"),
    || Val::str("[\\q]"),
    || Val::str("\\x1"),
    || Val::str("\\u12"),
    || Val::str("\\U00110000"),
    || Val::str("\\2"),
    || Val::str("(a\\1)"),
    || Val::str("(?<=a*)b"),
    || Val::str("(?<=(a)\\1)b"),
    || Val::str("[z-a]"),
    || Val::str("[\\d-z]"),
    || Val::str("(?(1)a|b|c)"),
    || Val::str("(?(0)a)"),
    || Val::str("(?(2)a)"),
    || Val::str("(?(x)a)"),
    || Val::str("\\400"),
    || Val::str("[\\400]"),
    || Val::str("(?#a"),
    || Val::str("x{99999999999}"),
    || Val::str("^*"),
    || Val::str("a\n("),
    || Val::str("(?>a"),
    || Val::str("(?=a"),
    || Val::str("(?iL)a"),
    || Val::str("(?L)"),
    || Val::str("(?-:a)"),
    || Val::str("(?i:"),
    || Val::str("(?:a)**"),
    || Val::str("\\8"),
    || Val::str("x"),
    || Val::str("\\1"),
    || Val::str("\\g<1>-\\g<0>"),
    || Val::str("\\g<n>"),
    || Val::str("\\\\"),
    || Val::str("\\n\\t"),
    || Val::str("\\0"),
    || Val::str("\\07"),
    || Val::str("\\101"),
    || Val::str("\\g<9>"),
    || Val::str("\\g<x>"),
    || Val::str("\\g<"),
    || Val::str("\\g"),
    || Val::str("\\g<>"),
    || Val::str("\\."),
    || Val::str("\\12"),
    || Val::str("[\\1]"),
    || Val::str("abAB01 _"),
    || Val::str("."),
    || Val::str("[ab]"),
    || Val::str("[^a]"),
    || Val::str("[a-c0-1]"),
    || Val::str("\\w"),
    || Val::str("\\d"),
    || Val::str("\\s"),
    || Val::str("\\W"),
    || Val::str("[^\\w]"),
    || Val::str("[\\s\\d]"),
    || Val::str("é"),
    || Val::str("[é-ü]"),
    || Val::str("\\b"),
    || Val::str("\\B"),
    || Val::str("\\A"),
    || Val::str("\\Z"),
    || Val::str("b"),
    || Val::str("(?:"),
    || Val::str("|"),
    || Val::str("(?="),
    || Val::str("(?!"),
    || Val::str("(?<="),
    || Val::str("(?<!"),
    || Val::str("(?>"),
    || Val::str("(?(1)"),
    || Val::str("*"),
    || Val::str("?"),
    || Val::str("*?"),
    || Val::str("+?"),
    || Val::str("??"),
    || Val::str("{2}"),
    || Val::str("{1,2}"),
    || Val::str("{0,2}?"),
    || Val::str("{2,}"),
    || Val::str("*+"),
    || Val::str("?+"),
    || p::native_attr(&p::re::module(), S::L),
    || p::native_attr(&p::re::module(), S::U),
    || Val::str("(?P<n>[a-z])(\\d)?"),
    || Val::str("a1 b c2"),
    || Val::str("-"),
    || Val::str("a1b"),
    || Val::str("aaa"),
    || Val::str("(,)"),
    || Val::str("a,b,c"),
    || Val::str("x*"),
    || Val::str("axbc"),
    || Val::str("--b7"),
    || Val::str("n"),
    || Val::str("z"),
    || Val::str("xa"),
    || Val::str("abc"),
    || Val::str("^a"),
    || Val::str("ba"),
    || Val::str("a$"),
    || Val::str("ab"),
    || Val::str("(?<=b)a"),
    || Val::str("a.b*c[d] é-_~#&\n"),
    || Val::bytes(b"a.b"),
    || Val::str("banana"),
    || Val::bytes(b"a"),
    || Val::bytes(b"(\x5cw+)-(\x5cd*)"),
    || Val::bytes(b"[\x5cx80-\x5cxff]+"),
    || Val::bytes(b"\x5cbobj\x5cb"),
    || Val::bytes(b"(?i)ABC"),
    || Val::bytes(b"(?s)<<(.*?)>>"),
    || Val::bytes(b"abc-12 obj \xff\xfe<<a\x0ab>>"),
    || Val::bytes(b""),
    || Val::bytes(b"[\x5cg<0>]"),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("tools/pyrs/checks/patterns.json"),
    || Val::str("utf-8"),
    || Val::str("aabbcAB01  _é\n"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["TEXTS", "CHOSEN", "WRONG", "SUBS", "show", "attempt", "use", "random_pattern", "run"];
pub fn show(mut m: Val) -> R {
    if m.is_none() {
        return Ok(Val::None);
    }
    return Ok(Val::tuple([
        p::call_method(&m, S::span, Args::default())?,
        p::call_method(&m, S::groups, Args::default())?,
        p::attr(&m, S::lastindex)?,
        p::attr(&m, S::lastgroup)?,
        p::attr(&m, S::regs)?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn show__v(a: &mut [Val]) -> R {
    show(std::mem::take(&mut a[0]))
}
static show__D: p::FnDef =
    p::FnDef { name: "show", qualname: "show", module: __NAME, params: &[(S::m, p::Kind::Normal)] };
pub fn show__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&show__D, show__v, vec![]))
}
pub fn attempt(mut f: Val) -> R {
    let mut e = Val::Unbound;
    let r2_: R<()> = 'try1_: {
        return Ok(p::t!('try1_, p::call(&f, Args::default())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if (e3_.matches(&__k(21))?
                || e3_.is(T::OverflowError)
                || e3_.is(T::ValueError)
                || e3_.is(T::IndexError)
                || e3_.is(T::TypeError))
            {
                e = e3_.val();
                return Ok({
                    let mut s4_ = String::new();
                    p::piece(&mut s4_, &p::attr(&Val::Class(p::class_of(&e)), S::__name__)?, ' ', "")?;
                    s4_.push_str(": ");
                    p::piece(&mut s4_, &e, ' ', "")?;
                    Val::str(s4_)
                });
            } else {
                return Err(e3_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn attempt__v(a: &mut [Val]) -> R {
    attempt(std::mem::take(&mut a[0]))
}
static attempt__D: p::FnDef =
    p::FnDef { name: "attempt", qualname: "attempt", module: __NAME, params: &[(S::f, p::Kind::Normal)] };
pub fn attempt__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&attempt__D, attempt__v, vec![]))
}
pub fn r#use(mut p_: Val, mut texts: Val) -> R {
    let mut t = Val::Unbound;
    let mut it5_ = p::iter(&texts)?;
    'l7_: while let Some(t6_) = it5_.next()? {
        t = t6_;
        p::builtins::print(Args::from([
            show(p::call_method(&p_, S::search, Args::from([t.clone()]))?)?,
            show(p::call_method(&p_, S::r#match, Args::from([t.clone()]))?)?,
            show(p::call_method(&p_, S::fullmatch, Args::from([t.clone()]))?)?,
            {
                let mut v8_: Vec<Val> = vec![];
                let mut it9_ = p::iter(&p::call_method(&p_, S::finditer, Args::from([t.clone()]))?)?;
                while let Some(t10_) = it9_.next()? {
                    let mut m = Val::Unbound;
                    m = t10_;
                    v8_.push(p::call_method(&m, S::span, Args::default())?);
                }
                Val::list(v8_)
            },
            p::call_method(&p_, S::split, Args::from([t.clone()]))?,
            p::call_method(&p_, S::sub, Args::from([__k(22), t.clone()]))?,
            p::call_method(&p_, S::findall, Args::from([t.clone()]))?,
        ]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn use__v(a: &mut [Val]) -> R {
    r#use(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static use__D: p::FnDef = p::FnDef {
    name: "use",
    qualname: "use",
    module: __NAME,
    params: &[(S::p, p::Kind::Normal), (S::texts, p::Kind::Normal)],
};
pub fn use__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&use__D, use__v, vec![]))
}
pub fn random_pattern(mut next_int: Val, mut depth: Val) -> R {
    let mut out = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut k = Val::Unbound;
    let mut piece = Val::Unbound;
    out = __k(0);
    let mut it11_ = p::range_iter(&[p::add(1i64, &p::call(&next_int, Args::from([Val::Int(3i64)]))?)?])?;
    'l13_: while let Some(t12_) = it11_.next()? {
        __ = t12_;
        k = p::call(&next_int, Args::from([Val::Int((if p::lt(&depth, 3i64)? { 16i64 } else { 8i64 }))]))?;
        if p::lt(&k, 4i64)? {
            piece = p::getitem(&__k(188), &p::call(&next_int, Args::from([Val::Int(8i64)]))?)?;
        } else {
            if p::eq(&k, 4i64)? {
                piece = __k(189);
            } else {
                if p::eq(&k, 5i64)? {
                    piece = p::getitem(
                        &Val::list(vec![
                            __k(190),
                            __k(191),
                            __k(192),
                            __k(193),
                            __k(194),
                            __k(195),
                            __k(196),
                            __k(197),
                            __k(198),
                            __k(199),
                            __k(200),
                        ]),
                        &p::call(&next_int, Args::from([Val::Int(11i64)]))?,
                    )?;
                } else {
                    if p::eq(&k, 6i64)? {
                        piece = p::getitem(
                            &Val::list(vec![__k(32), __k(34), __k(201), __k(202), __k(203), __k(204)]),
                            &p::call(&next_int, Args::from([Val::Int(6i64)]))?,
                        )?;
                    } else {
                        if p::eq(&k, 7i64)? {
                            piece = (if p::truthy(&p::call(&next_int, Args::from([Val::Int(2i64)]))?)? {
                                __k(172)
                            } else {
                                __k(205)
                            });
                        } else {
                            if p::lt(&k, 11i64)? {
                                piece = p::add(
                                    &p::add(&__k(117), &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?)?,
                                    &__k(118),
                                )?;
                            } else {
                                if p::eq(&k, 11i64)? {
                                    piece = p::add(
                                        &p::add(
                                            &p::add(
                                                &p::add(
                                                    &__k(206),
                                                    &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                                )?,
                                                &__k(207),
                                            )?,
                                            &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                        )?,
                                        &__k(118),
                                    )?;
                                } else {
                                    if p::eq(&k, 12i64)? {
                                        piece = p::add(
                                            &p::add(
                                                &p::add(
                                                    &p::add(
                                                        &__k(117),
                                                        &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                                    )?,
                                                    &__k(207),
                                                )?,
                                                &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                            )?,
                                            &__k(118),
                                        )?;
                                    } else {
                                        if p::eq(&k, 13i64)? {
                                            piece = p::add(
                                                &p::add(
                                                    &p::getitem(
                                                        &Val::list(vec![
                                                            __k(208),
                                                            __k(209),
                                                            __k(210),
                                                            __k(211),
                                                            __k(212),
                                                        ]),
                                                        &p::call(&next_int, Args::from([Val::Int(5i64)]))?,
                                                    )?,
                                                    &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                                )?,
                                                &__k(118),
                                            )?;
                                        } else {
                                            if p::eq(&k, 14i64)? {
                                                piece = p::add(
                                                    &p::add(
                                                        &__k(168),
                                                        &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                                    )?,
                                                    &__k(118),
                                                )?;
                                            } else {
                                                piece = p::add(
                                                    &p::add(
                                                        &p::add(
                                                            &p::add(
                                                                &__k(213),
                                                                &random_pattern(
                                                                    next_int.clone(),
                                                                    p::add(&depth, 1i64)?,
                                                                )?,
                                                            )?,
                                                            &__k(207),
                                                        )?,
                                                        &random_pattern(next_int.clone(), p::add(&depth, 1i64)?)?,
                                                    )?,
                                                    &__k(118),
                                                )?;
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
        if p::eq(&p::call(&next_int, Args::from([Val::Int(3i64)]))?, 0i64)? {
            p::augment(
                p::Op::Add,
                &mut piece,
                p::getitem(
                    &Val::list(vec![
                        __k(214),
                        __k(125),
                        __k(215),
                        __k(216),
                        __k(217),
                        __k(218),
                        __k(219),
                        __k(220),
                        __k(221),
                        __k(222),
                        __k(223),
                        __k(224),
                    ]),
                    &p::call(&next_int, Args::from([Val::Int(12i64)]))?,
                )?,
            )?;
        }
        p::augment(p::Op::Add, &mut out, piece.clone())?;
    }
    return Ok(out.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn random_pattern__v(a: &mut [Val]) -> R {
    random_pattern(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static random_pattern__D: p::FnDef = p::FnDef {
    name: "random_pattern",
    qualname: "random_pattern",
    module: __NAME,
    params: &[(S::next_int, p::Kind::Normal), (S::depth, p::Kind::Normal)],
};
pub fn random_pattern__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&random_pattern__D, random_pattern__v, vec![Val::Unbound, Val::Int(0i64)]))
}
static run_lambda_22__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_26__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_30__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_31__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_32(mut m: Val) -> R {
    Ok(p::add(&p::call_method(&p::at(&m, 1i64)?, S::upper, Args::default())?, &{
        let t33_ = p::call_method(&m, S::group, Args::from([Val::Int(2i64)]))?;
        if !p::truthy(&t33_)? { __k(229) } else { t33_ }
    })?)
}
fn run_lambda_32__v(a: &mut [Val]) -> R {
    run_lambda_32(std::mem::take(&mut a[0]))
}
static run_lambda_32__D: p::FnDef = p::FnDef {
    name: "<lambda>",
    qualname: "run.<locals>.<lambda>",
    module: __NAME,
    params: &[(S::m, p::Kind::Normal)],
};
static run_lambda_34__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_lambda_35__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_36() -> R {
    Ok(p::re::search(Args::from([__k(1), Val::None]))?)
}
fn run_lambda_36__v(a: &mut [Val]) -> R {
    run_lambda_36()
}
static run_lambda_36__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_37() -> R {
    Ok(p::re::search(Args::from([__k(1), __k(249)]))?)
}
fn run_lambda_37__v(a: &mut [Val]) -> R {
    run_lambda_37()
}
static run_lambda_37__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run_lambda_38() -> R {
    Ok(p::re::search(Args::from([__k(249), __k(1)]))?)
}
fn run_lambda_38__v(a: &mut [Val]) -> R {
    run_lambda_38()
}
static run_lambda_38__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
static run_next_int_54__D: p::FnDef = p::FnDef {
    name: "next_int",
    qualname: "run.<locals>.next_int",
    module: __NAME,
    params: &[(S::n, p::Kind::Normal)],
};
static run_lambda_58__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "run.<locals>.<lambda>", module: __NAME, params: &[] };
pub fn run() -> R {
    let source = p::Cell::empty();
    let flags = p::Cell::empty();
    let p_ = p::Cell::empty();
    let r = p::Cell::empty();
    let mut m = Val::Unbound;
    let mut q = Val::Unbound;
    let mut t = Val::Unbound;
    let mut f = Val::Unbound;
    let mut patterns = Val::Unbound;
    let seed = p::Cell::empty();
    let mut next_int = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut it14_ = p::iter(&__g(1)?)?;
    'l16_: while let Some(t15_) = it14_.next()? {
        let [t17_, t18_] = p::unpack::<2>(&t15_)?;
        source.set(t17_);
        flags.set(t18_);
        p_.set(p::re::compile(Args::from([source.get("source")?, flags.get("flags")?]))?);
        p::builtins::print(Args::from([
            p_.get("p")?,
            p::attr(&p_.get("p")?, S::flags)?,
            p::attr(&p_.get("p")?, S::groups)?,
            p::construct(T::Dict, Args::from([p::attr(&p_.get("p")?, S::groupindex)?]))?,
        ]))?;
        r#use(p_.get("p")?, __g(0)?)?;
    }
    let mut it19_ = p::iter(&__g(2)?)?;
    'l21_: while let Some(t20_) = it19_.next()? {
        source.set(t20_);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&source.get("source")?)?),
            attempt({
                let source = source.clone();
                p::Func::closure(
                    &run_lambda_22__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut source = source.clone();
                        Ok(p::re::compile(Args::from([source.get("source")?]))?)
                    },
                    vec![],
                )
            })?,
        ]))?;
    }
    let mut it23_ = p::iter(&Val::tuple([__k(225), p::bitor(&__k(63), &__k(226))?]))?;
    'l25_: while let Some(t24_) = it23_.next()? {
        flags.set(t24_);
        p::builtins::print(Args::from([attempt({
            let flags = flags.clone();
            p::Func::closure(
                &run_lambda_26__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut flags = flags.clone();
                    Ok(p::re::compile(Args::from([__k(1), flags.get("flags")?]))?)
                },
                vec![],
            )
        })?]))?;
    }
    p_.set(p::re::compile(Args::from([__k(227)]))?);
    let mut it27_ = p::iter(&__g(3)?)?;
    'l29_: while let Some(t28_) = it27_.next()? {
        r.set(t28_);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&r.get("r")?)?),
            attempt({
                let p_ = p_.clone();
                let r = r.clone();
                p::Func::closure(
                    &run_lambda_30__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut p_ = p_.clone();
                        let mut r = r.clone();
                        Ok(p::call_method(&p_.get("p")?, S::sub, Args::from([r.get("r")?, __k(228)]))?)
                    },
                    vec![],
                )
            })?,
            attempt({
                let p_ = p_.clone();
                let r = r.clone();
                p::Func::closure(
                    &run_lambda_31__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut p_ = p_.clone();
                        let mut r = r.clone();
                        Ok(p::call_method(
                            &p::call_method(&p_.get("p")?, S::search, Args::from([__k(205)]))?,
                            S::expand,
                            Args::from([r.get("r")?]),
                        )?)
                    },
                    vec![],
                )
            })?,
        ]))?;
    }
    p::builtins::print(Args::from([
        p::call_method(
            &p_.get("p")?,
            S::sub,
            Args::from([p::Func::plain(&run_lambda_32__D, run_lambda_32__v, vec![]), __k(228)])
                .with(S::count, Val::Int(2i64)),
        )?,
        p::call_method(&p_.get("p")?, S::subn, Args::from([__k(0), __k(230)]))?,
        p::re::sub(Args::from([__k(1), __k(205), __k(231), Val::Int(2i64)]))?,
        p::re::split(Args::from([__k(232), __k(233)]).with(S::maxsplit, Val::Int(1i64)))?,
        p::re::split(Args::from([__k(234), __k(235)]))?,
    ]))?;
    m = p::call_method(&p_.get("p")?, S::search, Args::from([__k(236), Val::Int(1i64)]))?;
    p::builtins::print(Args::from([
        m.clone(),
        p::attr(&m, S::string)?,
        p::attr(&m, S::pos)?,
        p::attr(&m, S::endpos)?,
        p::getitem(&m, &__k(237))?,
        p::at(&m, 2i64)?,
        p::call_method(&m, S::group, Args::from([__k(237), Val::Int(2i64)]))?,
        p::call_method(&m, S::groupdict, Args::default())?,
        p::call_method(&m, S::start, Args::from([__k(237)]))?,
        p::call_method(&m, S::end, Args::from([Val::Int(2i64)]))?,
        p::call_method(&m, S::span, Args::default())?,
        attempt({
            let m = m.clone();
            p::Func::closure(
                &run_lambda_34__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut m = m.clone();
                    Ok(p::call_method(&m, S::group, Args::from([Val::Int(5i64)]))?)
                },
                vec![],
            )
        })?,
        attempt({
            let m = m.clone();
            p::Func::closure(
                &run_lambda_35__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut m = m.clone();
                    Ok(p::call_method(&m, S::group, Args::from([__k(238)]))?)
                },
                vec![],
            )
        })?,
    ]))?;
    p::builtins::print(Args::from([
        p::call_method(&p_.get("p")?, S::r#match, Args::from([__k(239), Val::Int(1i64)]))?,
        p::call_method(&p_.get("p")?, S::search, Args::from([__k(240), Val::Int(1i64), Val::Int(2i64)]))?,
        p::call_method(&p::re::compile(Args::from([__k(241)]))?, S::search, Args::from([__k(242), Val::Int(1i64)]))?,
        p::call_method(
            &p::re::compile(Args::from([__k(243)]))?,
            S::search,
            Args::from([__k(244), Val::Int(0i64), Val::Int(1i64)]),
        )?,
        p::call_method(&p::re::compile(Args::from([__k(245)]))?, S::r#match, Args::from([__k(242), Val::Int(1i64)]))?,
    ]))?;
    p::builtins::print(Args::from([
        p::re::escape(Args::from([__k(246)]))?,
        p::re::escape(Args::from([__k(247)]))?,
        p::re::findall(Args::from([__k(1), __k(248)]).with(S::flags, __k(40)))?,
        attempt(p::Func::plain(&run_lambda_36__D, run_lambda_36__v, vec![]))?,
        attempt(p::Func::plain(&run_lambda_37__D, run_lambda_37__v, vec![]))?,
        attempt(p::Func::plain(&run_lambda_38__D, run_lambda_38__v, vec![]))?,
    ]))?;
    let mut it39_ = p::iter(&Val::tuple([__k(250), __k(251), __k(252), __k(253), __k(254)]))?;
    'l41_: while let Some(t40_) = it39_.next()? {
        source.set(t40_);
        q = p::re::compile(Args::from([source.get("source")?]))?;
        let mut it42_ = p::iter(&Val::tuple([__k(255), __k(256)]))?;
        'l44_: while let Some(t43_) = it42_.next()? {
            t = t43_;
            p::builtins::print(Args::from([
                q.clone(),
                show(p::call_method(&q, S::search, Args::from([t.clone()]))?)?,
                p::call_method(&q, S::findall, Args::from([t.clone()]))?,
                p::call_method(&q, S::split, Args::from([t.clone()]))?,
                p::call_method(&q, S::sub, Args::from([__k(257), t.clone()]))?,
            ]))?;
        }
    }
    let cm45_ = p::call(&__k(258), Args::from([__k(259)]).with(S::encoding, __k(260)))?;
    let t48_ = p::enter(&cm45_)?;
    let f47_ = 'fin46_: {
        f = t48_;
        patterns = p::f!('fin46_, p::json::load(Args::from([f.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm45_, f47_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    let mut it49_ = p::iter(&patterns)?;
    'l51_: while let Some(t50_) = it49_.next()? {
        let [t52_, t53_] = p::unpack::<2>(&t50_)?;
        source.set(t52_);
        flags.set(t53_);
        p_.set(p::re::compile(Args::from([source.get("source")?, flags.get("flags")?]))?);
        p::builtins::print(Args::from([
            Val::Str(p::repr(&source.get("source")?)?),
            p::attr(&p_.get("p")?, S::groups)?,
            p::construct(T::Dict, Args::from([p::attr(&p_.get("p")?, S::groupindex)?]))?,
        ]))?;
        r#use(p_.get("p")?, p::slice(&__g(0)?, &Val::Int(3i64), &Val::None, &Val::None)?)?;
    }
    seed.set(Val::Int(7i64));
    next_int = {
        let seed = seed.clone();
        p::Func::closure(
            &run_next_int_54__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut seed = seed.clone();
                let mut n = std::mem::take(&mut a__[0]);
                seed.set(p::modulo(&p::add(&p::mul(&seed.get("seed")?, 1103515245i64)?, 12345i64)?, 2147483648i64)?);
                return Ok(p::modulo(&p::shr(&seed.get("seed")?, 16i64)?, &n)?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let mut it55_ = p::range_iter(&[Val::Int(4000i64)])?;
    'l57_: while let Some(t56_) = it55_.next()? {
        __ = t56_;
        source.set(random_pattern(next_int.clone(), Val::Int(0i64))?);
        p_.set(attempt({
            let source = source.clone();
            p::Func::closure(
                &run_lambda_58__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut source = source.clone();
                    Ok(p::re::compile(Args::from([source.get("source")?]))?)
                },
                vec![],
            )
        })?);
        if p::is_a(&p_.get("p")?, T::Str) {
            p::builtins::print(Args::from([Val::Str(p::repr(&source.get("source")?)?), p_.get("p")?]))?;
            continue 'l57_;
        }
        t = p::call_method(
            &__k(0),
            S::join,
            Args::from([Val::list({
                let mut v59_: Vec<Val> = vec![];
                let mut it60_ = p::range_iter(&[p::call(&next_int, Args::from([Val::Int(12i64)]))?])?;
                while let Some(t61_) = it60_.next()? {
                    let mut __ = Val::Unbound;
                    __ = t61_;
                    v59_.push(p::getitem(&__k(261), &p::call(&next_int, Args::from([Val::Int(14i64)]))?)?);
                }
                v59_
            })]),
        )?;
        p::builtins::print(Args::from([
            Val::Str(p::repr(&source.get("source")?)?),
            Val::Str(p::repr(&t)?),
            show(p::call_method(&p_.get("p")?, S::search, Args::from([t.clone()]))?)?,
            show(p::call_method(&p_.get("p")?, S::fullmatch, Args::from([t.clone()]))?)?,
            {
                let mut v62_: Vec<Val> = vec![];
                let mut it63_ = p::iter(&p::call_method(&p_.get("p")?, S::finditer, Args::from([t.clone()]))?)?;
                while let Some(t64_) = it63_.next()? {
                    let mut m = Val::Unbound;
                    m = t64_;
                    v62_.push(show(m.clone())?);
                }
                Val::list(v62_)
            },
            p::call_method(&p_.get("p")?, S::split, Args::from([t.clone()]))?,
        ]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn run__v(a: &mut [Val]) -> R {
    run()
}
static run__D: p::FnDef = p::FnDef { name: "run", qualname: "run", module: __NAME, params: &[] };
pub fn run__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&run__D, run__v, vec![]))
}
