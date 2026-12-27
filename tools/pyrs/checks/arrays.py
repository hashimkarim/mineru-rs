"""NumPy: operations on arrays of many types and shapes."""

import numpy as np

TYPES = [np.bool_, np.uint8, np.int8, np.uint16, np.int16, np.int32, np.int64, np.uint64, np.float32, np.float64]
FLOATS = [np.float32, np.float64]


class Numbers:
    """The same numbers in every program."""

    def __init__(self, seed):
        self.state = seed

    def next(self):
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 18446744073709551616
        return self.state >> 33

    def ints(self, n, low, high):
        return [low + self.next() % (high - low) for _ in range(n)]

    def floats(self, n, scale=100.0):
        return [(self.next() / 1073741824.0 - 1.0) * scale for _ in range(n)]


def show(v):
    if isinstance(v, np.ndarray):
        return f"{v.dtype} {v.shape} {v.tolist()}"
    if isinstance(v, (list, tuple)):
        return "[" + "; ".join(show(x) for x in v) + "]"
    if isinstance(v, np.generic):
        return f"{type(v).__name__} {v.item()!r} {v} {v!r}"
    return f"{type(v).__name__} {v!r}"


def attempt(name, f, *args, **kw):
    try:
        with np.errstate(all="ignore"):
            print(name, show(f(*args, **kw)))
    except Exception as e:
        print(name, type(e).__name__, str(e).split("\n")[0])


def make(numbers, dtype, shape):
    n = 1
    for s in shape:
        n *= s
    if dtype in FLOATS:
        return np.array(numbers.floats(n), dtype=dtype).reshape(shape)
    if dtype is np.bool_:
        return np.array(numbers.ints(n, 0, 2)).astype(dtype).reshape(shape)
    low = 0 if dtype in (np.uint8, np.uint16, np.uint64) else -100
    return np.array(numbers.ints(n, low, 127), dtype=dtype).reshape(shape)


def operators(r):
    ops = {
        "+": lambda a, b: a + b, "-": lambda a, b: a - b, "*": lambda a, b: a * b, "/": lambda a, b: a / b, "//": lambda a, b: a // b, "%": lambda a, b: a % b,
        "&": lambda a, b: a & b, "|": lambda a, b: a | b, "^": lambda a, b: a ^ b, "<": lambda a, b: a < b, "<=": lambda a, b: a <= b, "==": lambda a, b: a == b, "!=": lambda a, b: a != b, ">": lambda a, b: a > b,
        "max": np.maximum, "min": np.minimum,
    }
    for t in TYPES:
        for u in TYPES:
            a, b = make(r, t, (2, 3)), make(r, u, (3,))
            for name, f in ops.items():
                attempt(f"{t.__name__} {name} {u.__name__}", f, a, b)
        for other in (3, -2, 2.5, True, 300, np.float32(1.5), np.int64(7), np.uint8(200), [1, 2, 3]):
            a = make(r, t, (3,))
            for name, f in ops.items():
                attempt(f"{t.__name__} {name} {other!r}", f, a, other)
                attempt(f"{other!r} {name} {t.__name__}", f, other, a)
        a = make(r, t, (2, 2))
        attempt("neg", lambda: -a)
        attempt("inv", lambda: ~a)
        attempt("abs", lambda: abs(a))
        attempt("pow", lambda: a**2)
        attempt("pow3", lambda: a**3)
        attempt("shift", lambda: a << 1)


