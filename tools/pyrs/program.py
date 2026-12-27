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
    def __init__(self, program, name, path, crate):
        self.program = program
        self.name = name
        self.file = path
        self.is_package = path.name == "__init__.py"
        self.source = path.read_text()
        self.tree = ast.parse(self.source)
        self.crate = crate
        parts = name.split(".")[1:]
        self.parts = parts
        self.bindings = None
        self.sets = None
        for n in ast.walk(self.tree):
            if isinstance(n, (ast.For, ast.comprehension)) and isinstance(n.iter, ast.Set):
                n.iter.frozen = True

    def constant_set(self, values):
        """An order of adding the values that gives the frozenset of the `.pyc`."""
        if self.sets is None:
            self.sets = {}
            stack = [marshal.loads(marshal.dumps(compile(self.source, str(self.file), "exec")))]
            while stack:
                c = stack.pop()
                if isinstance(c, types.CodeType):
                    stack += c.co_consts
                elif isinstance(c, tuple):
                    stack += c
                elif isinstance(c, frozenset):
                    self.sets[frozenset(map(repr, c))] = c
        wanted = self.sets.get(frozenset(map(repr, values)))
        if wanted is None:
            raise ValueError(f"{self.name}: no constant set {values}")
        order = sorted(wanted, key=marshal.dumps)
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
        self.natives = {}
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
            self.modules[full] = Module(self, full, f, crate)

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
        for m in self.modules.values():
            m.collect()
        for m in self.modules.values():
            for name, b in list(m.bindings.items()):
                m.bindings[name] = self.resolve(m, b)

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
