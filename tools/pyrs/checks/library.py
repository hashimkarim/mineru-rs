"""Modules of the standard library over many small cases."""

import calendar
import datetime
import difflib
import hashlib
import html
import html.parser
import ipaddress
import os
import pathlib
import posixpath
import struct
import textwrap
import time
import urllib.parse
import uuid
import zlib
from decimal import ROUND_HALF_UP, Decimal, InvalidOperation, localcontext
from fractions import Fraction

# The two programs run at the same time.
TMP = f"target/check-tmp-{os.getpid()}"


def attempt(f, *args, **kw):
    try:
        return repr(f(*args, **kw))
    except Exception as e:
        return f"{type(e).__name__}: {e}"


class Tags(html.parser.HTMLParser):
    def __init__(self, **kw):
        super().__init__(**kw)
        self.seen = []

    def handle_starttag(self, tag, attrs):
        self.seen.append(("start", tag, attrs, self.getpos(), self.get_starttag_text()))

    def handle_startendtag(self, tag, attrs):
        self.seen.append(("both", tag, attrs))

    def handle_endtag(self, tag):
        self.seen.append(("end", tag))

    def handle_data(self, data):
        self.seen.append(("data", data))

    def handle_entityref(self, name):
        self.seen.append(("entity", name))

    def handle_charref(self, name):
        self.seen.append(("char", name))

    def handle_comment(self, data):
        self.seen.append(("comment", data))

    def handle_decl(self, decl):
        self.seen.append(("decl", decl))

    def handle_pi(self, data):
        self.seen.append(("pi", data))

    def unknown_decl(self, data):
        self.seen.append(("unknown", data))


PAGES = [
    "<p class=a id='b' c=\"d &amp; e\" f>x &lt; y &copy &#65;&#x42; &nosuch; &amp</p>", "<br/><img src=x/>text<!-- c --><!DOCTYPE html><?php x ?>", "<a href='x>y'>1 < 2 <3> </a", "<script>if (a<b) '</p>'</script><style>x</style>", "<![CDATA[x]]><![if x]>", "<", "a<b c", "</>x</p x>", "<p/ a=1 b = 2>", "<table><tr><td>1<td>2</table>", "&#0;&#128;&#xD800;&#1114112;",
]
URLS = ["http://u:p@h.com:80/a/b;c?q=1&r=%20#f", "//h/p", "a/b?c", "?q", "#f", "", "mailto:a@b", "HTTP://H/%7e", "file:///x y", "http://[::1]:8/x", "http://h:x/", "a:b:c", "/a//b/../c/./d", "data:text/plain;base64,xx", "http://h?x=/#/y", "\x00http://x\n/y"]
PATHS = ["", ".", "/", "//", "///a", "a/b/c.txt", "/a/./b/../c/", "../x", "a//b", "~/x", ".bashrc", "a.tar.gz", "a/.b.c", "x.", "/a/b/"]