def scalars(r):
    values = [np.float32(0.1), np.float64(0.1), np.uint8(250), np.int64(-7), np.bool_(True), np.float32(1e20), np.float32(16777216), np.int32(5)]
    for a in values:
        print(repr(a), str(a), f"{a}", f"{float(a):.3f}", bool(a), hash(a) == hash(a.item()), a.dtype, a.dtype.name, a.dtype.kind, a.dtype.itemsize, isinstance(a, float), isinstance(a, np.floating), isinstance(a, np.integer))
        for b in values + [2, 0.5]:
            attempt(f"{a!r} {b!r}", lambda: [a + b, a * b, a / b, a - b if not isinstance(a, np.bool_) or not isinstance(b, np.bool_) else 0, a < b, a == b])
    attempt("round", lambda: [round(np.float64(2.675), 2), round(np.float32(2.5)), round(np.float64(3.5)), np.round(2.675, 2), np.round(np.float32(1.23456), 3), np.round(1234, -2)])
    attempt("int", lambda: [int(np.float32(3.9)), float(np.int8(3)), list(range(np.int64(3))), [1, 2, 3][np.int64(1)], max(np.float64(1), 2.0), min(np.float32(1), 2)])
    attempt("big", lambda: np.uint8(300))
    attempt("text", lambda: [f"{np.float64(1.5):.2f}", f"{np.int64(5):03d}", str([np.float64(1.5), np.int64(2)]), "%.2f" % np.float32(2.5), "%d" % np.int64(4)])
    del r


def shapes(r):
    a = make(r, np.int64, (2, 3, 4))
    attempt("reshape", lambda: [a.reshape(6, 4), a.reshape(-1, 2, 6), a.reshape((4, -1)), np.reshape(a, (24,)), a.ravel(), a.flatten(), a.T, a.transpose(1, 0, 2), a.swapaxes(0, 2), np.moveaxis(a, 0, -1)])
    attempt("bad", lambda: a.reshape(5, 5))
    attempt("bad", lambda: a.reshape(-1, 7))
    attempt("t", lambda: [a.T.reshape(4, 6), a.transpose(2, 0, 1).reshape(-1), a[:, ::-1].reshape(6, 4), a[:, :, 1:3].reshape(2, 6)])
    attempt("rot", lambda: [np.rot90(a[0]), np.rot90(a[0], 2), np.rot90(a[0], -1), np.rot90(a[0], 5), np.flip(a[0]), np.flip(a[0], 0), np.roll(a[0], 1), np.roll(a[0], -1, axis=1), np.roll(a[0], 2, axis=0)])
    attempt("join", lambda: [np.concatenate([a, a], axis=1), np.concatenate([a[0], a[1].astype(np.float32)]), np.stack([a[0], a[1]]), np.stack([a[0], a[1]], axis=-1), np.vstack([a[0][0], a[0][1]]), np.hstack([a[0], a[1]]), np.column_stack([a[0][0], a[0][1]]), np.append(a[0], 5), np.append(a[0], a[1], axis=0)])
    attempt("join bad", lambda: np.concatenate([a, a[0]]))
    attempt("join bad", lambda: np.concatenate([a[0], a[0].T]))
    attempt("split", lambda: [np.split(a, 3, axis=1), np.array_split(np.arange(10), 3), np.split(np.arange(10), [2, 5]), np.array_split(np.arange(2), 4)])
    attempt("split bad", lambda: np.split(np.arange(10), 3))
    attempt("repeat", lambda: [np.repeat(a[0], 2), np.repeat(a[0], 2, axis=0), np.repeat(a[0], [1, 0, 2], axis=0), np.tile(a[0][0], 2), np.tile(a[0], (2, 1)), np.tile(np.arange(2), (2, 2, 1))])
    attempt("pad", lambda: [np.pad(a[0], 1), np.pad(a[0], ((1, 0), (0, 2)), constant_values=7), np.pad(a[0], ((1, 0), (0, 2)), mode="edge"), np.pad(np.arange(3), (1, 2))])
    attempt("squeeze", lambda: [a[:1].squeeze(), a[:1].squeeze(0).shape, a[None].shape, a[:, None, 0].shape, np.expand_dims(a, 1).shape, np.expand_dims(a, (0, -1)).shape, a[..., None].shape])
    attempt("squeeze bad", lambda: a.squeeze(1))
    attempt("broadcast", lambda: [np.broadcast_to(np.arange(3), (2, 3)), np.arange(3)[:, None] * np.arange(4)])
    attempt("broadcast bad", lambda: np.arange(3) + np.arange(4))
    attempt("zeros", lambda: [np.zeros(3), np.zeros((2, 2), np.uint8), np.ones((1, 2)), np.full((2,), 7), np.full((2,), 1.5, dtype=np.float32), np.zeros_like(a[0]), np.ones_like(a[0], dtype=float), np.full_like(a[0], 9), np.eye(3), np.eye(2, 3, dtype=int), np.diag([1, 2]), np.diag(a[0])])
    attempt("arange", lambda: [np.arange(5), np.arange(2, 9, 3), np.arange(5, 0, -2), np.arange(0, 1, 0.1), np.arange(3.0), np.arange(4, dtype=np.float32), np.arange(0.5, 3), np.arange(0)])
    attempt("linspace", lambda: [np.linspace(0, 1, 7), np.linspace(1, 10, 4, dtype=int), np.linspace(0, 1, 5, endpoint=False), np.linspace([0, 1], [1, 5], 3), np.linspace(3, 3, 1), np.linspace(np.float32(0), np.float32(1), 3)])
    attempt("array", lambda: [np.array([1, 2.5]), np.array([[1, 2], [3, 4]]), np.array([True, False]), np.array([True, 2]), np.array([np.float32(1), np.float32(2)]), np.array([np.float32(1), 2.0]), np.array([]), np.array(5), np.array([[]]), np.array([np.arange(2), np.arange(2)]), np.array((1, 2), dtype=np.float32), np.array([1.7, -1.7], dtype=int), np.asarray([a[0][0], a[0][1]])])
    attempt("ragged", lambda: np.array([[1, 2], [3]]))
    attempt("bytes", lambda: [np.frombuffer(b"\x01\x02\x03\x04", np.uint8), np.frombuffer(b"\x01\x02\x03\x04", dtype=np.uint16), np.frombuffer(b"\x01\x02\x03\x04", np.uint8, 2, 1), np.arange(3, dtype=np.uint16).tobytes(), a[0].T.astype(np.uint8).tobytes(), np.arange(4, dtype=np.uint8).view(np.uint16)])
    attempt("bytes bad", lambda: np.frombuffer(b"\x01\x02\x03", np.uint16))
    attempt("flags", lambda: [a.flags["C_CONTIGUOUS"], a.T.flags.c_contiguous, a.T.flags.f_contiguous, np.ascontiguousarray(a.T).flags.c_contiguous, a.nbytes, a.itemsize, a.size, a.ndim, len(a), a.strides, a[:, ::2].strides])


