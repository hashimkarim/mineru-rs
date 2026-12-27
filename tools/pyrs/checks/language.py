"""Statements, scopes, closures, generators and classes."""

from __future__ import annotations

import enum
import functools
import math
from collections import Counter, OrderedDict, defaultdict, deque, namedtuple
from contextlib import contextmanager, suppress
from dataclasses import asdict, dataclass, field, fields, replace
from typing import ClassVar, NamedTuple

LIMIT = 3
TABLE = {"a": 1, "b": [1, 2], ("x", 1): None}
_count = 0


def show(*args, sep=" "):
    print(*[repr(a) for a in args], sep=sep)


def defaults(a, b=2, *rest, c=LIMIT * 2, d="x", **more):
    return a, b, rest, c, d, more


def flow(n):
    out = []
    for i in range(n):
        if i == 1:
            continue
        if i == 4:
            break
        out.append(i)
    else:
        out.append("else")
    while n > 0:
        n -= 1
        if n == 2:
            break
    else:
        out.append("done")
    return out


def tries(kind):
    log = []
    try:
        try:
            log.append("in")
            if kind == 0:
                raise ValueError("zero")
            if kind == 1:
                raise KeyError("one")
            if kind == 2:
                return log
            if kind == 3:
                {}["missing"]
            if kind == 4:
                raise RuntimeError("four", 4)
        except ValueError as error:
            log.append(str(error))
        except (KeyError, IndexError) as error:
            log.append(repr(error))
            log.append(str(error))
        else:
            log.append("else")
        finally:
            log.append("finally")
    except Exception as error:
        log.append(("outer", type(error).__name__, error.args))
    return log


def loop_finally():
    out = []
    for i in range(6):
        try:
            if i == 1:
                continue
            if i == 4:
                break
            out.append(i)
        finally:
            out.append(-i)
    return out


def reraise():
    try:
        try:
            raise ValueError("first")
        except ValueError as e:
            raise TypeError("second") from e
    except TypeError as e:
        return repr(e), repr(e.__cause__)


def counter():
    n = 0

    def bump(by=1):
        nonlocal n
        n += by
        return n

    return bump


def late():
    fs = []
    for i in range(3):
        fs.append(lambda: i)
    return [f() for f in fs], [f(5) for f in [lambda x, i=i: (x, i) for i in range(3)]]


def factorial(n):
    def inner(k):
        return 1 if k <= 1 else k * inner(k - 1)

    return inner(n)


def bump_global():
    global _count
    _count += 1
    return _count


def numbers(n):
    got = yield "start"
    while n:
        n -= 1
        got = yield (n, got)
    return "end"


def outer(n):
    result = yield from numbers(n)
    yield result
    yield from (x * x for x in range(3))


def closing(log):
    try:
        yield 1
        yield 2
    finally:
        log.append("closed")


@contextmanager
def managed(log, swallow=False):
    log.append("enter")
    try:
        yield len(log)
    except KeyError:
        log.append("caught")
        if not swallow:
            raise
    finally:
        log.append("exit")


class Manager:
    def __init__(self, log):
        self.log = log

    def __enter__(self):
        self.log.append("in")
        return self

    def __exit__(self, kind, value, trace):
        self.log.append(kind.__name__ if kind else None)
        return kind is ZeroDivisionError


class Base:
    registry: ClassVar[list] = []
    size = 1

    def __init_subclass__(cls, tag=None, **kw):
        super().__init_subclass__(**kw)
        cls.registry.append((cls.__name__, tag))

    def __init__(self, x):
        self.x = x

    def double(self):
        return self.x * 2

    @property
    def half(self):
        return self.x / 2

    @half.setter
    def half(self, value):
        self.x = value * 2

    @classmethod
    def make(cls, x):
        return cls(x + cls.size)

    @staticmethod
    def helper(a, b):
        return a - b

    def __repr__(self):
        return f"{type(self).__name__}({self.x!r})"

    def __eq__(self, other):
        return isinstance(other, Base) and self.x == other.x

    def __lt__(self, other):
        return self.x < other.x


class Child(Base, tag="child"):
    size = 10
    __slots__ = ("y",)

    def __init__(self, x):
        super().__init__(x)
        self.__secret = x + 1

    def double(self):
        return super().double() + self.__secret

    @functools.cached_property
    def slow(self):
        self.size = self.size + 1
        return self.size

    def __getattr__(self, name):
        if name.startswith("dyn_"):
            return name[4:]
        raise AttributeError(name)

    def __len__(self):
        return self.x

    def __contains__(self, v):
        return v == self.x

    def __getitem__(self, i):
        if i >= 3:
            raise IndexError(i)
        return i * self.x


@dataclass(frozen=True, slots=True)
class Point:
    x: float
    y: float = 0.0
    tags: tuple[str, ...] = ()

    def moved(self, dx):
        return replace(self, x=self.x + dx)


@dataclass(order=True)
class Item:
    rank: int
    name: str = field(compare=False)
    parts: list[Point] = field(default_factory=list, repr=False)
    total: int = field(init=False, default=0)

    def __post_init__(self):
        self.total = len(self.parts) + self.rank


@dataclass
class Special(Item):
    extra: dict = field(default_factory=dict, kw_only=True)


class Color(enum.Enum):
    RED = "red"
    GREEN = "green"
    ALSO_RED = "red"

    @property
    def upper(self):
        return self.value.upper()


