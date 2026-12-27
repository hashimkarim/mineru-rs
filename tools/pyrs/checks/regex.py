"""Regular expressions: chosen cases, the patterns of the ported packages, and random ones."""

import json
import re

TEXTS = [
    "", "a", "aab", "Hello, World 123 foo_bar", "  x = 3.14e-10; y=-2\n\tz", "one two  two three three", "ÀÉ straße İstanbul ſ K ıi",
    "\\frac{a}{b} + \\sqrt[3]{x^2} \\begin{matrix} 1 & 2 \\\\ 3 & 4 \\end{matrix}", "<table><tr><td colspan='2'>x</td></tr></table>",
    "图 1-2: 测试。Fig. 3a， 第3章（一）", "a@b.com http://x.org/?q=1&r=%20#frag", "line1\nline2\r\nline3\n", "1. item\n2) item\n(3) x\n• bullet",
    "$x_i$ and $$E=mc^2$$ [12, 13] {a,b}", "abababab", "aaaaaaaaaaaaab", "\u0663\u0664 \u00b2 \u2160 ①", "((a)(b))", "\x1c\x85\xa0 tab\tend ", "ISBN 978-3-16-148410-0 2024-01-05T10:00:00Z", "𝐀𝐁 𐐀𐐨 \U0001f600",
]


def show(m):
    if m is None:
        return None
    return (m.span(), m.groups(), m.lastindex, m.lastgroup, m.regs)


def attempt(f):
    try:
        return f()
    except (re.error, OverflowError, ValueError, IndexError, TypeError) as e:
        return f"{type(e).__name__}: {e}"


def use(p, texts):
    for t in texts:
        print(show(p.search(t)), show(p.match(t)), show(p.fullmatch(t)), [m.span() for m in p.finditer(t)], p.split(t), p.sub("<\\g<0>>", t), p.findall(t))


CHOSEN = [
    ("(a)|b", 0), ("(?:a|ab)(?:c|bcd)*", 0), ("(a*)*", 0), ("(a*)+b", 0), ("(?:a?)*?b", 0), ("(a|b)*?c|(ab)+", 0), ("x*", 0), ("\\b", 0), ("\\B", 0), ("^", re.M), ("$", re.M), ("$", 0), ("\\Z", 0),
    ("(?P<q>['\"])(?P<v>.*?)(?P=q)", 0), ("(\\w+)\\s+\\1", 0), ("(\\w+)\\s+\\1", re.I), ("(?<=a)b", 0), ("(?<!a)b", 0), ("(?<=\\d{2})\\D", 0), ("a(?=b)", 0), ("a(?!b)", 0), ("(?=(a+))a*b\\1", 0),
    ("(?>a+)b", 0), ("a++b", 0), ("a*+a", 0), ("(?:ab)++", 0), ("(?:ab)?+a", 0), ("a{2,3}", 0), ("a{2,3}?", 0), ("a{,2}", 0), ("a{2,}", 0), ("a{x}", 0), ("a{}", 0), ("{", 0), ("(a)?(?(1)b|c)", 0), ("(?P<x>a)?(?(x)b)", 0),
    ("[^\\W\\d_]+", 0), ("[^\\W\\d_]+", re.A), ("\\d+", 0), ("\\d+", re.A), ("\\s+", 0), ("\\s+", re.A), ("[]a]", 0), ("[^]a]", 0), ("[a-]", 0), ("[-a]", 0), ("[\\w-]+", 0), ("[a\\-z]", 0), ("straSSe|STRASSE|straße", re.I), ("i", re.I), ("İ", re.I), ("ı", re.I), ("k", re.I), ("S", re.I), ("[a-z]+", re.I), ("[a-z]+", re.I | re.A), ("[^a-z]+", re.I), ("𐐀", re.I), ("[𐐀-𐐧]+", re.I),
    ("(?i)hello", 0), ("(?i:h)ello", 0), ("(?-i:h)ello", re.I), ("(?x) a b # c\n c?", 0), ("(?s).+", 0), (".+", 0), (".+", re.S), ("(?m)^.*$", 0), ("a b[ ]c", re.X), ("\\#\\ ", re.X), ("(?a:\\w)+", 0), ("(?#note)a", 0),
    ("\\x41|\\u00c0|\\U0001f600|\\101|\\0|\\n", 0), ("(((((((((((a)))))))))))\\11", 0), ("(?:(a)|(b)|(c))+", 0), ("(?:(a)|b)*", 0), ("((a)|b)*?$", 0), ("(?=a)*", 0), ("(?:)*", 0), ("(|a)+", 0), ("(a|)+", 0), ("(?:a|(b))*\\1", 0),
    ("(?!)", 0), ("(?:x|y|z)", 0), ("(?:ab|ac|ad)", 0), ("(?:foo|foobar)$", 0), ("(?<![\\w])(?:one|two)(?![\\w])", 0), ("\\\\(?:frac|sqrt)(?:\\[[^\\]]*\\])?\\{", 0), ("(.)(.)(.)", 0), ("(a+)+$", 0), ("(?:a|a)*?b", 0),
]
WRONG = [
    "(", ")", "a)", "(a", "[a", "[a-", "a**", "*a", "+", "a{3,2}", "(?P<a>x)(?P<a>y)", "(?P<1>x)", "(?P<a", "(?P<>x)", "(?P=b)", "(?Px)", "(?<x)", "(?", "(?z)", "(?i", "a(?i)b", "(?i-i:a)", "(?-a:x)", "(?au:x)", "\\", "\\q", "[\\q]", "\\x1", "\\u12", "\\U00110000",
    "\\2", "(a\\1)", "(?<=a*)b", "(?<=(a)\\1)b", "[z-a]", "[\\d-z]", "(?(1)a|b|c)", "(?(0)a)", "(?(2)a)", "(?(x)a)", "\\400", "[\\400]", "(?#a", "x{99999999999}", "^*", "a\n(", "(?>a", "(?=a", "(?iL)a", "(?L)", "(?-:a)", "(?i:", "(?:a)**", "\\8",
]
SUBS = ["", "x", "\\1", "\\g<1>-\\g<0>", "\\g<n>", "\\\\", "\\n\\t", "\\0", "\\07", "\\101", "\\2", "\\g<9>", "\\g<x>", "\\g<", "\\g", "\\g<>", "\\q", "\\.", "\\", "\\12", "[\\1]"]