def indexing(r):
    a = make(r, np.int64, (4, 5))
    b = make(r, np.float64, (3, 4, 2))
    i = np.array([2, 0, 3])
    keys = {
        "int": 1, "neg": -1, "slice": slice(1, 3), "step": slice(None, None, -2), "pair": (1, 2), "col": (slice(None), 1), "cols": (slice(None), slice(1, 4)), "ellipsis": (Ellipsis, 0), "none": (None, 1), "list": [0, 2], "array": i,
        "arrays": (i, i), "rows": (i, slice(1, 3)), "mix": (slice(None), [0, 2]), "grid": np.ix_([0, 2], [1, 3]), "mask": a > 0, "row mask": a[:, 0] > 0, "mask col": (a[:, 0] > 0, 1), "empty": [], "slice empty": slice(3, 1), "two": (i[:, None], np.array([0, 1])),
    }
    for name, k in keys.items():
        attempt("get " + name, lambda: a[k])

        def put(v):
            c = a.copy()
            c[k] = v
            return c

        attempt("set " + name, put, 7)
        attempt("set " + name, put, 2.9)

        def add():
            c = a.astype(np.float64)
            c[k] += 1.5
            return c

        attempt("add " + name, add)
    for name, k in {"a": (0, [1, 2], 1), "b": ([0, 1], slice(None), [1, 0]), "c": (slice(None), [1, 2], slice(None)), "d": (slice(None), [1, 2], [0, 1]), "e": (b[:, :, 0] > 0), "f": (Ellipsis, [1, 0]), "g": (0, slice(None), [1, 0])}.items():
        attempt("deep " + name, lambda: b[k])
    attempt("out", lambda: a[9])
    attempt("out", lambda: a[:, 9])
    attempt("out", lambda: a[[0, 9]])
    attempt("many", lambda: a[1, 2, 3])
    attempt("kind", lambda: a[1.5])
    attempt("kind", lambda: a["x"])
    attempt("mask bad", lambda: a[np.array([True, False])])

    def views():
        c = a.copy()
        d = c[1:3, ::2]
        d[:] = 0
        c.T[0] = 9
        c[:, 1:][:, 0] *= 2
        c.reshape(-1)[3] = 77
        e = c[0]
        e += 1
        e[e > 5] = -1
        c[3] = c[0]
        c[:, 0] = [1, 2, 3, 4]
        c[1:, 1:] = c[:-1, :-1]
        return c

    attempt("views", views)

    def casts():
        c = np.zeros(3, np.uint8)
        c[:] = [1.7, 2.2, 255]
        d = np.zeros(3, np.uint8)
        d[0] = 3
        d += 250
        return [c, d]

    attempt("casts", casts)
    attempt("cast bad", lambda: np.zeros(3, np.uint8).__iadd__(1.5))
    attempt("value bad", lambda: a.__setitem__(slice(None), [1, 2]))
    attempt("readonly", lambda: np.frombuffer(b"\x01\x02", np.uint8).__setitem__(0, 1))
    attempt("where", lambda: [np.where(a > 0), np.where(a > 0, a, 0), np.where(a > 0, 1.5, a), np.where(a[0] > 0, a, -a), np.where(True, 1, 2), np.nonzero(a[0] > 0), np.flatnonzero(a > 50), np.argwhere(a > 50)])
    attempt("iter", lambda: [x for x in a] + [y for y in a[0]])
    attempt("contains", lambda: [a[0][0] in a, 1000 in a])
    attempt("truth", lambda: bool(a))
    attempt("truth", lambda: bool(np.array([3])))
    attempt("take", lambda: [a.take([0, 1]), a.take([0, 1], axis=1), np.unravel_index(7, (3, 4)), np.r_[1, 2:5, [7, 8]]])


