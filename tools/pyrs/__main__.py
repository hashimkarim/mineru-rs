"""Translates Python packages to Rust: `python tools/pyrs CONFIG`."""

import importlib.util
import pathlib
import shutil
import subprocess
import sys

import emit
from program import Program, ident

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def main():
    spec = importlib.util.spec_from_file_location("config", sys.argv[1])
    config = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(config)
    p = Program()
    p.add_natives("p", ROOT / "crates/py/src")
    for path, directory in getattr(config, "NATIVES", {}).items():
        p.add_natives(path, ROOT / directory)
    for name, root, crate, only in config.PACKAGES:
        p.add_package(name, root, crate, only)
    p.collect()
    settings = {"taken": set(), "arrays": False, "dynamic": False, "annotations": lambda m, c: False, **getattr(config, "SETTINGS", {})}
    settings["arrays"] = True
    for crate, target in config.TARGETS.items():
        out = ROOT / target / "src"
        tree = {}
        for m in p.modules.values():
            if m.crate != crate:
                continue
            here = tree
            for part in m.parts:
                here = here.setdefault(part, {})
            here[None] = m
        keep = getattr(config, "KEEP", {}).get(crate, set())
        files = []
        write(tree, out, [], settings, files, keep)
        # One call for all files, which rustfmt handles in parallel enough.
        subprocess.run(["rustfmt", "--edition", "2024", "--config-path", str(ROOT), "--config", "skip_children=true"][:5] + [str(f) for f in files], check=False)
    for name, names in sorted(p.unknown.items()):
        print("missing:", name, *sorted(names))


def write(tree, out, parts, settings, files, keep):
    m = tree.get(None)
    children = [k for k in tree if k]
    text = emit.Module(m, settings).write() if m else "//! A namespace.\n"
    mods = "".join(f"pub mod {ident(k)};\n" for k in sorted(children))
    if not parts:
        head = "#![allow(warnings, clippy::all)]\n#![recursion_limit = \"512\"]\n"
        text, rest = text.split("\n", 1) if m else (text, "")
        text = text + "\n" + head + mods + rest
        f = out / "lib.rs"
    else:
        lines = text.split("\n", 1)
        text = lines[0] + "\n" + mods + (lines[1] if len(lines) > 1 else "")
        f = out.joinpath(*parts, "mod.rs") if children else out.joinpath(*parts[:-1], parts[-1] + ".rs")
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(text)
    files.append(f)
    for k in children:
        write(tree[k], out, parts + [k], settings, files, keep)


main()
