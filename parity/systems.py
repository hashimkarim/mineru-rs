#!/usr/bin/env python3
"""parity/systems.py <reference> <other> [<name of the other>]

Compares the outputs that tools/check_package.sh made on two systems, also inside
of zip files, and prints a table for people. Text, structure, numbers and pictures
have to be the same. The names of links in a web page are made from its address,
which differs, so they are numbered in the order they come. What may differ is in parity/systems.known, by system and
file, with the largest difference of numbers that is allowed there. Exit code 1 if
anything else differs."""
import difflib
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path

KNOWN = Path(__file__).parent / "systems.known"


def known(system):
    """`system file kinds number`, where `number` is the most that one may differ."""
    out = {}
    for line in KNOWN.read_text().splitlines() if KNOWN.exists() else []:
        if line and not line.startswith("#"):
            name, file, kinds, number = line.split()
            if name == system:
                out[file] = set(kinds.split(",")), float(number)
    return out


def plain(name, data):
    names = {}
    number = lambda found: names.setdefault(found[0], b"html-%d" % len(names))
    return re.sub(rb"html-[0-9a-f]{20}(?![0-9a-f])", number, data) if name.endswith((".md", ".json")) else data


def contents(folder):
    """Every file, by its name, and by the name inside if it is in an archive."""
    out = {}
    for path in folder.rglob("*"):
        name = path.relative_to(folder).as_posix()
        if path.suffix == ".zip":
            with zipfile.ZipFile(path) as archive:
                out |= {f"{name}/{inner}": archive.read(inner) for inner in archive.namelist()}
        elif path.is_file():
            out[name] = path.read_bytes()
    return {name: plain(name, data) for name, data in out.items()}


def walk(a, b, place, found):
    if isinstance(a, dict) and isinstance(b, dict):
        if list(a) != list(b):
            found.append(("structure", place, f"{list(a)} / {list(b)}", 0))
        for key in a:
            if key in b:
                walk(a[key], b[key], f"{place}.{key}", found)
    elif isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            found.append(("structure", place, f"{len(a)} / {len(b)} entries", 0))
        for i, (x, y) in enumerate(zip(a, b)):
            walk(x, y, f"{place}[{i}]", found)
    elif isinstance(a, (int, float)) and isinstance(b, (int, float)) and type(a) is type(b) and type(a) is not bool:
        if repr(a) != repr(b):
            found.append(("number", place, f"{a!r} / {b!r}", abs(a - b)))
    elif a != b or type(a) is not type(b):
        found.append(("text", place, f"{str(a)[:150]!r} / {str(b)[:150]!r}", 0))


def compare(name, a, b):
    if a == b:
        return []
    found = []
    if name.endswith(".json"):
        walk(json.loads(a), json.loads(b), "", found)
        return found or [("bytes", "", "the same JSON in other bytes", 0)]
    if name.endswith(".md"):
        lines = (data.decode().splitlines(keepends=True) for data in (a, b))
        changed = [d for d in difflib.unified_diff(*lines, n=0) if d[:3] not in ("---", "+++") and d[0] in "+-"]
        return [("text", "", "".join(changed)[:2000], 0)]
    return [("picture", "", " / ".join(hashlib.sha256(data).hexdigest()[:12] for data in (a, b)), 0)]


def main(reference, other, system):
    allowed = known(system)
    files, others = contents(Path(reference)), contents(Path(other))
    bad, equal, details = [], 0, []
    print("| File | Differences | Largest of a number |\n| --- | --- | --- |")
    for name in sorted(files | others):
        if name not in files or name not in others:
            bad.append(name)
            print(f"| {name} | only on one side | |")
            continue
        found = compare(name, files[name], others[name])
        if not found:
            equal += 1
            continue
        kinds = {kind for kind, *_ in found}
        largest = max(size for *_, size in found)
        may, most = allowed.get(name, (set(), 0))
        is_known = kinds <= may and largest <= most
        if not is_known:
            bad.append(name)
        counts = ", ".join(f"{sum(f[0] == kind for f in found)} {kind}" for kind in sorted(kinds))
        print(f"| {name} | {counts}{' (known)' if is_known else ''} | {largest:.3g} |")
        details += [f"{name}: {kind} {place}: {what}" for kind, place, what, _ in found[:12]]
    print(f"\n{equal} of {len(files | others)} files are the same; {len(bad)} differ in a way that is not known.")
    print("\n".join(details), file=sys.stderr)
    return bool(bad) or not files


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else Path(sys.argv[2]).name))
