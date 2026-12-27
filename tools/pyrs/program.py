"""The modules of a program and what their global names stand for."""

import ast
import marshal
import pathlib
import random
import re
import types

import scopes

RUST_KEYWORDS = set(
    "as break const continue else enum extern false fn for if impl in let loop match mod move mut pub ref return static struct trait true type"
    " unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen".split()
)


def ident(name):
    """A name as a Rust identifier."""
    if name in ("self", "Self", "super", "crate", "_"):
        return name + "_"
    return "r#" + name if name in RUST_KEYWORDS else name


class Native:
    """A module that is written in Rust."""

    def __init__(self, path, functions):
        self.path = path
        self.functions = functions


class Module:
    def __init__(self, program, name, path, crate, edits=()):
        self.program = program
        self.name = name
        self.file = path
        self.is_package = path.name == "__init__.py"
        self.source = path.read_text()
        for old, new in edits:
            if old not in self.source:
                raise ValueError(f"{name}: not in the source: {old}")
            self.source = self.source.replace(old, new)
        self.tree = ast.parse(self.source)
        self.crate = crate
        # A crate holds one package, or it holds a library of several.
        self.parts = name.split(".")[0 if crate in program.libraries else 1 :]
        self.bindings = None
        self.sets = None
        for n in ast.walk(self.tree):
            if isinstance(n, (ast.For, ast.comprehension)) and isinstance(n.iter, ast.Set):
                n.iter.frozen = True
            # A faster way to write `class C(Enum)` in the standard library.
            if isinstance(n, ast.ClassDef) and n.decorator_list and ast.unparse(n.decorator_list[0]).startswith("_simple_enum("):
                n.bases = n.decorator_list.pop(0).args

    def constant_set(self, values):
        """An order of adding the values that gives the frozenset of the `.pyc`."""
        if self.sets is None:
            self.sets, self.constants = {}, set()
            stack = [marshal.loads(marshal.dumps(compile(self.source, str(self.file), "exec")))]
            while stack:
                c = stack.pop()
                if isinstance(c, types.CodeType):
                    stack += c.co_consts
                elif isinstance(c, tuple):
                    stack += c
                elif isinstance(c, frozenset):
                    self.sets[frozenset(map(repr, c))] = c
                else:
                    self.constants.add(repr(c))
        wanted = self.sets.get(frozenset(map(repr, values)))
        if wanted is None:
            raise ValueError(f"{self.name}: no constant set {values}")
        # `marshal` sorts the items by how it writes them. A flag marks values that
        # are used elsewhere too, such as the small numbers.
        def written(flagged):
            def key(v):
                d = marshal.dumps(v)
                return bytes([d[0] & 0x7F | (0x80 if flagged(v) else 0)]) + d[1:]

            return key

        small = lambda v: isinstance(v, int) and -5 <= v <= 256
        for flagged in (lambda v: False, small, lambda v: small(v) or repr(v) in self.constants):
            order = sorted(wanted, key=written(flagged))
            if list(frozenset(order)) == list(wanted):
                return order
        shuffle = random.Random(0)
        for _ in range(10000):
            if list(frozenset(order)) == list(wanted):
                return order
            shuffle.shuffle(order)
        raise ValueError(f"{self.name}: no order for {values}")

    def rust(self, crate):
        """The path of the module, seen from a crate."""
        root = "crate" if crate == self.crate else "::" + self.crate
        return "::".join([root] + [ident(p) for p in self.parts])

    def absolute(self, node):
        """The module that `from ... import` names."""
        if not node.level:
            return node.module
        base = self.name.split(".")
        if not self.is_package:
            base = base[:-1]
        base = base[: len(base) - (node.level - 1)]
        return ".".join(base + ([node.module] if node.module else []))

    def collect(self):
        """Finds how every global name is bound."""
        b = scopes.Bindings()
        for s in self.tree.body:
            b.visit(s)
        self.all_sites = b.sites
        rebound = set()
        for f in ast.walk(self.tree):
            if isinstance(f, ast.Global):
                rebound |= set(f.names)
        self.rebound = rebound
        self.bindings = {}
        top = {id(s) for s in self.tree.body}
        for name, sites in b.sites.items():
            node = sites[0][0]
            if name in rebound:
                self.bindings[name] = ("var", self, name)
            elif all(isinstance(n, (ast.Import, ast.ImportFrom)) for n, _ in sites):
                found = [self.import_binding(n, name) for n, _ in sites]
                same = all(f[0] == found[0][0] and f[1:] == found[0][1:] for f in found)
                self.bindings[name] = found[0] if same else ("var", self, name)
            elif len(sites) == 1 and isinstance(node, ast.FunctionDef) and id(node) in top and not node.decorator_list:
                self.bindings[name] = ("func", self, node)
            else:
                self.bindings[name] = ("var", self, name)
        # Only for type checkers: overloads leave the last definition.
        for name, sites in b.sites.items():
            defs = [n for n, _ in sites if isinstance(n, ast.FunctionDef)]
            if len(defs) == len(sites) > 1 and name not in rebound:
                real = [d for d in defs if not any(ast.unparse(x).endswith("overload") for x in d.decorator_list)]
                if len(real) == 1 and id(real[0]) in top and not real[0].decorator_list:
                    self.bindings[name] = ("func", self, real[0])

    def import_binding(self, node, name):
        if isinstance(node, ast.Import):
            for a in node.names:
                if (a.asname or a.name.split(".")[0]) == name:
                    return ("mod", a.name if a.asname else a.name.split(".")[0])
        source = self.absolute(node)
        for a in node.names:
            if (a.asname or a.name) == name:
                return ("from", source, a.name)
        raise KeyError(name)


