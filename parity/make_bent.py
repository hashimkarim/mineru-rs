"""make_bent.py OUTPUT-FOLDER: outlines of text on seals for the stage `bent`:
arcs, straight lines, and shapes that no text has."""
import json, math, pathlib, random, sys

random.seed(5)


def arc(w, h):
    x, y = random.uniform(0.3, 0.7) * w, random.uniform(0.3, 0.7) * h
    far = random.uniform(0.2, 0.55) * min(w, h)
    near = far * random.uniform(0.4, 0.92)
    start, turn = random.uniform(0, 2 * math.pi), random.uniform(0.2, 5.9)
    flat, noise = random.uniform(0.5, 1.4), random.choice([0, 0, 1, 3])
    n = random.randint(3, 22)
    at = lambda r, i: [x + r * math.cos(start + turn * i / n), y + r * flat * math.sin(start + turn * i / n)]
    points = [at(far, i) for i in range(n + 1)] + [at(near, i) for i in range(n, -1, -1)]
    drop = random.choice([0, 0, 0.15, 0.4])
    points = [p for p in points if random.random() >= drop]
    return [[v + random.uniform(-noise, noise) for v in p] for p in points]


def straight(w, h):
    x, y, a = random.uniform(0, w), random.uniform(0, h), random.uniform(0, math.pi)
    long, high = random.uniform(2, w), random.uniform(1, 40)
    corners = [(0, 0), (long, 0), (long, high), (0, high)]
    points = [[x + u * math.cos(a) - v * math.sin(a), y + u * math.sin(a) + v * math.cos(a)] for u, v in corners]
    if random.random() < 0.5:
        points.insert(random.randrange(1, 4), [v + random.uniform(-9, 9) for v in random.choice(points)])
    return points


def anything(w, h):
    size = random.choice([4, 30, 200])
    x, y = random.uniform(0, w), random.uniform(0, h)
    return [[x + random.uniform(0, size), y + random.uniform(0, size)] for _ in range(random.randint(4, 12))]


out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for part in range(8):
    with open(out / f"{part}.jsonl", "w", encoding="utf-8") as file:
        for _ in range(250):
            w, h = random.randint(40, 500), random.randint(40, 500)
            made = [random.choice([arc, arc, arc, straight, anything])(w, h) for _ in range(random.randint(1, 20))]
            whole = [[[min(max(int(x), 0), w - 1), min(max(int(y), 0), h - 1)] for x, y in o] for o in made]
            file.write(json.dumps([w, h, [o for o in whole if len(o) >= 4]]) + "\n")