def folds(r):
    for t in TYPES:
        for shape in ((7,), (3, 5), (2, 3, 4), (5, 40)):
            a = make(r, t, shape)
            axes = [None, 0, -1] + ([1, (0, 1)] if len(shape) > 1 else [])
            for axis in axes:
                name = f"{t.__name__} {shape} {axis}"
                attempt("sum " + name, lambda: [a.sum(axis=axis), np.sum(a, axis=axis, keepdims=True).shape])
                attempt("mean " + name, lambda: a.mean(axis=axis))
                attempt("max " + name, lambda: [a.max(axis=axis), a.min(axis=axis), np.ptp(a, axis=axis) if t is not np.bool_ else 0])
                attempt("any " + name, lambda: [a.any(axis=axis), np.all(a, axis=axis), np.count_nonzero(a, axis=axis)])
                attempt("std " + name, lambda: a.std(axis=axis))
                attempt("median " + name, lambda: np.median(a, axis=axis) if t is not np.bool_ else 0)
                if not isinstance(axis, tuple):
                    attempt("arg " + name, lambda: [a.argmax(axis=axis), a.argmin(axis=axis), np.cumsum(a, axis=axis)])
                    if axis is not None:
                        attempt("sort " + name, lambda: [np.sort(a, axis=axis), np.argsort(a, axis=axis, kind="stable"), np.diff(a, axis=axis)])
            attempt("unique", lambda: [np.unique(a), *np.unique(a, return_inverse=True), *np.unique(a, return_counts=True)])
    for t in FLOATS:
        for n in (3, 8, 9, 100, 128, 129, 1000, 5000, 20000):
            a = np.array(r.floats(n, 1.0), dtype=t)
            attempt(f"long {t.__name__} {n}", lambda: [a.sum(), a.mean(), a.std(), np.median(a), a[::2].sum(), a[::-1].sum(), a.sum(dtype=np.float64), a.sum(dtype=np.float32)])
        a = np.array(r.floats(6000, 1.0), dtype=t).reshape(20, 30, 10)
        for axis in (None, 0, 1, 2, (0, 1), (1, 2), (0, 2)):
            attempt(f"deep {t.__name__} {axis}", lambda: [a.sum(axis=axis), a.T.sum(axis=axis), a.transpose(1, 0, 2).mean(axis=axis), a[:, ::3].sum(axis=axis)])
    a = make(r, np.float64, (4, 6))
    attempt("quantile", lambda: [np.quantile(a, 0.3), np.quantile(a, [0.25, 0.5, 0.9], axis=0), np.percentile(a, 75), np.quantile(a.astype(np.float32), 0.7), np.average(a, weights=np.abs(a)), np.average(a[0])])
    attempt("empty max", lambda: np.zeros(0).max())
    attempt("empty sum", lambda: [np.zeros(0).sum(), np.zeros((0, 3)).sum(axis=0), np.zeros(0).max(initial=3), np.array([]).any()])
    attempt("nan", lambda: [np.max([1.0, np.nan]), np.median([1.0, np.nan]), np.sort([2.0, np.nan, 1.0]), np.isnan([1.0, np.nan]), np.isfinite([1.0, np.inf]), np.unique([np.nan, 1.0, np.nan])])
    attempt("ufunc", lambda: [np.add.reduce(a, axis=1), np.maximum.accumulate(a[0]), np.maximum.reduce(a), np.logical_and.reduce(a > 0, axis=0), np.outer([1, 2], [3, 4])])


