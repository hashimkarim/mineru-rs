"""Writes one Rust module for one Python module."""

import ast
import importlib
import importlib.util

import scopes
from program import ident

BINOPS = {
    ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div", ast.FloorDiv: "floordiv", ast.Mod: "modulo", ast.Pow: "pow",
    ast.BitAnd: "bitand", ast.BitOr: "bitor", ast.BitXor: "bitxor", ast.LShift: "shl", ast.RShift: "shr", ast.MatMult: "matmul",
}
OPS = {
    ast.Add: "Add", ast.Sub: "Sub", ast.Mult: "Mul", ast.Div: "Div", ast.FloorDiv: "FloorDiv", ast.Mod: "Mod", ast.Pow: "Pow",
    ast.BitAnd: "And", ast.BitOr: "Or", ast.BitXor: "Xor", ast.LShift: "Shl", ast.RShift: "Shr", ast.MatMult: "MatMul",
}
COMPARE = {ast.Eq: "eq", ast.NotEq: "ne", ast.Lt: "lt", ast.LtE: "le", ast.Gt: "gt", ast.GtE: "ge"}

# Builtin types and exceptions, by their Python name.
TYPES = {
    "object": "Object", "type": "Type", "int": "Int", "bool": "Bool", "float": "Float", "str": "Str", "bytes": "Bytes", "bytearray": "ByteArray",
    "memoryview": "MemoryView", "tuple": "Tuple", "list": "List", "dict": "Dict", "set": "Set", "frozenset": "FrozenSet", "range": "Range", "complex": "Complex",
    "slice": "Slice", "property": "Property", "staticmethod": "StaticMethod", "classmethod": "ClassMethod", "IOError": "OSError", "EnvironmentError": "OSError",
}
for _n in """BaseException Exception GeneratorExit KeyboardInterrupt SystemExit ArithmeticError OverflowError ZeroDivisionError
    FloatingPointError AssertionError AttributeError BufferError EOFError ImportError ModuleNotFoundError LookupError IndexError KeyError
    MemoryError NameError UnboundLocalError OSError ConnectionError BrokenPipeError ConnectionRefusedError ConnectionResetError FileExistsError
    FileNotFoundError IsADirectoryError NotADirectoryError PermissionError TimeoutError RuntimeError NotImplementedError RecursionError
    StopIteration StopAsyncIteration SyntaxError SystemError TypeError ValueError UnicodeError UnicodeDecodeError UnicodeEncodeError Warning
    UserWarning RuntimeWarning DeprecationWarning""".split():
    TYPES[_n] = _n
FUNCTIONS = set(
    "len abs min max sum round sorted reversed enumerate zip map filter any all isinstance issubclass getattr setattr delattr hasattr callable id"
    " hash ord chr hex oct bin divmod pow print repr ascii iter next vars format open".split()
)
# Names that a Rust binding may not have because an item owns them.
TAKEN = {"S", "T", "R", "Val", "Args", "Flow", "Ok", "Err", "Some", "None", "Str", "Dict", "Set", "Tuple", "p"}


class E:
    """A Rust expression and what it gives: `val` is a new value, `ref` a
    variable that holds one, the others are plain Rust values."""

    __slots__ = ("code", "kind")

    def __init__(self, code, kind="val"):
        self.code = code
        self.kind = kind


def rust_str(s):
    out = []
    for c in s:
        n = ord(c)
        if c in '"\\':
            out.append("\\" + c)
        elif c == "\n":
            out.append("\\n")
        elif c == "\r":
            out.append("\\r")
        elif c == "\t":
            out.append("\\t")
        elif 0xD800 <= n < 0xE000:
            out.append(f"\\u{{{0x10F800 + n - 0xD800:x}}}")
        elif n < 32 or n == 127 or (n > 127 and not c.isprintable()) or 0x300 <= n < 0x370 or 0x590 <= n < 0x900 or n in (0x200C, 0x200D):
            out.append(f"\\u{{{n:x}}}")
        else:
            out.append(c)
    return '"' + "".join(out) + '"'


class Scope:
    """A function while it is written."""

    def __init__(self, parent, kind):
        self.parent = parent
        self.kind = kind  # module, class, function
        self.names = {}  # Python name -> (rust name, how it is stored)
        self.globals = set()
        self.sure = set()  # names that have a value here
        self.static = {}  # names bound by imports inside the function
        self.cls = None
        self.first = None