class Program:
    def __init__(self):
        self.modules = {}
        self.edits = {}
        self.natives = {}
        self.libraries = set()
        self.unknown = {}

    def add_package(self, name, root, crate, only=None):
        root = pathlib.Path(root)
        files = [root] if root.is_file() else sorted(root.rglob("*.py"))
        for f in files:
            if root.is_file():
                full = name
            else:
                rel = f.relative_to(root).with_suffix("")
                parts = [p for p in rel.parts if p != "__init__"]
                full = ".".join([name, *parts])
            if only and not only(full):
                continue
            self.modules[full] = Module(self, full, f, crate, self.edits.get(full, ()))

    def add_natives(self, crate_path, directory):
        """Reads `native_module!` in Rust sources to learn what is there."""
        for f in pathlib.Path(directory).rglob("*.rs"):
            stack = []
            text = f.read_text()
            rel = f.relative_to(directory).with_suffix("").parts
            base = [p for p in rel if p not in ("lib", "mod")]
            for m in re.finditer(r"^( *)(?:pub )?mod (\w+) \{|^( *)\}|native_module!\(\"([^\"]+)\";([^)]*?)(?:;|=>|\)\s*;)", text, re.M):
                if m[2]:
                    stack.append((len(m[1]), m[2]))
                elif m[3] is not None and not m[4]:
                    if stack and len(m[3]) == stack[-1][0]:
                        stack.pop()
                elif m[4]:
                    fns = {}
                    for item in filter(None, (x.strip() for x in m[5].replace("\n", " ").split(","))):
                        rust, _, shown = item.partition(" as ")
                        fns[(shown or rust).strip().removeprefix("r#")] = rust.strip()
                    self.natives[m[4]] = Native("::".join([crate_path, *base, *(s for _, s in stack)]), fns)

    def collect(self):
        for alias, name in (("_collections_abc", "collections.abc"), ("_io", "io"), ("_weakref", "weakref"), ("_struct", "struct"), ("_warnings", "warnings"), ("posix", "os")):
            if name in self.natives:
                self.natives.setdefault(alias, self.natives[name])
        for m in self.modules.values():
            m.collect()
        for m in self.modules.values():
            self.stars(m, set())
        for m in self.modules.values():
            for name, b in list(m.bindings.items()):
                m.bindings[name] = self.resolve(m, b)

    def stars(self, m, done):
        """Binds what `from module import *` brings."""
        if m.name in done:
            return
        done.add(m.name)
        for n in ast.walk(m.tree):
            if not (isinstance(n, ast.ImportFrom) and n.names[0].name == "*"):
                continue
            source = m.absolute(n)
            if source in self.modules:
                other = self.modules[source]
                self.stars(other, done)
                names = [x for x in other.bindings if not x.startswith("_")]
                for s in other.tree.body:
                    if isinstance(s, ast.Assign) and ast.unparse(s.targets[0]) == "__all__":
                        try:
                            names = ast.literal_eval(s.value)
                        except ValueError:
                            pass
            elif source in self.natives:
                names = list(self.natives[source].functions)
            else:
                names = []
                self.unknown.setdefault(source, set()).add("*")
            for name in names:
                m.bindings.setdefault(name, ("from", source, name))
            m.bindings.pop("*", None)

    def reads_annotations(self, module, node):
        """Whether a class is a model of pydantic, which looks at its annotations."""
        def found(expr):
            if isinstance(expr, ast.Call):
                expr = expr.func
            if isinstance(expr, ast.Attribute) and isinstance(expr.value, ast.Name):
                b = module.bindings.get(expr.value.id, ("",))
                return self.resolve(module, ("from", b[1], expr.attr)) if b[0] == "mod" else ("",)
            return module.bindings.get(expr.id, ("",)) if isinstance(expr, ast.Name) else ("",)

        if any(found(d) == ("native", "pydantic.dataclasses", "dataclass") for d in node.decorator_list):
            return True
        for b in map(found, node.bases):
            if b == ("native", "pydantic", "BaseModel"):
                return True
            if b[0] in ("var", "snapshot"):
                parent = next((n for n in b[1].tree.body if isinstance(n, ast.ClassDef) and n.name == b[2]), None)
                if parent is not None and parent is not node and self.reads_annotations(b[1], parent):
                    return True
        return False

    def resolve(self, module, b, seen=()):
        """Follows imports to where a name is really bound."""
        if b[0] != "from":
            return b
        _, source, name = b
        if (source, name) in seen:
            return ("unknown", source, name)
        if source in self.modules:
            m = self.modules[source]
            if name in m.bindings:
                found = self.resolve(m, m.bindings[name], (*seen, (source, name)))
                if found[0] == "var" and found[2] in found[1].rebound:
                    return ("snapshot", found[1], found[2])
                return found
            if f"{source}.{name}" in self.modules:
                return ("mod", f"{source}.{name}")
            if "__getattr__" in m.bindings:
                return ("lazy", m, name)
            return ("unknown", source, name)
        if f"{source}.{name}" in self.natives or f"{source}.{name}" in self.modules:
            return ("mod", f"{source}.{name}")
        if source in self.natives:
            return ("native", source, name)
        self.unknown.setdefault(source, set()).add(name)
        return ("unknown", source, name)