def functions(r):
    for t in (np.uint8, np.int64, np.float32, np.float64):
        a = make(r, t, (3, 4))
        for name in ("sqrt", "exp", "floor", "ceil", "rint", "abs", "square", "sin", "cos", "arctan", "log"):
            attempt(f"{name} {t.__name__}", getattr(np, name), np.abs(a) / 10 if name == "exp" else np.abs(a))
        attempt("clip", lambda: [np.clip(a, 10, 50), a.clip(0, None), a.clip(max=30), np.clip(a, 10.5, 50)])
        attempt("search", lambda: [np.searchsorted(np.sort(a[0]), a[1]), np.searchsorted(np.sort(a[0]), a[1], side="right"), np.searchsorted([1, 2, 3], 2)])
        attempt("isin", lambda: [np.isin(a, [int(a[0][0]), 5]), np.array_equal(a, a), np.array_equal(a, a.T), np.allclose(a, a + 1e-9), np.isclose(a, a + 1e-3)])
    f = np.array(r.floats(400, 90.0), np.float32)
    attempt("exp32", np.exp, f)
    f = np.array(r.floats(400, 1.0), np.float32)
    attempt("exp32", np.exp, f)
    attempt("exp64", np.exp, f.astype(np.float64) * 20)
    attempt("sin64", lambda: [np.sin(f.astype(np.float64) * 20), np.cos(f.astype(np.float64) * 20), np.arctan2(f[:200], f[200:]), np.arctan2(f[:200].astype(float), f[200:].astype(float)), np.arcsin(f.astype(float)), np.arccos(f.astype(float))])
    attempt("sin32", lambda: [np.sin(f * 20), np.cos(f * 20), np.log(np.abs(f)), np.sqrt(np.abs(f))])
    attempt("sinc", lambda: [np.sinc(f[:50].astype(float) * 3), np.sinc(np.array([0.0, 0.5, 1.0]))])
    attempt("pow", lambda: [np.power(np.abs(f), 0.7), np.power(np.abs(f[:9]).astype(float), 1 / 2.4), np.float32(2.0) ** 0.5])
    attempt("next", lambda: [np.nextafter(np.float32(1), np.float32(2)), np.nextafter(1.0, 0.0), np.nextafter(np.array([0.0, -1.0]), 5.0)])
    attempt("bin", lambda: [np.bincount([1, 1, 3]), np.bincount(np.array([0, 2], np.uint8), minlength=5), np.diff([1, 4, 9], prepend=0, append=20), np.diff([True, False, False])])
    attempt("divide", lambda: [np.divide([1.0, 2.0], [0.0, 4.0], out=np.zeros(2), where=np.array([False, True])), np.array([1.0, -1.0, 0.0]) / 0, np.array([5, -5]) // 0, np.array([5, -5]) % 3, np.array([5.5, -5.5]) % 3, np.array([5.5, -5.5]) // 3, np.array([7.5]) % -2])
    attempt("dot", lambda: [np.dot([1, 2], [3, 4]), np.dot(np.array([[1, 2], [3, 4]]), [1, 1]), np.array([[1, 2], [3, 4]]) @ np.array([[0, 1], [1, 0]])])
    attempt("types", lambda: [np.issubdtype(np.uint8, np.integer), np.issubdtype(np.float32, np.floating), np.issubdtype(np.dtype("int64"), np.unsignedinteger), np.dtype("float32") == np.float32, np.dtype(np.uint8) == "uint8", np.iinfo(np.uint8).max, np.iinfo(np.int64).min, np.finfo(np.float32).eps, np.array([1]).dtype == int])
    attempt("casts", lambda: [np.array([300.7, -1.5, 1e20, np.nan]).astype(t) for t in (np.uint8, np.int8, np.uint16, np.int16, np.int32, np.int64)])
    attempt("half", lambda: [np.array([1.1, 70000.0, 1e-8], np.float16), np.array([0.1], np.float16) + 1, np.array([1, 2], np.float16).sum()])
    print(np.arange(4), np.array([[1.5, 2], [3, 4]]), repr(np.array([1, 2], np.uint8)), repr(np.array([1.5, 2])), np.array([True, False]), repr(np.zeros((2, 2), np.float32)))


def blas(r):
    for t in FLOATS:
        for n in (2, 3, 4, 5, 8, 15, 16, 17, 31, 32, 33, 40, 64, 100):
            a, b = np.array(r.floats(n), t), np.array(r.floats(n), t)
            attempt(f"dot {t.__name__} {n}", lambda: [np.dot(a, b), np.linalg.norm(a), np.linalg.norm(a - b)])
        a = np.array(r.floats(20), t).reshape(10, 2)
        attempt(f"norm {t.__name__}", lambda: [np.linalg.norm(a), np.linalg.norm(a, axis=1), np.linalg.norm(a, axis=0)])
        for n in (2, 3):
            for _ in range(6):
                m, p = np.array(r.floats(n * n), t).reshape(n, n), np.array(r.floats(n * 7), t).reshape(7, n)
                attempt(f"inv {t.__name__} {n}", lambda: np.linalg.inv(m))
                attempt(f"matmul {t.__name__} {n}", lambda: [p @ m, np.dot(p, m.T), m @ p[0], p @ p[1], p.T @ p])
    attempt("singular", np.linalg.inv, np.ones((2, 2)))


def run():
    r = Numbers(7)
    operators(r)
    scalars(r)
    shapes(r)
    indexing(r)
    folds(r)
    functions(r)
    blas(r)
