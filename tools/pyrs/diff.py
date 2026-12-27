"""Shows where two outputs differ, a short window for each line."""

import sys

a, b = (open(p, encoding="utf-8", errors="surrogateescape").read().split("\n") for p in sys.argv[1:3])
limit = int(sys.argv[3]) if len(sys.argv) > 3 else 20
shown = 0
for i, (x, y) in enumerate(zip(a, b), 1):
    if x != y:
        k = next((k for k, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
        print(f"line {i}, column {k}:\n  python: {ascii(x[max(0, k - 50) : k + 70])}\n  rust:   {ascii(y[max(0, k - 50) : k + 70])}")
        shown += 1
        if shown >= limit:
            break
if len(a) != len(b):
    print(f"python has {len(a)} lines, rust {len(b)}")
