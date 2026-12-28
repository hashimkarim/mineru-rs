"""parity/make_tokens.py FOLDER: rows of tokens as the formula model may write
them, most of which come again and again, for the stage `stuck`."""
import json, random, sys
from pathlib import Path

AND, EQUALS, SLASH, OPEN, CLOSE, END, QUAD, BEGIN = 28, 51, 82, 113, 115, 492, 2105, 2601
MARKS = [AND, EQUALS, SLASH, OPEN, CLOSE, END, QUAD, BEGIN]


def phrase(size, kinds, marks):
    """Tokens out of a few kinds, with whole commands now and then."""
    out = []
    while len(out) < size:
        if random.random() < marks:
            out += random.choice([[SLASH, BEGIN, OPEN], [SLASH, END, OPEN], [AND], [EQUALS], [SLASH, QUAD], [CLOSE]])
        else:
            out.append(random.choice(kinds))
    return out[:size]


def row():
    size = 256 * random.choice([2, 3, 3, 3, 4, 4, 4, 5, 6, 7, 9]) + random.choice([0] * 12 + [1, -1])
    kinds = random.sample(range(3, 3000), random.choice([2, 5, 12, 40, 200]))
    marks = random.choice([0, 0, 0.02, 0.1, 0.3])
    head = phrase(random.choice([0, 1, 40, 200, 250, 256, 300, 500, 512, 600, 768]), kinds, marks)
    period = random.choice([1, 2, 3, 7, 12, 31, 32, 33, 34, 40, 64, 100, 127, 128, 129, 150, 191, 192, 200, 256, 300])
    part = [SLASH, QUAD] if random.random() < 0.04 else phrase(period, kinds, marks)
    if random.random() < 0.15:
        # Arrays that are opened but not closed.
        part = [SLASH, BEGIN, OPEN] + part
    tail = []
    while len(head) + len(tail) < size:
        tail += part
        if random.random() < 0.05:
            tail += phrase(random.choice([1, 3, 20]), kinds, marks)
    out = (head + tail)[:size]
    for _ in range(random.choice([0, 0, 0, 0, 1, 1, 2, 5, 30])):
        out[random.randrange(size)] = random.choice(kinds + MARKS)
    if random.random() < 0.2:
        # The end of the row once more.
        offset, width = random.randint(20, 400), random.choice([128, 256, 256, 300])
        if offset + width <= size:
            out[size - width:] = out[size - width - offset:size - offset]
    return [0] + [max(3, token) for token in out]


folder = Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
random.seed(45)
for number in range(8):
    with open(folder / f"{number}.jsonl", "w") as file:
        for _ in range(5000):
            file.write(json.dumps(row()) + "\n")