class Kind(str, enum.Enum):
    TEXT = "text"
    IMAGE = "image"


class Level(enum.IntEnum):
    LOW = 1
    HIGH = 2


class Pair(NamedTuple):
    left: int
    right: str = "r"

    def swapped(self):
        return (self.right, self.left)


Triple = namedtuple("Triple", "a b c")


class Fail(ValueError):
    def __init__(self, message, code):
        super().__init__(message)
        self.code = code


@functools.lru_cache(maxsize=None)
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)


def comprehensions():
    data = [3, 1, 2]
    show([x * y for x in data for y in range(x) if y], {x: str(x) for x in data}, {x % 2 for x in data})
    show(any(x > 2 for x in data), all(x > 2 for x in data), sum(x for x in data), max((x, -x) for x in data))
    show(next((x for x in data if x < 2), None), next((x for x in data if x > 5), "none"))
    show(sorted(data, key=lambda v: -v), [(i, v) for i, v in enumerate(data, 1)], list(zip(data, "abc")))
    total = 0
    show([total := total + v for v in data], total)
    if (n := len(data)) > 2 and (m := n * 2):
        show(n, m)
    g = (x for x in data)
    show(next(g), list(g), next(g, "end"))
    a, *b, c = range(5)
    (d, e), f = (1, 2), 3
    show(a, b, c, d, e, f, [*b, *data], (*b, 9), {**TABLE, "z": 0})


def run():
    show(defaults(1), defaults(1, 3, 4, 5, c=1, e=2), defaults(*[1, 2, 3], **{"d": 5, "q": 6}))
    show(flow(3), flow(6), flow(0))
    for k in range(6):
        show(tries(k))
    show(loop_finally(), reraise())
    c = counter()
    show(c(), c(5), c(by=2))
    show(late(), factorial(20), factorial(25), bump_global(), bump_global())
    g = numbers(2)
    show(next(g), g.send("a"), g.send("b"))
    try:
        g.send("c")
    except StopIteration as e:
        show("stop", e.value)
    show(list(outer(2)))
    log = []
    it = closing(log)
    show(next(it))
    it.close()
    show(log)
    log = []
    with managed(log) as n:
        log.append(n)
    try:
        with managed(log):
            raise KeyError("k")
    except KeyError as e:
        log.append(e.args)
    with managed(log, swallow=True):
        raise KeyError("k")
    with Manager(log) as m, suppress(ValueError):
        int("x")
    with Manager(log):
        1 / 0
    show(log)
    b, ch = Base(3), Child(4)
    show(b, ch, b.double(), ch.double(), b.half, Child.make(1), Base.make(1), ch.helper(5, 2), Base.registry)
    b.half = 4
    show(b.x, b == Base(8), b != ch, b < ch, sorted([Base(3), Base(1)]), ch.slow, ch.slow, ch.dyn_abc, len(ch), 4 in ch, list(ch), bool(Child(0)))
    show(hasattr(ch, "nope"), getattr(ch, "nope", 7), hasattr(ch, "x"), isinstance(ch, Base), issubclass(Child, Base))
    try:
        ch.nope
    except AttributeError as e:
        show(str(e))
    p = Point(1.5)
    show(p, p.moved(2), p == Point(1.5, 0.0), hash(p) == hash(Point(1.5)), asdict(p), [f.name for f in fields(p)])
    try:
        p.x = 3
    except AttributeError as e:
        show(type(e).__name__, str(e))
    i = Item(2, "n", [p])
    show(i, i < Item(3, "a"), i == Item(2, "other", [p]), asdict(i), Special(1, "s", extra={"k": 1}))
    for bad in (lambda: Point(), lambda: Point(1, 2, 3, 4), lambda: Point(1, z=2), lambda: defaults(), lambda: b.double(1)):
        try:
            bad()
        except TypeError as e:
            show(str(e))
    show(Color.RED, Color("green"), Color["RED"], Color.ALSO_RED is Color.RED, list(Color), Color.RED.upper, Color.RED.name, str(Color.RED))
    show(Kind.TEXT == "text", Kind.TEXT, str(Kind.TEXT), f"{Kind.TEXT}", f"{Kind.TEXT.value:>6}", {"text": 1}[Kind.TEXT], Level.HIGH > 1, Level.LOW + 1, str(Level.LOW))
    try:
        Color("blue")
    except ValueError as e:
        show(str(e))
    q = Pair(1)
    show(q, q.left, q[1], q.swapped(), q._replace(left=5), q == (1, "r"), tuple(q), Triple(1, 2, c=3), Triple._fields, len(q))
    try:
        raise Fail("bad", 7)
    except ValueError as e:
        show(repr(e), str(e), e.code, isinstance(e, Fail))
    show(fib(80), fib.cache_info().hits > 0, math.floor(2.7))
    comprehensions()
    d = defaultdict(list)
    d["a"].append(1)
    d["b"]
    show(d, dict(d), Counter("abracadabra").most_common(2), Counter(a=1) + Counter("ab"), deque([1, 2, 3], maxlen=2), OrderedDict(a=1))
    x = [1, 2, 3, 4, 5]
    x[1:3] = [9]
    del x[0]
    x += (7,)
    y = x
    y *= 2
    show(x, x is y, x[::-1], x[-2:], 1 < 2 < 3, 1 < 3 < 2, not x, x and "yes", [] or "no", None is None)
    try:
        assert x == [], "not empty"
    except AssertionError as e:
        show(e)
