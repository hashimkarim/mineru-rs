"""What names mean: which scope binds them, and which are shared with closures."""

import ast

FUNCS = (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)
COMPS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)


def targets(node):
    """Names that an assignment target binds."""
    for n in ast.walk(node):
        if isinstance(n, ast.Name) and isinstance(n.ctx, (ast.Store, ast.Del)):
            yield n


def params(fn):
    a = fn.args
    return a.posonlyargs + a.args + ([a.vararg] if a.vararg else []) + a.kwonlyargs + ([a.kwarg] if a.kwarg else [])


def comp_vars(comp):
    return {n.id for g in comp.generators for n in targets(g.target)}


class Bindings(ast.NodeVisitor):
    """The names that the body of a function binds, with the places."""

    def __init__(self):
        self.sites = {}  # name -> [(node, in_loop)]
        self.globals = set()
        self.nonlocals = set()
        self.inner = []  # functions and generator expressions defined here
        self.loops = 0
        self.has_yield = False

    def bind(self, name, node):
        self.sites.setdefault(name, []).append((node, self.loops > 0))

    def visit_FunctionDef(self, n):
        for d in n.decorator_list + n.args.defaults + [d for d in n.args.kw_defaults if d]:
            self.visit(d)
        self.bind(n.name, n)
        self.inner.append((n, self.loops > 0))

    visit_AsyncFunctionDef = visit_FunctionDef

    def visit_Lambda(self, n):
        for d in n.args.defaults + [d for d in n.args.kw_defaults if d]:
            self.visit(d)
        self.inner.append((n, self.loops > 0))

    def visit_ClassDef(self, n):
        for d in n.decorator_list + n.bases + [k.value for k in n.keywords]:
            self.visit(d)
        self.bind(n.name, n)
        self.inner.append((n, self.loops > 0))

    def comp(self, n):
        # Only `:=` binds outside; the first iterable is evaluated outside.
        self.visit(n.generators[0].iter)
        self.inner.append((n, self.loops > 0))
        for w in ast.walk(n):
            if isinstance(w, ast.NamedExpr):
                self.sites.setdefault(w.target.id, []).append((w, True))
            if isinstance(w, (ast.Await, ast.Yield)):
                pass

    visit_ListComp = visit_SetComp = visit_DictComp = visit_GeneratorExp = comp

    def visit_Name(self, n):
        if isinstance(n.ctx, (ast.Store, ast.Del)):
            self.bind(n.id, n)

    def visit_Global(self, n):
        self.globals |= set(n.names)

    def visit_Nonlocal(self, n):
        self.nonlocals |= set(n.names)

    def visit_ExceptHandler(self, n):
        if n.type:
            self.visit(n.type)
        if n.name:
            self.bind(n.name, n)
        for s in n.body:
            self.visit(s)

    def loop(self, n):
        self.loops += 1
        self.generic_visit(n)
        self.loops -= 1

    visit_For = visit_While = visit_AsyncFor = loop

    def imports(self, n):
        for a in n.names:
            self.bind(a.asname or a.name.split(".")[0], n)

    visit_Import = visit_ImportFrom = imports

    def visit_Yield(self, n):
        self.has_yield = True
        self.generic_visit(n)

    visit_YieldFrom = visit_Yield


def analyse(fn):
    b = Bindings()
    body = fn.body if isinstance(fn.body, list) else [fn.body]
    for s in body:
        b.visit(s)
    return b


_free = {}


def free(node):
    """Names that a function, class or comprehension takes from outside."""
    if id(node) in _free:
        return _free[id(node)][1]
    if isinstance(node, COMPS):
        used, bound = set(), comp_vars(node)
        parts = [node.elt] if not isinstance(node, ast.DictComp) else [node.key, node.value]
        for g in node.generators:
            parts += [g.iter] + g.ifs
        used = names(parts)
        walrus = {w.target.id for w in ast.walk(node) if isinstance(w, ast.NamedExpr)}
        out = (used - bound) | walrus
    elif isinstance(node, ast.ClassDef):
        b = Bindings()
        for s in node.body:
            b.visit(s)
        # Class names are not visible to methods, so those stay free.
        out = names(node.body)
        if not any(free_of(i) & set(b.sites) for i, _ in b.inner):
            out -= set(b.sites)
    else:
        b = analyse(node)
        body = node.body if isinstance(node.body, list) else [node.body]
        own = {p.arg for p in params(node)} | (set(b.sites) - b.globals - b.nonlocals)
        out = (names(body) - own - b.globals) | b.nonlocals
    _free[id(node)] = (node, out)
    return out


def free_of(node):
    return free(node)


def names(nodes):
    """Names read or written by some nodes, those of inner scopes included if free there."""
    out = set()
    stack = list(nodes)
    while stack:
        n = stack.pop()
        if isinstance(n, FUNCS + COMPS + (ast.ClassDef,)):
            out |= free(n)
            if isinstance(n, FUNCS):
                stack += n.args.defaults + [d for d in n.args.kw_defaults if d]
                stack += getattr(n, "decorator_list", [])
                if not isinstance(n, ast.Lambda):
                    out.add(n.name)
            if isinstance(n, ast.ClassDef):
                out.add(n.name)
                stack += n.bases + n.decorator_list + [k.value for k in n.keywords]
            if isinstance(n, FUNCS + (ast.ClassDef,)) and any(
                isinstance(c, ast.Call) and isinstance(c.func, ast.Name) and c.func.id == "super" for c in ast.walk(n)
            ):
                out.add("__class__")
            continue
        if isinstance(n, ast.Name):
            out.add(n.id)
        stack += list(ast.iter_child_nodes(n))
    return out
