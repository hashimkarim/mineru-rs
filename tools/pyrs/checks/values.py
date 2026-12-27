"""Numbers, text, formatting and containers over many small cases."""

import bisect
import copy
import itertools
import json
import math
import statistics

NUMBERS = [0, 1, -1, 2, 7, -7, 10**20, -(10**20), 2**63, -(2**63), 0.0, -0.0, 0.5, 1.5, 2.5, -2.5, 1e16, 1e-5, 123456.789, 1e300, float("inf"), float("nan"), True, 3, 0.1]
STRINGS = ["", "a", "Hello World", " padded\t", "a,b,,c", "ÀÉîß straße", "ıİΣς", "x\ny\r\nz\x0bq", "12", "٣٤", "ab" * 5, "\ud800x", "汉字 kanji", "ﬁ ligature ǅ", "a\u0301b"]


def attempt(f, *args, **kw):
    try:
        return repr(f(*args, **kw))
    except Exception as e:
        return f"{type(e).__name__}: {e}"


def run():
    for a in NUMBERS:
        print(repr(a), str(a), attempt(int, a), attempt(round, a), attempt(round, a, 1), attempt(hash, a) if a == a else "", attempt(math.floor, a), attempt(abs, a), bool(a), attempt(math.sqrt, a))
        for b in NUMBERS:
            print(attempt(lambda: a + b), attempt(lambda: a - b), attempt(lambda: a * b), attempt(lambda: a / b), attempt(lambda: a // b), attempt(lambda: a % b), a < b, a <= b, a == b, a != b, attempt(math.hypot, a, b), attempt(math.fmod, a, b))
        for b in (0, 1, 2, 3, -1, 0.5, -2):
            print(attempt(lambda: a**b) if abs(a) < 1e30 and (a >= 0 or b == int(b)) else "", attempt(lambda: a & b), attempt(lambda: a | b), attempt(lambda: a ^ b), attempt(lambda: a << b), attempt(lambda: a >> b))
    for spec in ["", "d", "5d", "05d", ",", "_", "x", "#x", "b", "o", "+d", " d", "<8", ">8", "^8", "*^9", "=+8", ".2f", ".0f", "10.3f", "010.3f", ",.2f", "e", ".3e", "g", ".3g", "G", "%", ".1%", ".3", "n", "c", "s", "X", "08.2f", "z.1f", "+.1f", "-10", "#.3g"]:
        for v in [0, 5, -42, 1234567, 10**20, 0.0, 1.5, -2.675, 1234567.891, 1e-7, 1e22, 0.00012345, float("inf"), float("nan"), True, "text"]:
            print(spec, attempt(format, v, spec), end=" | ")
        print()
    for t in ["%d", "%5d", "%-5d|", "%05d", "%s", "%r", "%.2f", "%x", "%#x", "%e", "%g", "%5.1f", "%c", "%%", "%+d", "%i", "%.3s"]:
        for v in [5, -3, 2.5, "ab", None, 65]:
            print(attempt(lambda: t % (v,)), end=" | ")
        print()
    print("%(a)s-%(b)02d" % {"a": 1, "b": 2}, "{} {} {0}".format(1, 2) if False else "{1} {0} {x!r:>5} {y[k]} {z.real}".format(1, 2, x="q", y={"k": 3}, z=4), "{:>{w}}".format("a", w=4))
    for s in STRINGS:
        print(repr(s), len(s), ascii(s), attempt(hash, s))
        print([getattr(s, m)() for m in "lower upper title capitalize casefold swapcase strip lstrip rstrip split splitlines isalpha isdigit isdecimal isnumeric isalnum isspace isupper islower istitle isascii isprintable isidentifier".split()])
        print([attempt(int, s), attempt(float, s), s[::-1], s[1:3], s[-2:], s * 2, s.split(","), s.rsplit(None, 1), s.split(" ", 1), s.partition("a"), s.rpartition("a"), s.replace("a", "[]"), s.replace("", "-", 3), s.find("a"), s.rfind("a"), s.count("a"), s.startswith(("a", "H")), s.endswith("c"), s.center(9, "*"), s.ljust(7) + "|", s.rjust(7), s.zfill(6), s.expandtabs(4), "a" in s, s < "b", s.removeprefix("a"), s.splitlines(True)])
        for enc in ("utf-8", "ascii", "latin-1", "utf-16", "cp1252", "utf-8-sig"):
            for err in ("strict", "ignore", "replace", "backslashreplace", "xmlcharrefreplace"):
                print(attempt(s.encode, enc, err), end=" ")
        print()
    for b in [b"", b"abc", b"\xff\xfe\x00", b"\xe6\xb1\x89\xe6", b"\xc3\x28", b"a,b\r\nc", bytes(range(20))]:
        print(b, b.hex(), attempt(b.decode), attempt(b.decode, "utf-8", "replace"), attempt(b.decode, "latin-1"), attempt(b.decode, "cp1252", "replace"), attempt(b.decode, "utf-16", "replace"), b.split(b","), b[1:], b[::-1], list(b[:3]), hash(b), b.find(b"b"), b.upper())
    lists = [[3, 1, 2], [], [1.5, 1, True], ["b", "a", "C"], [(2, "x"), (1, "y"), (2, "a")], [[2], [1, 5], [1]]]
    for v in lists:
        print(sorted(v), sorted(v, reverse=True), attempt(min, v), attempt(max, v), attempt(sum, v), v + v, v * 2, v[1:], attempt(v.index, 1), v.count(1), attempt(lambda: statistics.median(v)), v == sorted(v))
        w = copy.deepcopy(v)
        w.insert(1, 0)
        w.reverse()
        print(w, attempt(w.pop), attempt(w.pop, 10), attempt(w.remove, 99), len(w), list(itertools.combinations(v, 2)), list(itertools.pairwise(v)), list(itertools.accumulate(range(4))))
    seed = 1
    for size in (10, 40, 1000, 10**9):
        q = set()
        for i in range(300):
            seed = (seed * 1103515245 + 12345) % 2**31
            k = (seed >> 8) % size
            if seed % 5 < 3 or not q:
                q.add(k)
            else:
                q.discard(sorted(q)[k % len(q)])
            if i % 25 == 0:
                print(q)
    s = {5, 1, 9, 33, 17, 2, 64}
    t = {1, 2, 3, 100}
    print(s, t, s & t, s | t, s - t, s ^ t, s <= t, {1} < t, set("hello world"), frozenset([3, 1]), set(range(40)) - set(range(3, 37)), {"alpha", "beta", "gamma", "delta", "x", "yy", "zzz"})
    d = {"b": 1, "a": 2, 3: [1], None: {"x": 1.0}}
    print(d, list(d), d.get("zz"), d.get("zz", 5), d.pop("b"), d, d.setdefault("n", 7), list(d.items()), d.keys() & {"a", 3}, d == {3: [1], "a": 2, None: {"x": 1.0}, "n": 7}, attempt(lambda: d["q"]), attempt(lambda: d[[]]))
    data = {"k": [1, 2.5, None, True, "é\n\"\\\x01\u2028😀"], "e": {}, "l": [], "n": {"1": 1e100, "2": -0.0, 5: 1}}
    for kw in ({}, {"indent": 2}, {"ensure_ascii": False}, {"separators": (",", ":")}, {"sort_keys": False, "indent": "\t"}):
        print(json.dumps(data, **kw))
    for j in ['{"a": [1, 2.5e3, -0, "x\\u00e9\\ud83d\\ude00"], "b": null}', "[1,]", '{"a" 1}', "", "nul", '"abc', '[1] x', '{"a":1,"a":2}', "NaN", '"\x01"', "123456789012345678901234567890", "[" * 3]:
        print(attempt(json.loads, j))
    print(bisect.bisect_left([1, 2, 2, 3], 2), bisect.bisect_right([1, 2, 2, 3], 2), bisect.bisect_left([(1, "a"), (3, "b")], 2, key=lambda p: p[0]))
    fl = [0.1, 0.2, 0.3, 1e16, 1.0, -1e16, 0.7, 3.3333, 2.2]
    print(sum(fl), math.fsum(fl), statistics.fmean(fl), statistics.mean(fl), statistics.median(fl), statistics.pstdev(fl), statistics.stdev(fl), statistics.quantiles(fl, n=4), sum([1, 2.5, 3]), sum([[1], [2]], []))
    print(math.dist((1, 2, 3), (4, 5.5, 6)), math.isclose(1, 1 + 1e-10), math.log(10), math.log(8, 2), math.log10(1000), math.atan2(1, -1), math.degrees(1), math.gcd(12, 18), math.prod([1, 2, 3.5]), math.nextafter(1, 2), math.trunc(-2.5), math.ldexp(0.5, 3), math.frexp(10), math.remainder(7, 4), math.exp(1), math.modf(-2.25))
    print(int("0x1f", 16), int("-1_000"), int("z", 36), int(2.9), int(-2.9), hex(255), bin(-5), oct(8), chr(97), ord("é"), divmod(-7, 2), divmod(7.5, 2), pow(3, 4, 5), (255).to_bytes(2, "big"), int.from_bytes(b"\x01\x02", "little"), (5).bit_length(), 0.1 .as_integer_ratio(), (2.0).is_integer(), float("1e5"), float(" -inf "), float.fromhex("0x1.8p1"), (0.1).hex())
