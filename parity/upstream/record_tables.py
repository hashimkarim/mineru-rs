"""A pytest plugin that keeps the tables DocVortex's own tests are about.

    pytest -p record_tables …    with TABLES_OUT=FOLDER

Each input that a test makes for the recovery of tables is written once, and
again with small changes: other rules, places, angles and missing text. Stage
`recover_made` reads them on both sides."""
import hashlib, json, math, os, random

from docvortex.analyzers.native.pdf._table_recovery import contracts

KEPT = []
original = contracts.NativeTableInput.__init__


def init(self, *args, **kwargs):
    original(self, *args, **kwargs)
    KEPT.append(self)


def box(value):
    try:
        value = [float(v) for v in value]
    except (TypeError, ValueError):
        return None
    return value if len(value) == 4 and all(map(math.isfinite, value)) else None


def plain(table):
    chars = []
    for i, c in enumerate(table.chars):
        bbox, text = box(c.get("bbox")), c.get("char")
        angle, origin = c.get("writing_angle"), c.get("origin")
        if bbox is None or not isinstance(text, str) or not isinstance(angle, (int, float, type(None))):
            continue
        if origin is not None:
            origin = [float(v) for v in origin]
        chars.append({"char": text, "bbox": bbox, "tight_bbox": box(c.get("tight_bbox")), "loose_bbox": box(c.get("loose_bbox")),
                      "origin": origin, "writing_angle": float(angle or 0), "char_idx": int(c.get("char_idx", i)),
                      "is_generated": bool(c.get("is_generated"))})
    rules = [[box(r.bbox), float(r.width), r.orientation] for r in table.drawing_lines]
    paths = [[box(r.bbox), int(r.segment_count), bool(r.fill_visible), bool(r.stroke_visible)] for r in table.rectangles]
    return {"bbox": box(table.table_bbox), "page": [float(v) for v in table.page_size], "angle": table.angle,
            "chars": chars, "rules": [r for r in rules if r[0]], "paths": [p for p in paths if p[0]]}


def changed(table, seed):
    """The table with one or two small changes."""
    r = random.Random(seed)
    new = json.loads(json.dumps(table))
    for _ in range(r.randint(1, 2)):
        kind = r.randrange(7)
        chars, rules = new["chars"], new["rules"]
        if kind == 0 and rules:
            del rules[r.randrange(len(rules))]
        elif kind == 1 and rules:
            rule = r.choice(rules)
            side = r.randrange(4)
            rule[0][side] += r.choice((-6, -1, 1, 6))
        elif kind == 2 and chars:
            i = r.randrange(len(chars))
            del chars[i:i + r.randint(1, 4)]
        elif kind == 3:
            for c in chars:
                dy = r.uniform(-0.6, 0.6)
                c["bbox"][1] += dy
                c["bbox"][3] += dy
        elif kind == 4 and chars:
            at, by = r.choice(chars)["bbox"][1], r.choice((-3, -1.5, 1.5, 3))
            for c in chars:
                if c["bbox"][1] >= at:
                    c["bbox"][1] += by
                    c["bbox"][3] += by
        elif kind == 5:
            new["angle"] = r.choice((90, 180, 270))
        elif kind == 6 and chars:
            i = r.randrange(len(chars))
            for c in chars[i:i + r.randint(1, 5)]:
                c["bbox"][0] += r.choice((-8, -2, 2, 8))
                c["bbox"][2] = max(c["bbox"][2], c["bbox"][0] + 1)
    new["rules"] = [x for x in new["rules"] if x[0][2] > x[0][0] and x[0][3] > x[0][1]]
    return new


def pytest_configure(config):
    contracts.NativeTableInput.__init__ = init


def pytest_runtest_teardown(item):
    # Looked at only now, so that the tests run as they would without this.
    tables, KEPT[:] = [t for t in KEPT if t.chars], []
    for table in tables:
        try:
            made = plain(table)
            numbers = [c["char_idx"] for c in made["chars"]]
            if min(numbers, default=-1) < 0 or len(set(numbers)) < len(numbers):
                continue  # Random numbers, which no page has.
            line = json.dumps(made, ensure_ascii=False, allow_nan=False)
        except (TypeError, ValueError, AttributeError):
            continue
        key = hashlib.md5(line.encode()).hexdigest()[:16]
        out = os.path.join(os.environ["TABLES_OUT"], key + ".jsonl")
        if len(table.chars) > 1500 or os.path.exists(out):
            continue
        made = [json.loads(line)] + [changed(json.loads(line), key + str(n)) for n in range(1, 1 + 12 if len(line) < 80_000 else 2)]
        with open(out + str(os.getpid()), "w") as file:
            for n, one in enumerate(made):
                file.write(json.dumps({"id": f"{key}/{n}", **one}, ensure_ascii=False) + "\n")
        os.replace(file.name, out)
