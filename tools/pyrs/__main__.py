"""Translates Python packages to Rust: `python tools/pyrs CONFIG`."""

import importlib.util
import multiprocessing
import pathlib
import subprocess
import sys
import traceback

import emit
from program import Program, ident

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def main():
    # Configurations share what they have in common.
    sys.path.insert(0, str(pathlib.Path(sys.argv[1]).parent))
    spec = importlib.util.spec_from_file_location("config", sys.argv[1])
    config = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(config)
    p = Program()
    p.add_natives("p", ROOT / "crates/py/src")
    for path, directory in getattr(config, "NATIVES", {}).items():
        p.add_natives(path, ROOT / directory)
    p.libraries = getattr(config, "LIBRARIES", set())
    # Where the reference uses a C version whose messages differ.
    p.edits = getattr(config, "EDITS", {})
    for name, root, crate, only in config.PACKAGES:
        p.add_package(name, root, crate, only)
    p.collect()
    settings = {"taken": set(), "arrays": False, "dynamic": False, "annotations": lambda m, c: False, **getattr(config, "SETTINGS", {})}
    settings["arrays"] = True
    settings["program"] = p
    jobs = []
    for crate, target in config.TARGETS.items():
        tree = {}
        for m in p.modules.values():
            if m.crate != crate:
                continue
            here = tree
            for part in m.parts:
                here = here.setdefault(part, {})
            here[None] = m
        plan(tree, ROOT / target / "src", [], settings, jobs, crate)
    jobs.sort(key=lambda j: -len(j[0].source) if j[0] else 0)
    failed = 0
    # Forked, so that the workers have the program.
    JOBS[:] = jobs
    with multiprocessing.get_context("fork").Pool(min(10, len(jobs))) as pool:
        for name, problem, unknown in pool.imap_unordered(write, range(len(jobs))):
            for k, v in unknown.items():
                p.unknown.setdefault(k, set()).update(v)
            if problem:
                failed += 1
                print(f"failed: {name}: {problem}")
    for name, names in sorted(p.unknown.items()):
        print("missing:", name, *sorted(names))
    sys.exit(failed > 0)


JOBS = []


def plan(tree, out, parts, settings, jobs, crate):
    """Lists the files to write: module, path, the names of its children."""
    children = [k for k in tree if k]
    if not parts:
        f = out / "lib.rs"
    else:
        f = out.joinpath(*parts, "mod.rs") if children else out.joinpath(*parts[:-1], parts[-1] + ".rs")
    jobs.append((tree.get(None), f, sorted(children), not parts, settings, crate))
    for k in children:
        plan(tree[k], out, parts + [k], settings, jobs, crate)


def write(i):
    m, f, children, is_root, settings, crate = JOBS[i]
    name = m.name if m else str(f)
    try:
        text = emit.Module(m, settings).write() if m else "//! A namespace.\n"
    except Exception as e:
        return name, "".join(traceback.format_exception(e)[-3:]), {}
    mods = "".join(f"pub mod {ident(k)};\n" for k in children)
    first, _, rest = text.partition("\n")
    head = '#![allow(warnings, clippy::all)]\n#![recursion_limit = "512"]\n' if is_root else ""
    f.parent.mkdir(parents=True, exist_ok=True)
    if is_root:
        found = [(x.name, "::".join([ident(q) for q in x.parts] + ["module"])) for x in settings["program"].modules.values() if x.file and x.crate == crate]
        rest += "\n/// Makes the modules known by name.\npub fn register() {\n" + "".join(f'py::os::register("{n}", {q});\n' for n, q in found) + "}\n"
    text = first + "\n" + head + mods + rest
    # In code a line ends in a space only where nothing follows a semicolon.
    text = text.replace("; \n", ";\n")
    # rustfmt would follow `mod`, so it formats the text and not the file.
    r = subprocess.run(["rustfmt", "--edition", "2024", "--config-path", str(ROOT)], input=text, capture_output=True, text=True)
    if r.returncode:
        f.write_text(text)
        return name, "rustfmt: " + r.stderr[:600], m.program.unknown if m else {}
    if not f.exists() or f.read_text() != r.stdout:
        f.write_text(r.stdout)
    return name, "", m.program.unknown if m else {}


main()