class Module:
    def __init__(self, module, config):
        self.m = module
        self.config = config
        self.program = module.program
        self.items = []  # finished functions
        self.lines = []
        self.pool = {}
        self.slots = {}
        self.count = 0
        self.frames = []
        self.scope = Scope(None, "module")
        self.class_names = []
        self.used_defs = set()
        self.borrowing = True

    # ---- small helpers -------------------------------------------------

    def fresh(self, base="t"):
        self.count += 1
        return f"{base}{self.count}_"

    def out(self, line):
        self.lines.append(line)

    def raise_(self, e):
        """Leaves with an exception."""
        for f in reversed(self.frames):
            if f[0] == "try":
                return f"break '{f[1]} Err({e})"
            if f[0] == "fin":
                return f"break '{f[1]} p::Flow::Raise({e})"
        return f"return Err({e})"

    def q(self, code):
        """`?`, to wherever an exception goes from here."""
        for f in reversed(self.frames):
            if f[0] == "try":
                return f"p::t!('{f[1]}, {code})"
            if f[0] == "fin":
                return f"p::f!('{f[1]}, {code})"
        return code + "?"

    def fall(self, code, kind="val"):
        return E(self.q(code), kind)

    def slot(self, name):
        return self.slots.setdefault(name, len(self.slots))

    def konst(self, expr):
        return f"__k({self.pool.setdefault(expr, len(self.pool))})"

    def text(self, s):
        return self.konst(f"Val::str({rust_str(s)})")

    def sym(self, name):
        if name.startswith("__") and not name.endswith("__") and self.class_names:
            name = "_" + self.class_names[-1].lstrip("_") + name
        return f"S::{ident(name)}"

    def own(self, e):
        k = e.kind
        if k == "val":
            return e.code
        if k == "ref":
            return e.code + ".clone()"
        if k == "str":
            return self.text(e.code)
        return {"int": "Val::Int", "float": "Val::Float", "bool": "Val::Bool"}[k] + f"({e.code})"

    def ref(self, e):
        if e.kind == "ref":
            return "&" + e.code if self.borrowing else f"&{e.code}.clone()"
        return "&" + self.own(e)

    def opnd(self, e):
        if e.kind in ("int", "float"):
            return e.code
        if e.kind == "str":
            return "&" + self.text(e.code)
        return self.ref(e)

    def cond(self, e):
        if e.kind == "bool":
            return e.code
        if e.kind == "int":
            return f"({e.code} != 0)"
        if e.kind == "float":
            return f"({e.code} != 0.0)"
        if e.kind == "str":
            return "true" if e.code else "false"
        return self.q(f"p::truthy({self.ref(e)})")

    def args(self, *es):
        return "Args::from([" + ", ".join(self.own(e) for e in es) + "])"

    # ---- names ---------------------------------------------------------

    def local(self, name):
        n = ident(name)
        return n + "_" if n in TAKEN or n in self.config["taken"] else n

    def lookup(self, name):
        """The scope that owns a name, or None for the module."""
        s = self.scope
        first = True
        while s and s.kind != "module":
            if name in s.globals:
                return None
            if (s.kind != "class" or first) and (name in s.names or name in s.static):
                return s
            if s.kind != "class":
                first = False
            s = s.parent
        return None

    def load(self, name):
        s = self.lookup(name)
        if s is not None:
            if name in s.static:
                return self.binding(s.static[name], name)
            if s.kind == "class":
                return self.load_class_name(s, name)
            rust, how = s.names[name]
            if how == "cell":
                return self.fall(f"{rust}.get({rust_str(name)})")
            if how == "this":
                return E(rust, "ref")
            if name in s.sure:
                return E(rust, "ref")
            return self.fall(f"p::bound(&{rust}, {rust_str(name)})", "val_ref")
        if name == "__class__":
            return E("__class__", "ref")
        b = self.m.bindings.get(name)
        if b:
            return self.binding(b, name)
        return self.builtin(name)

    def load_class_name(self, s, name):
        outer = None
        self.scope, saved = s.parent, self.scope
        try:
            if self.lookup(name) is not None or name in self.m.bindings or name in TYPES or name in FUNCTIONS:
                outer = self.load(name)
        finally:
            self.scope = saved
        if outer is None:
            return self.fall(f"p::bound_in(&ns, {self.sym(name)})")
        return E(f"(match ns.get({self.sym(name)}) {{ Some(v) => v, None => {self.own(outer)} }})")

    def builtin(self, name):
        if name in TYPES:
            return E(self.konst(f"p::tval(T::{TYPES[name]})"))
        if name in FUNCTIONS:
            return E(self.konst(f"p::builtins::function(S::{ident(name)}).unwrap_or_default()"))
        if name == "__name__":
            return E(self.m.name, "str")
        if name == "__file__":
            return E("/" + self.m.name.replace(".", "/") + ("/__init__.py" if self.m.is_package else ".py"), "str")
        if name == "__debug__":
            return E("true", "bool")
        if name == "NotImplemented":
            return E("Val::NotImplemented")
        if name == "Ellipsis":
            return E("Val::Ellipsis")
        if name == "globals":
            return E(self.konst('p::Func::raw("globals", |_| p::globals_dict(&module()))'))
        if name == "super":
            return E("super", "super")
        return self.fall(f"p::no_name({rust_str(name)})")

    def rust_path(self, module):
        return module.rust(self.m.crate)

    def member(self, module, item):
        return item if module is self.m else f"{self.rust_path(module)}::{item}"

    def binding(self, b, name):
        kind = b[0]
        if kind == "func":
            _, module, node = b
            return E(self.member(module, f"{ident(node.name)}__f()"))
        if kind == "var":
            _, module, n = b
            if module is self.m:
                return self.fall(f"__g({self.slot(n)})")
            return self.fall(f"{self.member(module, '__get')}({rust_str(n)})") if self.config["dynamic"] else self.fall(f"{self.member(module, f'g__{n}')}()")
        if kind == "snapshot":
            return self.fall(f"__g({self.slot(name)})")
        if kind == "mod":
            return E(self.module_value(b[1]))
        if kind == "native":
            if b[2] in TYPES and b[1] == "builtins":
                return self.builtin(b[2])
            return E(self.konst(f"p::native_attr(&{self.program.natives[b[1]].path}::module(), S::{ident(b[2])})"))
        if kind == "builtin":
            return self.builtin(b[1])
        if kind == "lazy":
            return self.fall(f"p::attr(&{self.member(b[1], 'module()')}, S::{ident(b[2])})")
        return E(self.konst(f"p::stub({rust_str('.'.join(b[1:]))})"))

    def module_value(self, name):
        if name in self.program.modules:
            return self.member(self.program.modules[name], "module()")
        if name in self.program.natives:
            return f"{self.program.natives[name].path}::module()"
        self.program.unknown.setdefault(name, set())
        return self.konst(f"p::stub({rust_str(name)})")

    def static(self, node):
        """The binding that an expression names, if it is known here."""
        if isinstance(node, ast.Name):
            s = self.lookup(node.id)
            if s is not None:
                return s.static.get(node.id)
            if node.id in self.m.bindings:
                return self.m.bindings[node.id]
            if node.id in TYPES or node.id in FUNCTIONS or node.id == "super":
                return ("builtin", node.id)
            return None
        if isinstance(node, ast.Attribute):
            b = self.static(node.value)
            if b and b[0] == "mod":
                full = f"{b[1]}.{node.attr}"
                if b[1] in self.program.modules:
                    m = self.program.modules[b[1]]
                    if node.attr in m.bindings:
                        found = m.bindings[node.attr]
                        return ("var", m, node.attr) if found[0] == "snapshot" else found
                    if full in self.program.modules or full in self.program.natives:
                        return ("mod", full)
                    if "__getattr__" in m.bindings:
                        return ("lazy", m, node.attr)
                    return None
                if full in self.program.natives:
                    return ("mod", full)
                if b[1] in self.program.natives:
                    return ("native", b[1], node.attr)
                return ("mod", full)
        return None

    def store(self, name, value):
        """Assigns an owned value to a name."""
        s = self.lookup(name) if name not in self.scope.globals else None
        if s is None:
            self.out(f"__set({self.slot(name)}, {value});")
        elif s.kind == "class":
            self.out(f"ns.set({self.sym(name)}, {value});")
            s.sure.add(name)
        else:
            rust, how = s.names[name]
            if how == "cell":
                self.out(f"{rust}.set({value});")
            else:
                self.out(f"{rust} = {value};")
                s.sure.add(name)

    # ---- expressions ---------------------------------------------------

    def expr(self, node):
        return getattr(self, "e_" + type(node).__name__)(node)

    def value(self, node):
        """An owned value."""
        return self.own(self.expr(node))

    def e_Constant(self, n):
        v = n.value
        if v is None:
            return E("Val::None")
        if v is True or v is False:
            return E("true" if v else "false", "bool")
        if v is Ellipsis:
            return E("Val::Ellipsis")
        if isinstance(v, int):
            if -(2**63) <= v < 2**63:
                return E(f"{v}i64", "int")
            return E(self.konst(f'p::big_int("{v}")'))
        if isinstance(v, float):
            if v != v or v in (float("inf"), float("-inf")):
                return E("f64::INFINITY", "float")
            return E(f"{v!r}f64", "float")
        if isinstance(v, str):
            return E(v, "str")
        if isinstance(v, bytes):
            return E(self.konst("Val::bytes(b\"" + "".join(chr(b) if 32 <= b < 127 and b not in (34, 92) else f"\\x{b:02x}" for b in v) + "\")"))
        raise NotImplementedError(repr(v))

    def e_Name(self, n):
        e = self.load(n.id)
        return E(f"(*{e.code})", "ref") if e.kind == "val_ref" else e

    def constant(self, node):
        """A Rust expression without context for a constant, or None."""
        if isinstance(node, ast.Constant):
            v = node.value
            if isinstance(v, str):
                return f"Val::str({rust_str(v)})"
            if isinstance(v, bytes) or (isinstance(v, int) and not isinstance(v, bool) and not -(2**63) <= v < 2**63):
                return None
            return self.own(self.e_Constant(node))
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub) and isinstance(node.operand, ast.Constant) and type(node.operand.value) in (int, float):
            return self.own(E(f"(-{self.e_Constant(node.operand).code})", "int" if type(node.operand.value) is int else "float"))
        if isinstance(node, ast.Tuple):
            parts = [self.constant(x) for x in node.elts]
            if all(parts) or not parts:
                return "Val::tuple([" + ", ".join(parts) + "])"
        return None

    def e_Tuple(self, n):
        c = self.constant(n)
        if c:
            return E(self.konst(c))
        if any(isinstance(x, ast.Starred) for x in n.elts):
            return E(f"Val::tuple({self.sequence(n.elts)})")
        return E("Val::tuple([" + ", ".join(self.value(x) for x in n.elts) + "])")

    def sequence(self, elts):
        """A `Vec<Val>` of items, some of them starred."""
        if not any(isinstance(x, ast.Starred) for x in elts):
            return "vec![" + ", ".join(self.value(x) for x in elts) + "]"
        v = self.fresh("v")
        code = f"{{ let mut {v}: Vec<Val> = vec![]; "
        for x in elts:
            if isinstance(x, ast.Starred):
                code += self.q(f"p::extend_vec(&mut {v}, {self.ref(self.expr(x.value))})") + "; "
            else:
                code += f"{v}.push({self.value(x)}); "
        return code + f"{v} }}"

    def e_List(self, n):
        return E(f"Val::list({self.sequence(n.elts)})")

    def constant_set(self, n):
        """A set of constants as the frozenset CPython loads from a `.pyc`, which
        fixes the order of its items; None if they are not all constants."""
        parts = [self.constant(x) for x in n.elts]
        if not all(parts):
            return None
        order = self.m.constant_set([ast.literal_eval(x) for x in n.elts])
        return self.konst("p::const_set([" + ", ".join(self.constant(ast.parse(repr(x), mode="eval").body) for x in order) + "])")

    def e_Set(self, n):
        fixed = self.constant_set(n) if len(n.elts) > 2 or getattr(n, "frozen", False) else None
        if fixed:
            return E(fixed if getattr(n, "frozen", False) else self.q(f"p::literal_set(&{fixed})"))
        return self.fall(f"p::set_of({self.sequence(n.elts)})")

    def e_Dict(self, n):
        if not n.keys:
            return E("Val::dict(Default::default())")
        d = self.fresh("d")
        code = f"{{ let mut {d} = p::Dict::with_capacity({len(n.keys)}); "
        for k, v in zip(n.keys, n.values):
            if k is None:
                code += self.q(f"p::builtins::dict_update(&mut {d}, {self.ref(self.expr(v))})") + "; "
            else:
                code += self.q(f"{d}.insert({self.value(k)}, {self.value(v)})") + "; "
        return E(code + f"Val::dict({d}) }}")

    def e_JoinedStr(self, n):
        s = self.fresh("s")
        code = f"{{ let mut {s} = String::new(); " + self.pieces(s, n.values)
        return E(code + f"Val::str({s}) }}")

    def pieces(self, s, values):
        code = ""
        for v in values:
            if isinstance(v, ast.Constant):
                code += f"{s}.push_str({rust_str(v.value)}); "
                continue
            conv = " " if v.conversion == -1 else chr(v.conversion)
            spec = '""'
            if v.format_spec:
                parts = v.format_spec.values
                if all(isinstance(x, ast.Constant) for x in parts):
                    spec = rust_str("".join(x.value for x in parts))
                else:
                    f = self.fresh("s")
                    # The value comes before its format.
                    t = self.fresh()
                    code += f"let {t} = {self.value(v.value)}; let mut {f} = String::new(); " + self.pieces(f, parts)
                    code += self.q(f"p::piece(&mut {s}, &{t}, '{conv}', &{f})") + "; "
                    continue
            code += self.q(f"p::piece(&mut {s}, {self.ref(self.expr(v.value))}, '{conv}', {spec})") + "; "
        return code

    def e_FormattedValue(self, n):
        return self.e_JoinedStr(ast.JoinedStr(values=[n]))

    def e_Attribute(self, n):
        b = self.static(n)
        if b:
            return self.binding(b, n.attr)
        v = self.expr(n.value)
        if v.kind == "super":
            return self.fall(f"p::super_attr({self.super_parts(v)}, {self.sym(n.attr)})")
        return self.fall(f"p::attr({self.ref(v)}, {self.sym(n.attr)})")

    def super_parts(self, v):
        if v.code != "super":
            return v.code
        s = self.scope
        while s.kind != "function" or s.first is None:
            s = s.parent
        name = s.first
        return f"{self.ref(self.class_value())}, {self.ref(self.e_Name(ast.Name(name)))}"

    def class_value(self):
        s = self.scope
        while s and s.cls is None:
            s = s.parent
        how, name = s.cls
        if how == "global":
            return self.fall(f"__g({self.slot(name)})")
        return self.load("__class__")

    def e_Subscript(self, n):
        v = self.expr(n.value)
        i = n.slice
        if isinstance(i, ast.Slice):
            parts = [self.expr(x) if x else E("Val::None") for x in (i.lower, i.upper, i.step)]
            return self.fall(f"p::slice({self.ref(v)}, " + ", ".join(self.ref(x) for x in parts) + ")")
        k = self.expr(i)
        if k.kind == "int":
            return self.fall(f"p::at({self.ref(v)}, {k.code})")
        return self.fall(f"p::getitem({self.ref(v)}, {self.ref(k)})")

    def e_Slice(self, n):
        parts = [self.value(x) if x else "Val::None" for x in (n.lower, n.upper, n.step)]
        return self.fall("p::construct(T::Slice, Args::from([" + ", ".join(parts) + "]))")

    def e_UnaryOp(self, n):
        e = self.expr(n.operand)
        if isinstance(n.op, ast.Not):
            return E("!" + self.cond(e), "bool")
        if isinstance(n.op, ast.USub) and isinstance(n.operand, ast.Constant) and e.kind in ("int", "float"):
            return E(f"(-{e.code})", e.kind)
        f = {ast.USub: "neg", ast.UAdd: "pos", ast.Invert: "invert"}[type(n.op)]
        return self.fall(f"p::{f}({self.opnd(e)})")

    def e_BinOp(self, n):
        c = self.fold(n)
        if c is not None:
            return self.e_Constant(ast.Constant(c)) if c >= 0 else E(f"({c!r}{'i64' if isinstance(c, int) else 'f64'})", "int" if isinstance(c, int) else "float")
        a, b = self.expr(n.left), self.expr(n.right)
        return self.fall(f"p::{BINOPS[type(n.op)]}({self.opnd(a)}, {self.opnd(b)})")

    def fold(self, n):
        """The value of arithmetic on literal numbers, as CPython folds it."""
        if any(not isinstance(x, (ast.BinOp, ast.UnaryOp, ast.Constant, ast.operator, ast.unaryop)) for x in ast.walk(n)):
            return None
        try:
            v = eval(compile(ast.Expression(n), "", "eval"), {})
        except Exception:
            return None
        if type(v) is int and -(2**63) <= v < 2**63 or type(v) is float and v == v and abs(v) != float("inf"):
            return v
        return None

    def e_BoolOp(self, n):
        es = [self.expr(v) for v in n.values]
        if all(e.kind == "bool" for e in es):
            return E("(" + (" && " if isinstance(n.op, ast.And) else " || ").join(e.code for e in es) + ")", "bool")
        code = self.own(es[-1])
        for e in reversed(es[:-1]):
            t = self.fresh()
            test = "" if isinstance(n.op, ast.And) else "!"
            if e.kind == "bool":
                rest = "false" if isinstance(n.op, ast.And) else "true"
                code = f"if {test}{e.code} {{ {code} }} else {{ Val::Bool({rest}) }}"
            else:
                code = f"{{ let {t} = {self.own(e)}; if {test}{self.q(f'p::truthy(&{t})')} {{ {code} }} else {{ {t} }} }}"
        return E(f"({code})" if code.startswith("if") else code)

    def test(self, node):
        """A Rust `bool` for a condition."""
        if isinstance(node, ast.BoolOp):
            return "(" + (" && " if isinstance(node.op, ast.And) else " || ").join(self.test(v) for v in node.values) + ")"
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
            return "!" + self.test(node.operand)
        if isinstance(node, ast.Compare):
            return self.compare(node, True)
        if isinstance(node, ast.NamedExpr):
            return self.q(f"p::truthy(&{self.value(node)})")
        return self.cond(self.expr(node))

    def e_Compare(self, n):
        plain = all(isinstance(o, (ast.Is, ast.IsNot, ast.In, ast.NotIn)) for o in n.ops)
        if plain:
            return E(self.compare(n, True), "bool")
        if len(n.ops) == 1:
            a, b = self.expr(n.left), self.expr(n.comparators[0])
            if self.config["arrays"]:
                return self.fall(f"p::{COMPARE[type(n.ops[0])]}_v({self.opnd(a)}, {self.opnd(b)})")
        return E(self.compare(n, True), "bool")

    def compare(self, n, _):
        left = self.expr(n.left)
        if len(n.ops) == 1:
            return self.one_compare(left, n.ops[0], self.expr(n.comparators[0]), n.comparators[0])
        code, t = "{ ", self.fresh()
        kind = left.kind if left.kind in ("int", "float") else None
        code += f"let {t} = {left.code if kind else self.own(left)}; "
        left = E(t, kind or "ref")
        saved, self.borrowing = self.borrowing, True
        for i, (op, c) in enumerate(zip(n.ops, n.comparators)):
            self.borrowing = saved
            right = self.expr(c)
            self.borrowing = True
            if i + 1 < len(n.ops):
                u = self.fresh()
                k = right.kind if right.kind in ("int", "float") else None
                code += f"let {u} = {right.code if k else self.own(right)}; "
                right = E(u, k or "ref")
                code += f"if !{self.one_compare(left, op, right, c)} {{ false }} else {{ "
                left = right
            else:
                code += self.one_compare(left, op, right, c)
        self.borrowing = saved
        return "(" + code + " }" * len(n.ops) + ")"

    def one_compare(self, a, op, b, node):
        if isinstance(op, (ast.Is, ast.IsNot)):
            no = "!" if isinstance(op, ast.IsNot) else ""
            if b.code == "Val::None":
                return f"{no}{self.ref(a)[1:] if a.kind == 'ref' else a.code if a.kind == 'val' else self.own(a)}.is_none()"
            return f"{no}p::same({self.ref(a)}, {self.ref(b)})"
        if isinstance(op, (ast.In, ast.NotIn)):
            no = "!" if isinstance(op, ast.NotIn) else ""
            if isinstance(node, (ast.Set, ast.List, ast.Tuple)):
                c = [self.constant(x) for x in node.elts]
                if all(c):
                    b = E(self.constant_set(node) if isinstance(node, ast.Set) else self.konst("Val::tuple([" + ", ".join(c) + "])"))
            return no + self.q(f"p::contains({self.ref(b)}, {self.ref(a)})")
        f = COMPARE[type(op)]
        if f in ("eq", "ne") and "str" in (a.kind, b.kind) and a.kind != b.kind:
            s, v = (a, b) if a.kind == "str" else (b, a)
            return ("!" if f == "ne" else "") + self.q(f"p::eq_str({self.ref(v)}, {rust_str(s.code)})")
        return self.q(f"p::{f}({self.opnd(a)}, {self.opnd(b)})")

    def e_IfExp(self, n):
        t = self.test(n.test)
        saved = set(self.scope.sure)
        a = self.expr(n.body)
        self.scope.sure = set(saved)
        b = self.expr(n.orelse)
        self.scope.sure = saved
        if a.kind == b.kind and a.kind in ("int", "float", "bool"):
            return E(f"(if {t} {{ {a.code} }} else {{ {b.code} }})", a.kind)
        return E(f"(if {t} {{ {self.own(a)} }} else {{ {self.own(b)} }})")

    def e_NamedExpr(self, n):
        t = self.fresh()
        saved, self.lines = self.lines, []
        v = self.value(n.value)
        self.store(n.target.id, f"{t}.clone()")
        code = f"{{ let {t} = {v}; " + " ".join(self.lines) + f" {t} }}"
        self.lines = saved
        return E(code)

    def e_Lambda(self, n):
        return E(self.function(n, "<lambda>"))

    def e_Yield(self, n):
        v = self.value(n.value) if n.value else "Val::None"
        return self.fall(f"y__.give({v}).await")

    def e_YieldFrom(self, n):
        return self.fall(f"y__.from({self.ref(self.expr(n.value))}).await")

    def e_Await(self, n):
        return self.fall(f"p::wait_for({self.value(n.value)}).await")

    def e_Starred(self, n):
        raise NotImplementedError("starred")

    # ---- comprehensions ------------------------------------------------

    def loops(self, comp, inner):
        """The nested loops of a comprehension around the code of `inner`."""
        scope = Scope(self.scope, "comp")
        outer = self.scope
        scope.cls, scope.first = outer.cls, outer.first
        code, close = "", ""
        first = True
        shared = set()
        for f, _ in self.inner_functions(comp):
            shared |= scopes.free(f)
        for g in comp.generators:
            if not first:
                self.scope = scope
            source = self.iterator(g.iter)
            first = False
            self.scope = scope
            it, t = self.fresh("it"), self.fresh()
            names = list(dict.fromkeys(x.id for x in scopes.targets(g.target)))
            for x in names:
                scope.names[x] = (self.local(x), "plain")
            code += f"let mut {it} = {source}; while let Some({t}) = {self.q(f'{it}.next()')} {{ "
            code += "".join(f"let mut {self.local(x)} = Val::Unbound; " for x in names)
            saved, self.lines = self.lines, []
            self.assign(g.target, t)
            code += " ".join(self.lines) + " "
            self.lines = saved
            for c in g.ifs:
                code += f"if !{self.test(c)} {{ continue; }} "
            close += " }"
        code += inner()
        self.scope = outer
        return code + close

    def inner_functions(self, comp):
        b = scopes.Bindings()
        parts = [comp.elt] if not isinstance(comp, ast.DictComp) else [comp.key, comp.value]
        for g in comp.generators:
            parts += g.ifs + [g.iter]
        for x in parts:
            b.visit(x)
        return b.inner

    def e_ListComp(self, n):
        v = self.fresh("v")
        body = self.loops(n, lambda: f"{v}.push({self.value(n.elt)});")
        return E(f"{{ let mut {v}: Vec<Val> = vec![]; {body} Val::list({v}) }}")

    def collected(self, n):
        """A generator expression that is used up at once, as a `Vec`."""
        v = self.fresh("v")
        body = self.loops(n, lambda: f"{v}.push({self.value(n.elt)});")
        return f"{{ let mut {v}: Vec<Val> = vec![]; {body} {v} }}"

    def e_SetComp(self, n):
        v = self.fresh("v")
        body = self.loops(n, lambda: self.q(f"{v}.add({self.value(n.elt)})") + ";")
        return E(f"{{ let mut {v} = p::Set::new(); {body} Val::set({v}) }}")

    def e_DictComp(self, n):
        v = self.fresh("d")
        body = self.loops(n, lambda: self.q(f"{v}.insert({self.value(n.key)}, {self.value(n.value)})") + ";")
        return E(f"{{ let mut {v} = p::Dict::new(); {body} Val::dict({v}) }}")

    def e_GeneratorExp(self, n):
        """A generator that may outlive this expression."""
        first = n.generators[0]
        fn = ast.FunctionDef(
            name="<genexpr>",
            args=ast.arguments(posonlyargs=[], args=[ast.arg(arg=".0")], kwonlyargs=[], kw_defaults=[], defaults=[]),
            body=[], decorator_list=[],
        )
        body = ast.Expr(ast.Yield(n.elt))
        for i, g in reversed(list(enumerate(n.generators))):
            stmts = [body]
            for c in reversed(g.ifs):
                stmts = [ast.If(c, stmts, [])]
            body = ast.For(g.target, ast.Name(".0", ast.Load()) if i == 0 else g.iter, stmts, [])
        fn.body = [body]
        ast.fix_missing_locations(fn)
        start = self.fall(f"p::builtins::iter_value({self.ref(self.expr(first.iter))})")
        f = self.function(fn, "<genexpr>", force_generator=True)
        return self.fall(f"p::call1(&{f}, {self.own(start)})")

    def iterator(self, node):
        """An `It` over an expression."""
        if isinstance(node, ast.GeneratorExp):
            return self.q(f"p::iter({self.ref(self.e_GeneratorExp(node))})")
        if isinstance(node, ast.Call) and not node.keywords and not any(isinstance(a, ast.Starred) for a in node.args):
            b = self.static(node.func)
            if b == ("builtin", "range"):
                return self.q(f"p::range_iter(&[{', '.join(self.value(a) for a in node.args)}])")
            if b == ("builtin", "enumerate"):
                start = self.ref(self.expr(node.args[1])) if len(node.args) > 1 else "&Val::Unbound"
                return self.q(f"p::builtins::enumerate({self.ref(self.expr(node.args[0]))}, {start})")
            if b == ("builtin", "zip"):
                return self.q(f"p::builtins::zip(Args::from([{', '.join(self.value(a) for a in node.args)}]))")
            if b == ("builtin", "reversed"):
                return self.q(f"p::builtins::reversed({self.ref(self.expr(node.args[0]))})")
        return self.q(f"p::iter({self.ref(self.expr(node))})")

    # ---- calls ---------------------------------------------------------

    def call_args(self, n):
        """`Args` for the arguments of a call."""
        simple = not any(isinstance(a, ast.Starred) for a in n.args) and all(k.arg for k in n.keywords)
        if simple:
            code = "Args::from([" + ", ".join(self.value(a) for a in n.args) + "])" if n.args else "Args::default()"
            for k in n.keywords:
                code += f".with(S::{ident(k.arg)}, {self.value(k.value)})"
            return code
        a = self.fresh("a")
        code = f"{{ let mut {a} = Args::default(); "
        for x in n.args:
            if isinstance(x, ast.Starred):
                code += self.q(f"{a}.extend({self.ref(self.expr(x.value))})") + "; "
            else:
                code += f"{a}.push({self.value(x)}); "
        for k in n.keywords:
            if k.arg:
                code += f"{a} = {a}.with(S::{ident(k.arg)}, {self.value(k.value)}); "
            else:
                code += self.q(f"{a}.extend_kw({self.ref(self.expr(k.value))})") + "; "
        return code + f"{a} }}"

    def e_Call(self, n):
        f = n.func
        b = self.static(f)
        if b:
            kind = b[0]
            if kind == "builtin":
                e = self.builtin_call(b[1], n)
                if e:
                    return e
            elif kind == "func":
                e = self.direct_call(b[1], b[2], n)
                if e:
                    return e
            elif kind == "native":
                native = self.program.natives[b[1]]
                if b[2] in native.functions:
                    e = self.native_call(b, n)
                    if e:
                        return e
                    return self.fall(f"{native.path}::{native.functions[b[2]]}({self.call_args(n)})")
            return self.fall(f"p::call({self.ref(self.binding(b, ''))}, {self.call_args(n)})")
        if isinstance(f, ast.Attribute):
            v = self.expr(f.value)
            if v.kind == "super":
                return self.fall(f"p::super_call({self.super_parts(v)}, {self.sym(f.attr)}, {self.call_args(n)})")
            if f.attr == "join" and len(n.args) == 1 and isinstance(n.args[0], ast.GeneratorExp):
                return self.fall(f"p::call_method({self.ref(v)}, S::join, Args::from([Val::list({self.collected(n.args[0])})]))")
            if v.kind == "str" and f.attr == "join" and len(n.args) == 1 and not isinstance(n.args[0], ast.Starred):
                return self.fall(f"p::strs::join({rust_str(v.code)}, {self.ref(self.expr(n.args[0]))})")
            return self.fall(f"p::call_method({self.ref(v)}, {self.sym(f.attr)}, {self.call_args(n)})")
        return self.fall(f"p::call({self.ref(self.expr(f))}, {self.call_args(n)})")

    def native_call(self, b, n):
        """Functions of `math` on plain numbers need no argument list."""
        if b[1] == "math" and not n.keywords and len(n.args) == 1 and not isinstance(n.args[0], ast.Starred):
            fast = {"isfinite": "bool", "isnan": "bool", "isinf": "bool", "sqrt": "float", "ceil": "val", "floor": "val", "cos": "float", "sin": "float"}
            if b[2] in fast:
                return self.fall(f"p::math::{b[2]}_of({self.opnd(self.expr(n.args[0]))})", fast[b[2]])
        if b[1] == "math" and b[2] == "hypot" and len(n.args) == 2 and not n.keywords and not any(isinstance(a, ast.Starred) for a in n.args):
            return self.fall(f"p::math::hypot_of({self.opnd(self.expr(n.args[0]))}, {self.opnd(self.expr(n.args[1]))})", "float")
        if b[1] in ("typing", "typing_extensions") and b[2] == "cast":
            return self.expr(n.args[1])
        return None

    def direct_call(self, module, node, n):
        """Calls a translated function, its parameters matched here."""
        a = node.args
        if any(isinstance(x, ast.Starred) for x in n.args) or any(not k.arg for k in n.keywords):
            return None
        positional = a.posonlyargs + a.args
        if len(n.args) > len(positional) and not a.vararg:
            return None
        order = [p.arg for p in positional]
        given = {}
        for p, x in zip(order, n.args):
            given[p] = x
        rest = n.args[len(positional):]
        extra = []
        for k in n.keywords:
            if k.arg in given:
                return None
            if k.arg in order or k.arg in [p.arg for p in a.kwonlyargs]:
                given[k.arg] = k.value
            elif a.kwarg:
                extra.append(k)
            else:
                return None
        all_params = order + ([a.vararg.arg] if a.vararg else []) + [p.arg for p in a.kwonlyargs] + ([a.kwarg.arg] if a.kwarg else [])
        defaults = dict(zip(order[len(order) - len(a.defaults):], a.defaults))
        defaults |= {p.arg: d for p, d in zip(a.kwonlyargs, a.kw_defaults) if d is not None}
        # Arguments are evaluated in the order of the call.
        want = [p for p in all_params if p in given]
        have = order[: len(n.args)] + [k.arg for k in n.keywords if k.arg in given]
        lets, codes = "", {}
        if want == have or sum(self.constant(given[p]) is None for p in have) < 2:
            for p in want:
                codes[p] = self.value(given[p])
        else:
            for p in have:
                if self.constant(given[p]) is not None:
                    codes[p] = self.value(given[p])
                    continue
                t = self.fresh()
                lets += f"let {t} = {self.value(given[p])}; "
                codes[p] = t
        out = []
        for p in all_params:
            if p in codes:
                out.append(codes[p])
            elif a.vararg and p == a.vararg.arg:
                out.append(f"Val::tuple({self.sequence(rest)})" if rest else "Val::tuple([])")
            elif a.kwarg and p == a.kwarg.arg:
                if extra:
                    out.append(self.own(self.e_Dict(ast.Dict([ast.Constant(k.arg) for k in extra], [k.value for k in extra]))))
                else:
                    out.append("Val::dict(Default::default())")
            elif p in defaults:
                c = self.constant(defaults[p])
                if c and c.startswith(("Val::str", "Val::tuple")):
                    c = self.konst(c)
                if not c:
                    c = self.q(f"{self.member(module, '__default')}({rust_str(node.name + '.' + p)})") if module is not self.m else self.q(f"__g({self.slot(node.name + '.' + p)})")
                out.append(c)
            else:
                return None
        code = f"{self.member(module, ident(node.name))}({', '.join(out)})"
        if lets:
            return E("{ " + lets + self.q(code) + " }")
        return self.fall(code)

    def lambda_key(self, node):
        return self.value(node)

    def builtin_call(self, name, n):
        a = n.args
        starred = any(isinstance(x, ast.Starred) for x in a) or any(not k.arg for k in n.keywords)
        kw = {k.arg: k.value for k in n.keywords}
        one = len(a) == 1 and not kw and not starred
        gen = one and isinstance(a[0], ast.GeneratorExp)
        if name == "super":
            return E("super" if not a else f"{self.ref(self.expr(a[0]))}, {self.ref(self.expr(a[1]))}", "super")
        if starred:
            if name in TYPES:
                return self.fall(f"p::construct(T::{TYPES[name]}, {self.call_args(n)})")
            if name in ("min", "max", "sorted", "print"):
                return self.fall(f"p::builtins::{name}({self.call_args(n)})")
            return None
        if name in ("any", "all") and gen:
            r = self.fresh("r")
            label = self.fresh("any")
            want = name == "any"
            test = "" if want else "!"
            body = self.loops(a[0], lambda: f"if {test}{self.test(a[0].elt)} {{ break '{label} {str(want).lower()}; }}")
            # The label belongs to a block, so `continue` inside still works.
            return E(f"'{label}: {{ {body} {str(not want).lower()} }}", "bool")
        if name == "next" and a and isinstance(a[0], ast.GeneratorExp) and not kw:
            label = self.fresh("next")
            body = self.loops(a[0], lambda: f"break '{label} {self.value(a[0].elt)};")
            end = self.value(a[1]) if len(a) > 1 else self.q("p::stop_iteration()")
            return E(f"'{label}: {{ {body} {end} }}")
        if gen:
            items = lambda: self.collected(a[0])
            made = {
                "list": lambda: E(f"Val::list({items()})"),
                "tuple": lambda: E(f"Val::tuple({items()})"),
                "sum": lambda: self.fall(f"p::builtins::sum(p::owned({items()}), Val::Int(0))"),
                "set": lambda: self.fall(f"p::set_of({items()})"),
                "frozenset": lambda: self.fall(f"p::frozenset_of({items()})"),
                "dict": lambda: self.fall(f"p::construct(T::Dict, Args::from([Val::list({items()})]))"),
                "min": lambda: self.fall(f"p::builtins::extreme(&mut p::owned({items()}), None, None, p::Cmp::Lt)"),
                "max": lambda: self.fall(f"p::builtins::extreme(&mut p::owned({items()}), None, None, p::Cmp::Gt)"),
                "sorted": lambda: self.fall(f"p::builtins::sorted(Args::from([Val::list({items()})]))"),
            }.get(name)
            if made:
                return made()
        if name in ("min", "max", "sorted", "sum") and a and isinstance(a[0], ast.GeneratorExp) and len(a) == 1:
            code = f"Args::from([Val::list({self.collected(a[0])})])"
            for k in n.keywords:
                code += f".with(S::{ident(k.arg)}, {self.value(k.value)})"
            if name != "sum":
                return self.fall(f"p::builtins::{name}({code})")
        if name in ("min", "max") and len(a) == 2 and not kw:
            return self.fall(f"p::builtins::{name}2({self.value(a[0])}, {self.value(a[1])})")
        if name in ("min", "max", "sorted", "print", "getattr"):
            if name == "getattr" and isinstance(a[1], ast.Constant) and not kw:
                v = self.ref(self.expr(a[0]))
                if len(a) == 2:
                    return self.fall(f"p::attr({v}, S::{ident(a[1].value)})")
                return self.fall(f"p::attr_or({v}, S::{ident(a[1].value)}, {self.value(a[2])})")
            return self.fall(f"p::builtins::{name}({self.call_args(n)})")
        if name == "isinstance" and len(a) == 2:
            t = self.static(a[1])
            v = self.expr(a[0])
            if t and t[0] == "builtin" and t[1] in TYPES:
                return E(f"p::is_a({self.ref(v)}, T::{TYPES[t[1]]})", "bool")
            if isinstance(a[1], ast.Tuple) and self.borrowing and v.kind == "ref":
                ts = [self.static(x) for x in a[1].elts]
                if all(t and t[0] == "builtin" and t[1] in TYPES for t in ts):
                    return E("(" + " || ".join(f"p::is_a({self.ref(v)}, T::{TYPES[t[1]]})" for t in ts) + ")", "bool")
            return self.fall(f"p::isinstance({self.ref(v)}, {self.ref(self.expr(a[1]))})", "bool")
        if name == "hasattr" and isinstance(a[1], ast.Constant):
            return self.fall(f"p::has_attr({self.ref(self.expr(a[0]))}, S::{ident(a[1].value)})", "bool")
        if name == "issubclass":
            return self.fall(f"p::issubclass({self.ref(self.expr(a[0]))}, {self.ref(self.expr(a[1]))})", "bool")
        if name == "callable" and one:
            return E(f"p::callable({self.ref(self.expr(a[0]))})", "bool")
        if one:
            v = lambda: self.ref(self.expr(a[0]))
            simple = {
                "len": ("p::len", "int"), "abs": ("p::builtins::abs", "val"), "ord": ("p::builtins::ord", "val"), "chr": ("p::builtins::chr", "val"),
                "bool": ("p::truthy", "bool"), "float": ("p::builtins::float", "val"), "int": ("p::builtins::to_int", "val"),
                "hash": ("p::hash_of", "int"), "next": ("p::builtins::next", "val"), "vars": ("p::builtins::vars", "val"),
            }
            if name in simple:
                f, kind = simple[name]
                return self.fall(f"{f}({v()})", kind)
            if name == "str":
                return E(f"Val::Str({self.q(f'p::str({v()})')})")
            if name == "repr":
                return E(f"Val::Str({self.q(f'p::repr({v()})')})")
            if name == "list":
                return E(f"Val::list({self.q(f'p::to_vec({v()})')})")
            if name == "id":
                return E(f"p::builtins::id({v()})")
            if name == "type":
                return E(f"Val::Class(p::class_of({v()}))")
            if name == "sum":
                return self.fall(f"p::builtins::sum({self.iterator(a[0])}, Val::Int(0))")
            if name in ("any", "all"):
                return self.fall(f"p::builtins::{name}(&mut {self.iterator(a[0])})", "bool")
            if name == "round":
                return self.fall(f"p::builtins::round({v()}, &Val::Unbound)")
        if name == "round" and len(a) == 2:
            return self.fall(f"p::builtins::round({self.ref(self.expr(a[0]))}, {self.ref(self.expr(a[1]))})")
        if name in ("list", "tuple", "set", "dict") and not a and not kw:
            return E({"list": "Val::list(vec![])", "tuple": "Val::tuple([])", "set": "Val::set(Default::default())", "dict": "Val::dict(Default::default())"}[name])
        if name in TYPES:
            return self.fall(f"p::construct(T::{TYPES[name]}, {self.call_args(n)})")
        return None

    # ---- statements ----------------------------------------------------

    def block(self, stmts):
        for s in stmts:
            self.stmt(s)

    def stmt(self, n):
        # An assignment inside an expression may not happen while a variable
        # is borrowed by the same expression.
        saved = self.borrowing
        if not isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.If, ast.For, ast.While, ast.Try, ast.With)):
            self.borrowing = not any(isinstance(x, ast.NamedExpr) for x in ast.walk(n))
        getattr(self, "s_" + type(n).__name__)(n)
        self.borrowing = saved

    def head(self, node, f):
        """Runs `f` with borrowing decided by one part of a statement."""
        saved = self.borrowing
        self.borrowing = not any(isinstance(x, ast.NamedExpr) for x in ast.walk(node))
        r = f(node)
        self.borrowing = saved
        return r

    def s_Expr(self, n):
        if isinstance(n.value, ast.Constant):
            return
        self.out(self.expr(n.value).code + ";")

    def s_Pass(self, n):
        pass

    def s_Return(self, n):
        v = self.value(n.value) if n.value else "Val::None"
        for f in reversed(self.frames):
            if f[0] == "fin":
                self.out(f"break '{f[1]} p::Flow::Return({v});")
                return
        self.out(f"return Ok({v});")

    def leave_loop(self, kind):
        for f in reversed(self.frames):
            if f[0] == "loop":
                label = f[1] if kind == "continue" or not f[2] else f[2]
                self.out(f"{kind} '{label};")
                return
            if f[0] == "fin":
                self.out(f"break '{f[1]} p::Flow::{kind.title()};")
                return

    def s_Break(self, n):
        self.leave_loop("break")

    def s_Continue(self, n):
        self.leave_loop("continue")

    def s_Assert(self, n):
        t = self.head(n.test, self.test)
        self.out(f"if !{t} {{")
        m = f"{self.own(self.expr(n.msg))}" if n.msg else None
        e = f"p::raised(p::construct(T::AssertionError, Args::from([{m}])).unwrap_or_else(|e| e.val()))" if m else 'p::exc(T::AssertionError, "")'
        self.out(self.raise_(e) + ";")
        self.out("}")

    def s_Raise(self, n):
        handled = next((f[1] for f in reversed(self.frames) if f[0] == "handler"), None)
        if n.exc is None:
            self.out((self.raise_(f"{handled}.clone()") if handled else self.raise_('p::exc(T::RuntimeError, "No active exception to reraise")')) + ";")
            return
        v = self.value(n.exc)
        if n.cause:
            e = f"p::raised_from({v}, {self.value(n.cause)})"
        else:
            e = f"p::raised({v})"
        if handled:
            e += f".during(&{handled})"
        self.out(f"{{ let e = {e}; {self.raise_('e')}; }}")

    def s_Global(self, n):
        pass

    s_Nonlocal = s_Global

    def s_Delete(self, n):
        for t in n.targets:
            self.delete(t)

    def delete(self, t):
        if isinstance(t, ast.Name):
            s = self.lookup(t.id)
            if s is None:
                self.out(f"__set({self.slot(t.id)}, Val::Unbound);")
            elif s.kind == "class":
                self.out(f"ns.remove(S::{ident(t.id)});")
            else:
                rust, how = s.names[t.id]
                self.out(f"{rust}.set(Val::Unbound);" if how == "cell" else f"{rust} = Val::Unbound;")
                s.sure.discard(t.id)
        elif isinstance(t, ast.Attribute):
            self.out(self.q(f"p::del_attr({self.ref(self.expr(t.value))}, {self.sym(t.attr)})") + ";")
        elif isinstance(t, ast.Subscript):
            k = self.value(t.slice)
            self.out(self.q(f"p::delitem({self.ref(self.expr(t.value))}, &{k})") + ";")
        else:
            for x in t.elts:
                self.delete(x)

    def s_Assign(self, n):
        t = n.targets[0]
        if len(n.targets) == 1 and isinstance(t, ast.Name):
            self.store(t.id, self.value(n.value))
            return
        if len(n.targets) == 1 and isinstance(t, ast.Tuple) and isinstance(n.value, ast.Tuple) and len(t.elts) == len(n.value.elts) \
                and not any(isinstance(x, ast.Starred) for x in t.elts + n.value.elts):
            temps = []
            for v in n.value.elts:
                temps.append(self.fresh())
                self.out(f"let {temps[-1]} = {self.value(v)};")
            for x, v in zip(t.elts, temps):
                self.assign(x, v)
            return
        v = self.fresh()
        self.out(f"let {v} = {self.value(n.value)};")
        for i, t in enumerate(n.targets):
            self.assign(t, v if i + 1 == len(n.targets) else v + ".clone()")

    def assign(self, t, v):
        """Assigns the owned value `v`, a simple expression, to a target."""
        if isinstance(t, ast.Name):
            self.store(t.id, v)
        elif isinstance(t, ast.Attribute):
            self.out(self.q(f"p::set_attr({self.ref(self.expr(t.value))}, {self.sym(t.attr)}, {v})") + ";")
        elif isinstance(t, ast.Subscript):
            o = self.ref(self.expr(t.value))
            self.out(self.q(f"p::setitem({o}, {self.ref(self.expr(t.slice))}, {v})") + ";")
        elif isinstance(t, ast.Starred):
            self.assign(t.value, v)
        else:
            star = next((i for i, x in enumerate(t.elts) if isinstance(x, ast.Starred)), None)
            names = [self.fresh() for _ in t.elts]
            if star is None:
                self.out(f"let [{', '.join(names)}] = {self.q(f'p::unpack::<{len(names)}>(&{v})')};")
            else:
                r = self.fresh("r")
                self.out(f"let mut {r} = {self.q(f'p::unpack_rest(&{v}, {star}, {len(names) - star - 1})')}.into_iter();")
                for x in names:
                    self.out(f"let {x} = {r}.next().unwrap_or_default();")
            for x, name in zip(t.elts, names):
                self.assign(x, name)

    def s_AnnAssign(self, n):
        if self.scope.kind == "class" and isinstance(n.target, ast.Name):
            text = ast.unparse(n.annotation)
            value = "p::no_annotation"
            if self.reads_annotations:
                value = "|| Ok(" + self.annotation(n.annotation) + ")"
            self.out(f"ns.annotate(S::{ident(n.target.id)}, {rust_str(text)}, {value});")
        if n.value is not None:
            self.assign(n.target, self.value(n.value))

    def annotation(self, node):
        saved, self.frames = self.frames, []
        scope, self.scope = self.scope, Scope(None, "module")
        try:
            if isinstance(node, ast.Constant) and isinstance(node.value, str):
                node = ast.parse(node.value, mode="eval").body
            return self.value(node)
        finally:
            self.frames, self.scope = saved, scope

    def s_AugAssign(self, n):
        t, op = n.target, OPS[type(n.op)]
        if isinstance(t, ast.Name):
            s = self.lookup(t.id)
            v = self.expr(n.value)
            if s is not None and s.kind != "class" and s.names[t.id][1] == "plain" and t.id in s.sure:
                rust = s.names[t.id][0]
                self.out(self.q(f"p::augment(p::Op::{op}, {self.own(v)}, &mut {rust})") + ";")
                return
            self.store(t.id, self.q(f"p::inplace(p::Op::{op}, {self.ref(self.e_Name(t))}, {self.opnd(v)})"))
        elif isinstance(t, ast.Attribute):
            o = self.fresh()
            self.out(f"let {o} = {self.value(t.value)};")
            v = self.fresh()
            self.out(f"let {v} = {self.q(f'p::attr(&{o}, {self.sym(t.attr)})')};")
            self.out(f"let {v} = {self.q(f'p::inplace(p::Op::{op}, &{v}, {self.opnd(self.expr(n.value))})')};")
            self.out(self.q(f"p::set_attr(&{o}, {self.sym(t.attr)}, {v})") + ";")
        else:
            o, k, v = self.fresh(), self.fresh(), self.fresh()
            self.out(f"let {o} = {self.value(t.value)}; let {k} = {self.value(t.slice)};")
            self.out(f"let {v} = {self.q(f'p::getitem(&{o}, &{k})')};")
            self.out(f"let {v} = {self.q(f'p::inplace(p::Op::{op}, &{v}, {self.opnd(self.expr(n.value))})')};")
            self.out(self.q(f"p::setitem(&{o}, &{k}, {v})") + ";")

    def flows_out(self, stmts):
        """Whether the end of a block can be reached."""
        return not (stmts and isinstance(stmts[-1], (ast.Return, ast.Raise, ast.Continue, ast.Break))) and not (
            stmts and isinstance(stmts[-1], ast.If) and stmts[-1].orelse and not self.flows_out(stmts[-1].body) and not self.flows_out(stmts[-1].orelse)
        )

    def s_If(self, n):
        if isinstance(n.test, ast.Name) and n.test.id == "TYPE_CHECKING" or isinstance(n.test, ast.Attribute) and n.test.attr == "TYPE_CHECKING":
            self.block(n.orelse)
            return
        if ast.unparse(n.test) == "__name__ == '__main__'":
            return
        self.out(f"if {self.head(n.test, self.test)} {{")
        before = set(self.scope.sure)
        self.block(n.body)
        first = self.scope.sure if self.flows_out(n.body) else None
        self.scope.sure = set(before)
        if n.orelse:
            self.out("} else {")
            self.block(n.orelse)
        second = self.scope.sure if self.flows_out(n.orelse) else None
        self.out("}")
        self.scope.sure = (first & second) if first is not None and second is not None else first if second is None and first is not None else second if second is not None else before

    def has_break(self, stmts):
        for s in stmts:
            if isinstance(s, ast.Break):
                return True
            for f in ("body", "orelse", "finalbody"):
                if f == "body" and isinstance(s, (ast.For, ast.While, ast.FunctionDef, ast.ClassDef)):
                    continue
                if self.has_break(getattr(s, f, None) or []):
                    return True
            if any(self.has_break(h.body) for h in getattr(s, "handlers", [])):
                return True
        return False

    def loop(self, n, head, start):
        label = self.fresh("l")
        done = None
        if n.orelse:
            done = self.fresh("e")
            self.out(f"'{done}: {{")
        self.out(f"'{label}: {head} {{")
        before = set(self.scope.sure)
        start()
        self.frames.append(("loop", label, done))
        self.block(n.body)
        self.frames.pop()
        self.scope.sure = before
        self.out("}")
        if n.orelse:
            self.block(n.orelse)
            self.out("}")
            self.scope.sure = before if self.has_break(n.body) else self.scope.sure

    def s_For(self, n):
        it, t = self.fresh("it"), self.fresh()
        self.out(f"let mut {it} = {self.head(n.iter, self.iterator)};")
        self.loop(n, f"while let Some({t}) = {self.q(f'{it}.next()')}", lambda: self.assign(n.target, t))

    def s_While(self, n):
        always = isinstance(n.test, ast.Constant) and n.test.value
        head = "loop" if always else f"while {self.head(n.test, self.test)}"
        self.loop(n, head, lambda: None)

    def after(self, f, body):
        """Acts on how a protected block was left."""
        self.out(f"match {f} {{")
        self.out(f"p::Flow::Done => {{}}")
        self.out(f"p::Flow::Raise(e) => {{ {self.raise_('e')}; }}")
        kinds = set()
        for s in body:
            for x in ast.walk(s):
                if isinstance(x, (ast.Return, ast.Break, ast.Continue)):
                    kinds.add(type(x))
        saved = self.lines
        if ast.Return in kinds:
            r = next((g for g in reversed(self.frames) if g[0] == "fin"), None)
            self.out("p::Flow::Return(v) => " + (f"{{ break '{r[1]} p::Flow::Return(v); }}" if r else "{ return Ok(v); }"))
        in_loop = any(g[0] in ("loop", "fin") for g in self.frames)
        for k, name in ((ast.Break, "Break"), (ast.Continue, "Continue")):
            if k in kinds and in_loop:
                self.out(f"p::Flow::{name} => {{")
                self.leave_loop(name.lower())
                self.out("}")
        self.out("#[allow(unreachable_patterns)] _ => {}")
        self.out("}")

    def s_Try(self, n):
        if n.finalbody:
            label, f = self.fresh("fin"), self.fresh("f")
            before = set(self.scope.sure)
            self.out(f"let {f} = '{label}: {{")
            self.frames.append(("fin", label))
            if n.handlers or n.orelse:
                self.handlers(n)
            else:
                self.block(n.body)
            self.frames.pop()
            self.out("#[allow(unreachable_code)] p::Flow::Done")
            self.out("};")
            after = self.scope.sure
            self.scope.sure = set(before)
            self.block(n.finalbody)
            self.scope.sure |= after
            self.after(f, n.body + n.handlers + n.orelse)
            return
        self.handlers(n)

    def handlers(self, n):
        label, r, e = self.fresh("try"), self.fresh("r"), self.fresh("e")
        before = set(self.scope.sure)
        self.out(f"let {r}: R<()> = '{label}: {{")
        self.frames.append(("try", label))
        self.block(n.body)
        self.frames.pop()
        self.out("#[allow(unreachable_code)] Ok(())")
        self.out("};")
        self.out(f"match {r} {{")
        self.out("Ok(()) => {")
        ends = []
        self.block(n.orelse)
        if self.flows_out(n.orelse) and (n.orelse or self.flows_out(n.body)):
            ends.append(self.scope.sure)
        self.out("}")
        self.out(f"Err({e}) => {{")
        self.frames.append(("handler", e))
        first = True
        caught_all = False
        for h in n.handlers:
            self.scope.sure = set(before)
            test = self.catches(h.type, e)
            self.out(("" if first else "else ") + (f"if {test} " if test != "true" else "") + "{")
            first = False
            if h.name:
                self.store(h.name, f"{e}.val()")
            self.block(h.body)
            if self.flows_out(h.body):
                if h.name:
                    self.delete(ast.Name(h.name, ast.Store()))
                ends.append(self.scope.sure)
            self.out("}")
            if test == "true":
                caught_all = True
                break
        self.frames.pop()
        if not caught_all:
            self.out(f"else {{ {self.raise_(e)}; }}")
        self.out("}")
        self.out("}")
        self.scope.sure = set.intersection(*ends) if ends else before

    def catches(self, t, e):
        if t is None:
            return "true"
        if isinstance(t, ast.Tuple):
            return "(" + " || ".join(self.catches(x, e) for x in t.elts) + ")"
        b = self.static(t)
        if b and b[0] == "builtin":
            return "true" if b[1] == "BaseException" else f"{e}.is(T::{TYPES[b[1]]})"
        return self.q(f"{e}.matches({self.ref(self.expr(t))})")

    def s_With(self, n):
        self.with_items(n.items, n.body)

    def with_items(self, items, body):
        if not items:
            self.block(body)
            return
        item, rest = items[0], items[1:]
        cm, label, f = self.fresh("cm"), self.fresh("fin"), self.fresh("f")
        self.out(f"let {cm} = {self.head(item.context_expr, self.value)};")
        entered = self.q(f"p::enter(&{cm})")
        if item.optional_vars:
            t = self.fresh()
            self.out(f"let {t} = {entered};")
        else:
            self.out(entered + ";")
        before = set(self.scope.sure)
        self.out(f"let {f} = '{label}: {{")
        self.frames.append(("fin", label))
        if item.optional_vars:
            self.assign(item.optional_vars, t)
        self.with_items(rest, body)
        self.frames.pop()
        self.out("#[allow(unreachable_code)] p::Flow::Done")
        self.out("};")
        # A context manager may swallow an exception.
        self.scope.sure = before if not self.flows_out(body) else self.scope.sure
        if isinstance(item.context_expr, ast.Call) and ast.unparse(item.context_expr.func).endswith("suppress"):
            self.scope.sure = before
        self.after(self.q(f"p::leave(&{cm}, {f})"), body)

    def s_Import(self, n):
        for a in n.names:
            name = a.asname or a.name.split(".")[0]
            if self.absent(a.name):
                return
            for full in self.prefixes(a.name):
                if full in self.program.modules:
                    self.out(self.q(f"{self.member(self.program.modules[full], '__init')}()") + ";")
            self.bind_import(name, ("mod", a.name if a.asname else name))

    def absent(self, module, name=None):
        """Raises `ImportError` for what the reference environment does not have."""
        if module in self.program.modules or module in self.program.natives or name and f"{module}.{name}" in self.program.modules:
            return False
        if name == "*":
            name = None
        try:
            found = importlib.import_module(module)
            if name is None or hasattr(found, name) or importlib.util.find_spec(f"{module}.{name}"):
                return False
        except ImportError:
            pass
        except Exception:
            return False
        self.out(self.raise_(f'p::exc(T::ModuleNotFoundError, {rust_str(f"No module named {module!r}")})') + ";")
        return True

    def prefixes(self, name):
        parts = name.split(".")
        return [".".join(parts[: i + 1]) for i in range(len(parts))]

    def bind_import(self, name, b):
        if self.scope.kind == "module":
            own = self.m.bindings.get(name)
            if own and own[0] in ("var", "snapshot"):
                self.out(f"__set({self.slot(name)}, {self.own(self.binding(b, name))});")
            return
        s = self.lookup(name)
        if s is not None and name in s.static:
            return
        self.store(name, self.own(self.binding(b, name)))

    def s_ImportFrom(self, n):
        source = self.m.absolute(n)
        if source == "__future__":
            return
        for full in self.prefixes(source):
            if full in self.program.modules and full != self.m.name:
                self.out(self.q(f"{self.member(self.program.modules[full], '__init')}()") + ";")
        for a in n.names:
            if self.absent(source, a.name) or a.name == "*":
                return
            full = f"{source}.{a.name}"
            if full in self.program.modules and source in self.program.modules and a.name not in self.program.modules[source].bindings:
                self.out(self.q(f"{self.member(self.program.modules[full], '__init')}()") + ";")
            b = self.program.resolve(self.m, ("from", source, a.name))
            if b[0] == "snapshot":
                b = ("var", b[1], b[2])
            self.bind_import(a.asname or a.name, b)

    # ---- functions and classes -----------------------------------------

    def s_FunctionDef(self, n):
        if any(ast.unparse(d).endswith("overload") for d in n.decorator_list):
            return
        if self.scope.kind == "module" and self.m.bindings.get(n.name, (None,))[0] == "func" and self.m.bindings[n.name][2] is n:
            self.defaults(n)
            self.items.append(self.plain_function(n, ident(n.name), n.name))
            return
        self.store(n.name, self.decorated(n, self.function(n, n.name)))

    s_AsyncFunctionDef = s_FunctionDef

    def decorated(self, n, value):
        if not n.decorator_list:
            return value
        made = [self.value(d) for d in n.decorator_list]
        for d, code in zip(reversed(n.decorator_list), reversed(made)):
            b = self.static(d)
            if b and b[0] == "native" and b[2] in self.program.natives[b[1]].functions:
                native = self.program.natives[b[1]]
                value = self.q(f"{native.path}::{native.functions[b[2]]}(Args::from([{value}]))")
            elif b and b[0] == "builtin" and b[1] in ("staticmethod", "classmethod", "property"):
                value = self.q(f"p::functools::{b[1]}(Args::from([{value}]))")
            else:
                value = self.q(f"p::call1(&{code}, {value})")
        return value

    def defaults(self, n):
        """Evaluates the defaults of a module's function that are no constants."""
        a = n.args
        positional = a.posonlyargs + a.args
        pairs = list(zip(positional[len(positional) - len(a.defaults):], a.defaults)) + [(p, d) for p, d in zip(a.kwonlyargs, a.kw_defaults) if d]
        for p, d in pairs:
            if self.constant(d) is None:
                self.out(f"__set({self.slot(n.name + '.' + p.arg)}, {self.value(d)});")

    def default_list(self, n, stored):
        a = n.args
        positional = a.posonlyargs + a.args
        defaults = dict(zip([p.arg for p in positional[len(positional) - len(a.defaults):]], a.defaults))
        defaults |= {p.arg: d for p, d in zip(a.kwonlyargs, a.kw_defaults) if d is not None}
        if not defaults:
            return "vec![]"
        out = []
        for p in scopes.params(n):
            d = defaults.get(p.arg)
            if d is None:
                out.append("Val::Unbound")
            elif stored and self.constant(d) is None:
                out.append(f"__g({self.slot(n.name + '.' + p.arg)}).unwrap_or_default()")
            else:
                out.append(self.value(d) if not stored else self.constant(d))
        return "vec![" + ", ".join(out) + "]"

    def definition(self, n, qualname):
        """The static description of a function."""
        a = n.args
        ps = [(p.arg, "PositionalOnly") for p in a.posonlyargs] + [(p.arg, "Normal") for p in a.args]
        ps += [(a.vararg.arg, "Rest")] if a.vararg else []
        ps += [(p.arg, "KeywordOnly") for p in a.kwonlyargs]
        ps += [(a.kwarg.arg, "Keywords")] if a.kwarg else []
        body = ", ".join(f"(S::{ident(x) if x != '.0' else '_0'}, p::Kind::{k})" for x, k in ps)
        name = n.name if not isinstance(n, ast.Lambda) else "<lambda>"
        return f"p::FnDef {{ name: {rust_str(name)}, qualname: {rust_str(qualname)}, module: __NAME, params: &[{body}] }}"

    def qualname(self, name):
        s = self.scope
        parts = [name]
        while s and s.kind != "module":
            if s.kind == "function":
                parts += ["<locals>", s.title]
            elif s.kind == "class":
                parts.append(s.title)
            s = s.parent
        return ".".join(reversed(parts))

    def plain_function(self, n, rust, qualname, cls=None):
        """A Rust function for one that uses no variables around it."""
        lines = self.function_body(n, [], cls)
        params = [self.param_name(p.arg) for p in scopes.params(n)]
        k = len(params)
        head = f"pub fn {rust}({', '.join(f'mut {p}: Val' for p in params)}) -> R {{"
        take = ", ".join(f"std::mem::take(&mut a[{i}])" for i in range(k))
        base = rust.removeprefix("r#")
        text = "\n".join([head, *lines, "}"])
        text += f"\nfn {base}__v(a: &mut [Val]) -> R {{ {rust}({take}) }}"
        text += f"\nstatic {base}__D: p::FnDef = {self.definition(n, qualname)};"
        if cls is None:
            slot = self.slot(n.name)
            text += f"\npub fn {base}__f() -> Val {{ p::cached(&__G, {slot}, || p::Func::plain(&{base}__D, {base}__v, {self.default_list(n, True)})) }}"
        return text

    def param_name(self, name):
        return "arg0__" if name == ".0" else self.local(name)

    def function_body(self, n, by_value, cls, force_generator=False, self_name=None):
        """The statements of a function whose parameters are in place."""
        info = scopes.analyse(n)
        scope = Scope(self.scope, "function")
        scope.title = n.name if not isinstance(n, ast.Lambda) else "<lambda>"
        scope.cls = cls or self.scope.cls
        ps = scopes.params(n)
        if cls or self.scope.kind == "class":
            scope.first = ps[0].arg if ps else None
        else:
            scope.first = getattr(self.scope, "first", None) if not ps or True else None
        if (cls or self.scope.kind == "class") and ps:
            scope.first = ps[0].arg
        scope.globals = info.globals
        shared = self.shared(n, info, ps)
        is_generator = info.has_yield or force_generator
        is_async = isinstance(n, ast.AsyncFunctionDef)
        saved = self.lines, self.frames, self.scope, self.borrowing
        self.lines, self.frames, self.borrowing = [], [], True
        for name, (rust, how, sure) in by_value:
            scope.names[name] = (rust, how)
            if sure:
                scope.sure.add(name)
        if self_name:
            scope.names[self_name] = ("this__", "this")
            scope.sure.add(self_name)
        for p in ps:
            rust = self.param_name(p.arg)
            scope.names[p.arg] = (rust, "cell" if p.arg in shared else "plain")
            scope.sure.add(p.arg)
            if p.arg in shared:
                self.out(f"let {rust} = p::Cell::new({rust});")
        own = [x for x in info.sites if x not in info.globals and x not in info.nonlocals and x not in {p.arg for p in ps}]
        for name in own:
            sites = info.sites[name]
            if all(isinstance(s, (ast.Import, ast.ImportFrom)) for s, _ in sites) and len(sites) == 1:
                b = self.program.resolve(self.m, self.m.import_binding(sites[0][0], name))
                if b[0] != "snapshot":
                    scope.static[name] = b
                    continue
            rust = self.local(name)
            how = "cell" if name in shared else "plain"
            scope.names[name] = (rust, how)
            self.out(f"let {rust} = p::Cell::empty();" if how == "cell" else f"let mut {rust} = Val::Unbound;")
        self.scope = scope
        if isinstance(n, ast.Lambda):
            self.borrowing = not any(isinstance(x, ast.NamedExpr) for x in ast.walk(n.body))
            self.out(f"Ok({self.value(n.body)})")
        else:
            self.block(n.body)
            self.out("#[allow(unreachable_code)] Ok(Val::None)")
        lines = self.lines
        self.lines, self.frames, self.scope, self.borrowing = saved
        if is_generator and is_async:
            lines = ["Ok(p::async_generator(async move |y__: p::Yield| -> R {", *lines, "}))"]
        elif is_generator:
            lines = ["Ok(p::generator(async move |y__: p::Yield| -> R {", *lines, "}))"]
        elif is_async:
            lines = ["Ok(p::coroutine(async move || -> R {", *lines, "}))"]
        return lines

    def shared(self, n, info, ps):
        """Variables that closures and the function must see change together."""
        out = set()
        own = set(info.sites) | {p.arg for p in ps}
        own -= info.globals | info.nonlocals
        body = n.body if isinstance(n.body, list) else [n.body]
        immediate = set()
        for s in body:
            for c in ast.walk(s):
                if isinstance(c, ast.Call):
                    immediate |= {id(k.value) for k in c.keywords if k.arg == "key" and isinstance(k.value, ast.Lambda)}
        stack = [(f, loop) for f, loop in info.inner]
        for f, in_loop in stack:
            inline = isinstance(f, (ast.ListComp, ast.SetComp, ast.DictComp)) or isinstance(f, ast.GeneratorExp)
            changed = self.changed_inside(f)
            if inline:
                # Runs here, but functions inside it are closures.
                stack += [(g, True) for g, _ in self.inner_functions(f)]
                if not isinstance(f, ast.GeneratorExp):
                    continue
            for name in scopes.free(f) & own:
                sites = info.sites.get(name, [])
                if name in changed:
                    out.add(name)
                elif id(f) in immediate:
                    continue
                elif name in {p.arg for p in ps} and not sites:
                    continue
                elif len(sites) == 1 and name not in {p.arg for p in ps}:
                    node, looped = sites[0]
                    if node is f:
                        continue  # A function that calls itself gets itself.
                    before = (node.lineno, node.col_offset) < (f.lineno, f.col_offset)
                    if before and (not looped or isinstance(f, ast.GeneratorExp)):
                        continue
                    out.add(name)
                elif isinstance(f, ast.GeneratorExp) and self.used_at_once(f, body):
                    continue
                else:
                    out.add(name)
        return out

    def used_at_once(self, gen, body):
        return True

    def changed_inside(self, f):
        """Outer names that a nested function assigns."""
        if isinstance(f, scopes.COMPS):
            out = {w.target.id for w in ast.walk(f) if isinstance(w, ast.NamedExpr)} if isinstance(f, ast.GeneratorExp) else set()
            for g, _ in self.inner_functions(f):
                out |= self.changed_inside(g)
            return out - scopes.comp_vars(f)
        if isinstance(f, ast.ClassDef):
            b = scopes.Bindings()
            for s in f.body:
                b.visit(s)
        else:
            b = scopes.analyse(f)
        out = set(b.nonlocals)
        own = set(b.sites) - b.nonlocals
        for g, _ in b.inner:
            out |= self.changed_inside(g) - (own if not isinstance(f, ast.ClassDef) else set())
        return out

    def captured(self, n):
        """Local variables of the functions around that a function uses."""
        out = []
        for name in sorted(scopes.free(n)):
            s = self.lookup(name) if name != "__class__" else self.lookup("__class__")
            if s is None or name in s.static or s.kind == "class":
                continue
            rust, how = s.names[name]
            out.append((name, (rust, how, name in s.sure)))
        return out

    def function(self, n, name, force_generator=False):
        """A function as a value."""
        qualname = self.qualname(name)
        in_class = self.scope.kind == "class"
        cls = self.scope.cls if in_class else None
        captured = self.captured(n)
        myself = None
        if not in_class and any(c[0] == name and c[1][1] == "plain" and not c[1][2] for c in captured) and isinstance(n, ast.FunctionDef):
            myself = name
            captured = [c for c in captured if c[0] != name]
        self.count += 1
        base = "".join(c if c.isalnum() else "_" for c in qualname.replace("<locals>.", "").replace("<", "").replace(">", "")) + f"_{self.count}"
        if not captured and not myself and not force_generator:
            self.items.append(self.plain_function(n, base, qualname, cls or ("none",) if cls else ("none",)) if False else self.lifted(n, base, qualname, cls))
            return f"p::Func::plain(&{base}__D, {base}__v, {self.default_list(n, False)})"
        lines = self.function_body(n, captured, cls, force_generator, myself)
        self.items.append(f"static {base}__D: p::FnDef = {self.definition(n, qualname)};")
        params = [self.param_name(p.arg) for p in scopes.params(n)]
        code = "{ "
        for _, (rust, how, _) in captured:
            code += f"let {rust} = {rust}.clone(); "
        code += f"p::Func::closure(&{base}__D, move |this__: &Val, a__: &mut [Val]| -> R {{\n"
        for _, (rust, how, _) in captured:
            code += f"let mut {rust} = {rust}.clone(); "
        if myself:
            code += "let this__ = this__.clone(); "
        for i, x in enumerate(params):
            code += f"let mut {x} = std::mem::take(&mut a__[{i}]); "
        return code + "\n" + "\n".join(lines) + f"\n}}, {self.default_list(n, False)}) }}"

    def lifted(self, n, base, qualname, cls):
        lines = self.function_body(n, [], cls)
        params = [self.param_name(p.arg) for p in scopes.params(n)]
        take = ", ".join(f"std::mem::take(&mut a[{i}])" for i in range(len(params)))
        text = "\n".join([f"pub fn {base}({', '.join(f'mut {x}: Val' for x in params)}) -> R {{", *lines, "}"])
        text += f"\nfn {base}__v(a: &mut [Val]) -> R {{ {base}({take}) }}"
        return text + f"\nstatic {base}__D: p::FnDef = {self.definition(n, qualname)};"

    def s_ClassDef(self, n):
        qualname = self.qualname(n.name)
        at_top = self.scope.kind == "module"
        bases = [self.value(b) for b in n.bases]
        keywords = [(k.arg, self.value(k.value)) for k in n.keywords if k.arg != "metaclass"]
        info = scopes.Bindings()
        for s in n.body:
            info.visit(s)
        scope = Scope(self.scope, "class")
        scope.title = n.name
        scope.names = {x: (x, "class") for x in info.sites}
        needs_cell = not at_top and "__class__" in scopes.names([n])
        saved = self.lines, self.scope
        self.lines = []
        # Where methods find the class; its name can go to something else later.
        kept = n.name if len(self.m.all_sites.get(n.name, ())) < 2 else "__class__." + n.name
        scope.cls = ("global", kept) if at_top else ("local", n.name)
        if needs_cell:
            self.out("let __class__ = p::Cell::empty();")
            holder = Scope(self.scope, "function")
            holder.title = n.name
            holder.names["__class__"] = ("__class__", "cell")
            holder.cls = None
            scope.parent = holder
        self.out("let mut ns = p::Namespace::default();")
        for k, v in keywords:
            self.out(f"ns.keywords.push((S::{ident(k)}, {v}));")
        self.scope = scope
        outer = getattr(self, "reads_annotations", False)
        self.reads_annotations = self.config["annotations"](self.m, n.name) or self.m.program.reads_annotations(self.m, n)
        self.class_names.append(n.name)
        doc = ast.get_docstring(n, clean=False)
        if doc is not None and self.reads_annotations:
            self.out(f"ns.set(S::__doc__, {self.text(doc)});")
        self.block(n.body)
        self.class_names.pop()
        self.reads_annotations = outer
        self.out(f"let made = {self.q(f'p::build_class({rust_str(n.name)}, {rust_str(qualname)}, __NAME, vec![{chr(44).join(bases)}], ns)')};")
        if needs_cell:
            self.out("__class__.set(made.clone());")
        if at_top and kept != n.name:
            self.out(f"__set({self.slot(kept)}, made.clone());")
        self.out("made")
        lines = self.lines
        self.lines, self.scope = saved
        value = "{\n" + "\n".join(lines) + "\n}"
        if at_top:
            # Methods look the class up while decorators still run.
            self.store(n.name, value)
            if n.decorator_list:
                self.store(n.name, self.decorated(n, self.q(f"__g({self.slot(n.name)})")))
            return
        self.store(n.name, self.decorated(n, value))

    # ---- the module ----------------------------------------------------

    def write(self):
        for name, b in self.m.bindings.items():
            if b[0] in ("var", "snapshot"):
                self.slot(name)
        # Long bodies are cut into parts that the compiler digests quickly.
        parts, size = [[]], 0
        if self.m.bindings.get("__name__", ("",))[0] == "var":
            parts[0].append(f"__set({self.slot('__name__')}, Val::str(__NAME));")
        for s in self.m.tree.body:
            before = len(self.lines)
            self.stmt(s)
            new = self.lines[before:]
            parts[-1] += new
            size += sum(map(len, new))
            if size > 6000:
                parts.append([])
                size = 0
        head = [f"//! `{self.m.name}`", "", "use py as p;", "#[allow(unused_imports)]", "use py::{Args, R, S, T, Val};", ""]
        out = [f"const __NAME: &str = {rust_str(self.m.name)};"]
        for i, part in enumerate(parts):
            out.append(f"fn __part{i}() -> R<()> {{")
            out += part
            out.append("#[allow(unreachable_code)] Ok(()) }")
        out.append("pub fn __init() -> R<()> { p::init_module(&__G, &[" + ", ".join(f"__part{i}" for i in range(len(parts))) + "]) }")
        out.append("#[inline] fn __g(i: usize) -> R { p::global(&__G, i, __init, __SLOTS) }")
        out.append("#[inline] fn __set(i: usize, v: Val) { p::set_global(&__G, i, v) }")
        out.append("pub fn __default(name: &str) -> R { p::global_named(&__G, name, __init, __SLOTS) }")
        for name, b in self.m.bindings.items():
            if b[0] in ("var", "snapshot"):
                out.append(f"pub fn g__{name}() -> R {{ __g({self.slot(name)}) }}")
        # Everything that can be found by name from outside.
        arms = []
        for name, b in self.m.bindings.items():
            if b[0] in ("var", "snapshot"):
                continue
            self.frames = []
            v = self.own(self.binding(b, name))
            if "?" in v:
                v = f"(|| -> R {{ Ok({v}) }})().ok()?"
            arms.append(f"{rust_str(name)} => {v},")
        out.append(f"fn __find(name: p::Sym) -> Option<Val> {{ __init().ok()?; Some(match &*name.name() {{ {' '.join(arms)} n => return p::slot_named(&__G, n, __SLOTS) }}) }}")
        out.append("pub fn module() -> Val { thread_local! { static M: Val = p::new_module(__NAME, __find); } M.with(Val::clone) }")
        pool = sorted(self.pool.items(), key=lambda x: x[1])
        out.append(f"thread_local! {{ static __G: p::Globals = p::Globals::new({len(self.slots)}); static __K: p::Globals = p::Globals::new({len(pool)}); }}")
        out.append("static __CONSTS: &[fn() -> Val] = &[" + ", ".join(f"|| {k}" for k, _ in pool) + "];")
        out.append("#[inline] fn __k(i: usize) -> Val { p::constant(&__K, i, __CONSTS) }")
        out.append("static __SLOTS: &[&str] = &[" + ", ".join(rust_str(k) for k in self.slots) + "];")
        return "\n".join(head + out + self.items) + "\n"
