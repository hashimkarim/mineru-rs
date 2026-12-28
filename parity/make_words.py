"""Writes text for the stage `words`: pieces of the documents that Python read,
and mixtures of scripts. Arguments: folder with results, output folder."""
import json
import random
import re
import sys
from pathlib import Path

random.seed(7)
source, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
pieces = []
wanted = re.compile(r'"content": "((?:[^"\\]|\\.){2,400})"')
for path in sorted(source.glob("*/*.jsonl")):
    text = path.read_text(encoding="utf-8", errors="replace")
    found = [json.loads(f'"{piece}"') for piece in wanted.findall(text[:400_000])]
    strange = [piece for piece in found if any(ord(c) > 0xE00 for c in piece)]
    pieces += random.sample(strange, min(40, len(strange))) + random.sample(found, min(3, len(found)))
random.shuffle(pieces)
pieces = pieces[:30_000]
RANGES = [(0x20, 0x7F)] * 3 + [(0x4E00, 0x9FFF)] * 4 + [
    (0x300, 0x36F), (0x3040, 0x30FF), (0x3130, 0x318F), (0xAC00, 0xD7A3), (0xE00, 0xE7F), (0xE80, 0xEFF),
    (0x1000, 0x109F), (0x1780, 0x17FF), (0xF00, 0xFFF), (0x3400, 0x4DBF), (0xF900, 0xFAFF), (0x20000, 0x323AF),
    (0xFF00, 0xFFEF), (0xE000, 0xE010), (0x900, 0x97F), (0x600, 0x6FF), (0x1F, 0x21), (0x2A, 0x2A),
]
known = [c for piece in pieces for c in piece if 0x4E00 <= ord(c) <= 0x9FD5] or ["中"]
def letters():
    low, high = random.choice(RANGES)
    if low == 0x4E00 and random.random() < 0.7:
        at = random.randrange(len(known))
        return "".join(known[at : at + random.randint(1, 9)])
    return "".join(chr(random.randint(low, high)) for _ in range(random.randint(1, 5)))
mixed = ["".join(letters() + random.choice(["", "", "", " ", "*", "̈"]) for _ in range(random.randint(1, 7))) for _ in range(30_000)]
every = pieces + mixed
for start in range(0, len(every), 5000):
    lines = [json.dumps(text) for text in every[start : start + 5000]]
    (out / f"{start // 5000}.jsonl").write_text("\n".join(lines) + "\n")
print(len(pieces), len(mixed))