def run():
    for fmt in ["<IHB", ">hhl", "<4sI2x", "=qQ", "bB?", "@bI", "<f", ">d", "3s", "5p", "<e", "", "<2H3B", "!I", "n", "<x"]:
        size = attempt(struct.calcsize, fmt)
        data = bytes(range(130, 170))
        print(fmt, size, attempt(struct.unpack_from, fmt, data), attempt(struct.unpack_from, fmt, data, 3), attempt(struct.unpack_from, fmt, data, -4), attempt(struct.unpack, fmt, data), attempt(lambda: list(struct.iter_unpack(fmt, data[:24]))))
    for fmt, args in [("<IHB", (1, 2, 3)), ("<B", (256,)), ("<b", (-129,)), ("<H", (-1,)), ("<h", (40000,)), ("<I", (2**32,)), ("<i", (2**31,)), ("<Q", (2**64,)), ("<q", (2**63,)), ("<f", (1.1,)), (">d", (0.1,)), ("4s", (b"ab",)), ("4s", ("ab",)), ("5p", (b"abcdefgh",)), ("c", (b"x",)), ("c", (b"xy",)), ("?", ([],)), ("<I", (1.5,)), ("<I", ()), ("<II", (1,)), ("Z", (1,)), ("<f", ("x",)), ("3", ())]:
        print(fmt, args, attempt(struct.pack, fmt, *args))
    text = b"".join(b"line %d of some text %d\n" % (i, i * i % 97) for i in range(400))
    for level in range(-1, 10):
        for bits in (15, -15, 31, 9):
            c = zlib.compressobj(level, zlib.DEFLATED, bits)
            made = c.compress(text[:3000]) + c.compress(text[3000:]) + c.flush()
            print(level, bits, len(made), hashlib.sha256(made).hexdigest(), zlib.decompress(made, bits) == text)
    made = zlib.compress(text)
    d = zlib.decompressobj()
    print(hashlib.md5(made).hexdigest(), d.decompress(made + b"rest", 50), d.unconsumed_tail[:9], d.eof, len(d.flush()), d.unused_data, d.eof, zlib.crc32(text), zlib.adler32(text), zlib.crc32(b"a", 5))
    print(attempt(zlib.decompress, b"abc"), attempt(zlib.decompress, made[:50]), attempt(zlib.decompress, b""), attempt(lambda: zlib.decompressobj().decompress(b"xyz")), attempt(lambda: zlib.decompressobj(-15).decompress(b"\xff\xff")), attempt(lambda: zlib.decompressobj(47).decompress(made)[:9]))
    h = hashlib.sha1(b"a")
    h.update(b"b")
    print(h.hexdigest(), h.digest_size, h.name, h.copy().digest() == h.digest(), hashlib.new("sha512", b"x").hexdigest(), attempt(hashlib.sha256, "x"))
    for t in PAGES:
        for convert in (True, False):
            p = Tags(convert_charrefs=convert)
            p.feed(t)
            before = len(p.seen)
            p.close()
            print(repr(t), before, p.seen)
        print(html.escape(t), html.escape(t, quote=False), html.unescape(t))
    for u in URLS:
        print(repr(u), attempt(urllib.parse.urlsplit, u), attempt(urllib.parse.urlparse, u), attempt(lambda: urllib.parse.urlsplit(u).port), attempt(lambda: urllib.parse.urlsplit(u).hostname), attempt(lambda: urllib.parse.urlsplit(u).geturl()), attempt(urllib.parse.urldefrag, u))
        for v in URLS:
            print(attempt(urllib.parse.urljoin, u, v), end=" ")
        print(urllib.parse.quote(u), urllib.parse.quote(u, safe=""), urllib.parse.unquote(u), urllib.parse.quote_plus(u))
    print(urllib.parse.parse_qs("a=1&b=2&a=3&c="), urllib.parse.parse_qsl("a=%C3%A9&b", keep_blank_values=True), urllib.parse.urlencode({"a": "é b", "c": [1, 2]}, doseq=True), urllib.parse.unquote("%E6%B1%89%ff%zz"), urllib.parse.unquote_to_bytes("%41b"), urllib.parse.urlunsplit(("http", "h", "/p", "q", "f")))
    for a in PATHS:
        p = pathlib.PurePosixPath(a)
        print(repr(a), posixpath.normpath(a), posixpath.split(a), posixpath.splitext(a), posixpath.dirname(a), posixpath.basename(a), posixpath.isabs(a), p, p.parts, p.name, p.stem, p.suffix, p.suffixes, p.parent, list(map(str, p.parents)), p.as_posix(), p.is_absolute(), attempt(p.with_suffix, ".x"), attempt(p.with_name, "n"))
        for b in PATHS:
            print(posixpath.join(a, b), pathlib.PurePosixPath(a, b), attempt(lambda: posixpath.relpath(a, b) if a and b and "." != a[0] != "~" else ""), pathlib.PurePosixPath(a) == pathlib.PurePosixPath(b), attempt(pathlib.PurePosixPath(a).relative_to, b), end=" ")
        print()
    print(pathlib.PurePosixPath("a/b.txt").match("*.txt"), pathlib.PurePosixPath("a") / "b", repr(pathlib.PurePosixPath("a")), pathlib.PureWindowsPath("C:\\a\\b.c").parts, posixpath.commonpath(["/a/b/c", "/a/b/d"]), posixpath.commonprefix(["abc", "abd"]))
    for s in ["1.10", "-0.005", "1E+3", "1e-7", "NaN", "Infinity", "123456789.987654321", "0", "-0", "abc", "2.5", "3.5"]:
        d = attempt(Decimal, s)
        if d.startswith("InvalidOperation"):
            print(d)
            continue
        d = Decimal(s)
        print(repr(d), str(d), attempt(float, d), attempt(int, d), attempt(d.quantize, Decimal("0.01"), rounding=ROUND_HALF_UP), attempt(d.quantize, Decimal(1)), attempt(lambda: d + 1), attempt(lambda: d * Decimal("1.5")), attempt(lambda: d / 3), attempt(lambda: d < 2), attempt(d.normalize), attempt(d.as_tuple), attempt(d.scaleb, -2), format(d, "f"), format(d, ",.2f") if d.is_finite() else "", attempt(round, d, 1), attempt(hash, d) if not d.is_nan() else "")
    with localcontext() as c:
        c.prec = 5
        print(Decimal(1) / 7, Decimal("1.23456789") * 1, attempt(lambda: Decimal(1) / 0))
    print(Fraction("3/4"), Fraction(0.1).limit_denominator(100), Fraction(1, 3) + Fraction(1, 6), Fraction(7, 2) // 1, float(Fraction(1, 3)), Fraction("1.25"), attempt(Fraction, 1, 0), Fraction(3, 4) > 0.5, round(Fraction(7, 2)), hash(Fraction(1, 2)) == hash(0.5))
    for s in ["2024-02-29", "2024-02-29T10:11:12", "2024-02-29T10:11:12.123456+02:00", "20240229T101112Z", "2024-W09-4", "nope", "2023-02-29", "2024-01-01 00:00"]:
        print(s, attempt(datetime.datetime.fromisoformat, s), attempt(datetime.date.fromisoformat, s), attempt(lambda: datetime.datetime.fromisoformat(s).timestamp() if "+" in s else 0))
    t = datetime.datetime(2024, 2, 29, 23, 59, 58, 5000, datetime.timezone.utc)
    print(t, t.isoformat(), t.strftime("%Y/%m/%d %H:%M:%S.%f %z %a %j"), t + datetime.timedelta(days=1.5, seconds=3), t - datetime.datetime(2020, 1, 1, tzinfo=datetime.timezone.utc), t.weekday(), t.isocalendar(), t.timestamp(), t.replace(microsecond=0), t.date(), t.time(), t.astimezone(datetime.timezone(datetime.timedelta(hours=-5))), datetime.datetime.fromtimestamp(1e9, datetime.timezone.utc), datetime.date(1900, 3, 1) - datetime.date(1899, 12, 30), datetime.timedelta(milliseconds=1500), attempt(datetime.date, 2024, 13, 1), datetime.datetime.strptime("03/04/21", "%d/%m/%y") if False else "", datetime.date.fromordinal(738000))
    print([int(x) for x in calendar.monthrange(2024, 2)], calendar.isleap(1900), time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(1700000000)), time.gmtime(0)[:6], calendar.timegm((2020, 1, 1, 0, 0, 0)))
    a, b = "the quick brown fox jumps".split(), "the quack brown dog jumps high".split()
    m = difflib.SequenceMatcher(None, "abcdxyz abcd", "bcdx abcdyz", autojunk=False)
    print(m.ratio(), m.quick_ratio(), m.get_opcodes(), m.get_matching_blocks(), m.find_longest_match(0, 5, 0, 5), list(difflib.unified_diff(a, b, lineterm="")), list(difflib.ndiff(a, b)), difflib.get_close_matches("appel", ["ape", "apple", "peach"]))
    print(textwrap.wrap("The quick brown fox jumped over the lazy dog, a-b-c.", 12), textwrap.fill("x " * 30, 20), repr(textwrap.dedent("  a\n    b\n  c")), textwrap.shorten("Hello  world!", width=11), textwrap.indent("a\nb\n\n", "> "))
    print(uuid.UUID("12345678123456781234567812345678"), uuid.uuid5(uuid.NAMESPACE_URL, "http://x"), uuid.UUID(bytes=bytes(range(16))).hex, attempt(uuid.UUID, "x"))
    print(ipaddress.ip_address("127.0.0.1").is_loopback, ipaddress.ip_address("10.1.2.3").is_private, ipaddress.ip_address("::1"), attempt(ipaddress.ip_address, "1.2.3"), ipaddress.ip_address("fe80::1").is_link_local, ipaddress.ip_network("10.0.0.0/8").num_addresses)
    os.makedirs(TMP + "/a/b", exist_ok=True)
    root = pathlib.Path(TMP)
    (root / "a" / "x.txt").write_text("héllo\nline 2\n", encoding="utf-8")
    (root / "a" / "b" / "y.bin").write_bytes(b"\x00\x01")
    print([p.relative_to(root).as_posix() for p in sorted(root.rglob("*"))], (root / "a/x.txt").read_text(encoding="utf-8"), (root / "a/x.txt").stat().st_size, (root / "a/b/y.bin").read_bytes(), (root / "none").exists(), root.is_dir(), attempt((root / "none").read_text).replace(TMP, "TMP"), sorted(p.name for p in (root / "a").iterdir()), sorted(os.listdir(root)), attempt(os.mkdir, root).replace(TMP, "TMP"), [(str(a).replace(TMP, "TMP"), sorted(b), sorted(c)) for a, b, c in os.walk(root)], os.path.getsize(root / "a/x.txt"), os.path.exists("x"), os.path.isdir(root), attempt(os.stat, "x"), os.fspath(root) == TMP)
    (root / "a" / "x.txt").rename(root / "z.txt")
    (root / "z.txt").unlink()
    print(sorted(os.listdir(root)), attempt((root / "z.txt").unlink).replace(TMP, "TMP"), (root / "z.txt").unlink(missing_ok=True))