def random_pattern(next_int, depth=0):
    out = ""
    for _ in range(1 + next_int(3)):
        k = next_int(16 if depth < 3 else 8)
        if k < 4:
            piece = "abAB01 _"[next_int(8)]
        elif k == 4:
            piece = "."
        elif k == 5:
            piece = ["[ab]", "[^a]", "[a-c0-1]", "\\w", "\\d", "\\s", "\\W", "[^\\w]", "[\\s\\d]", "é", "[é-ü]"][next_int(11)]
        elif k == 6:
            piece = ["^", "$", "\\b", "\\B", "\\A", "\\Z"][next_int(6)]
        elif k == 7:
            piece = "\\1" if next_int(2) else "b"
        elif k < 11:
            piece = "(" + random_pattern(next_int, depth + 1) + ")"
        elif k == 11:
            piece = "(?:" + random_pattern(next_int, depth + 1) + "|" + random_pattern(next_int, depth + 1) + ")"
        elif k == 12:
            piece = "(" + random_pattern(next_int, depth + 1) + "|" + random_pattern(next_int, depth + 1) + ")"
        elif k == 13:
            piece = ["(?=", "(?!", "(?<=", "(?<!", "(?>"][next_int(5)] + random_pattern(next_int, depth + 1) + ")"
        elif k == 14:
            piece = "(?i:" + random_pattern(next_int, depth + 1) + ")"
        else:
            piece = "(?(1)" + random_pattern(next_int, depth + 1) + "|" + random_pattern(next_int, depth + 1) + ")"
        if next_int(3) == 0:
            piece += ["*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,2}?", "{2,}", "*+", "?+"][next_int(12)]
        out += piece
    return out


def run():
    for source, flags in CHOSEN:
        p = re.compile(source, flags)
        print(p, p.flags, p.groups, dict(p.groupindex))
        use(p, TEXTS)
    for source in WRONG:
        print(repr(source), attempt(lambda: re.compile(source)))
    for flags in (re.L, re.A | re.U):
        print(attempt(lambda: re.compile("a", flags)))
    p = re.compile("(?P<n>[a-z])(\\d)?")
    for r in SUBS:
        print(repr(r), attempt(lambda: p.sub(r, "a1 b c2")), attempt(lambda: p.search("b").expand(r)))
    print(p.sub(lambda m: m[1].upper() + (m.group(2) or "-"), "a1 b c2", count=2), p.subn("", "a1b"), re.sub("a", "b", "aaa", 2), re.split("(,)", "a,b,c", maxsplit=1), re.split("x*", "axbc"))
    m = p.search("--b7", 1)
    print(m, m.string, m.pos, m.endpos, m["n"], m[2], m.group("n", 2), m.groupdict(), m.start("n"), m.end(2), m.span(), attempt(lambda: m.group(5)), attempt(lambda: m.group("z")))
    print(p.match("xa", 1), p.search("abc", 1, 2), re.compile("^a").search("ba", 1), re.compile("a$").search("ab", 0, 1), re.compile("(?<=b)a").match("ba", 1))
    print(re.escape("a.b*c[d] é-_~#&\n"), re.escape(b"a.b"), re.findall("a", "banana", flags=re.I), attempt(lambda: re.search("a", None)), attempt(lambda: re.search("a", b"a")), attempt(lambda: re.search(b"a", "a")))
    for source in (b"(\\w+)-(\\d*)", b"[\\x80-\\xff]+", b"\\bobj\\b", b"(?i)ABC", b"(?s)<<(.*?)>>"):
        q = re.compile(source)
        for t in (b"abc-12 obj \xff\xfe<<a\nb>>", b""):
            print(q, show(q.search(t)), q.findall(t), q.split(t), q.sub(b"[\\g<0>]", t))
    with open("tools/pyrs/checks/patterns.json", encoding="utf-8") as f:
        patterns = json.load(f)
    for source, flags in patterns:
        p = re.compile(source, flags)
        print(repr(source), p.groups, dict(p.groupindex))
        use(p, TEXTS[3:])
    seed = 7

    def next_int(n):
        nonlocal seed
        seed = (seed * 1103515245 + 12345) % 2**31
        return (seed >> 16) % n

    for _ in range(4000):
        source = random_pattern(next_int)
        p = attempt(lambda: re.compile(source))
        if isinstance(p, str):
            print(repr(source), p)
            continue
        t = "".join("aabbcAB01  _é\n"[next_int(14)] for _ in range(next_int(12)))
        print(repr(source), repr(t), show(p.search(t)), show(p.fullmatch(t)), [show(m) for m in p.finditer(t)], p.split(t))
