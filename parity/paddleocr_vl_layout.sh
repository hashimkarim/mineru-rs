#!/usr/bin/env bash
# parity/paddleocr_vl_layout.sh [CORPUS]: the regions that the tier `paddleocr-vl`
# finds with its layout model, against those that the same model gives with
# PaddlePaddle. The numbers of the two engines and of the smaller pictures differ
# in their last digits, so this says how far apart they are. It fails if a page
# has other regions than `KNOWN` such pages, or a corner is more than a pixel off.
# `parity/stage.sh paddleocr_vl` has to come first; it compares the rest exactly.
source "$(dirname "$0")/common.sh"
name=${1:-olmocr} ref=$STAGES/ref/paddleocr_vl/${1:-olmocr} rs=$STAGES/rs/paddleocr_vl_layout/${1:-olmocr}
rm -rf "$rs"; mkdir -p "$rs"
export rs PROGRAMS OWN=1 OMP_NUM_THREADS=3
corpus "$name" | xargs -d '\n' -P "${JOBS:-3}" -I{} bash -c '
  out=$rs/$(printf %s "$1" | md5sum | cut -c1-12).jsonl
  nice "$PROGRAMS/parity" paddleocr_vl "$1" > "$out.new" 2> "$out.log" && mv "$out.new" "$out"' _ {}
corpus "$name" | "$PY" -I -c '
import hashlib, json, os, sys
ref, rs, known = sys.argv[1], sys.argv[2], int(sys.argv[3])
pages = same = 0
corner = score = 0.0
others, blocks = [], 0
for file in map(str.strip, sys.stdin):
    name = hashlib.md5(file.encode()).hexdigest()[:12] + ".jsonl"
    sides = []
    for folder in (ref, rs):
        with open(os.path.join(folder, name), encoding="utf-8") as lines:
            lines = [json.loads(line) for line in lines]
        sides.append({(line["page"], line["step"]): line["value"] for line in lines if "step" in line})
    for page in sorted({page for page, _ in sides[0]}):
        pages += 1
        a, b = (side[page, "kept"] if (page, "kept") in side else None for side in sides)
        if b is None or [r["label"] for r in a] != [r["label"] for r in b] or any(
            abs(x - y) > 1 for p, q in zip(a, b) for x, y in zip(p["box"], q["box"])
        ):
            others.append(f"{os.path.basename(file)} page {page}: {len(a)} and {len(b or [])} regions")
            continue
        for p, q in zip(a, b):
            corner = max([corner] + [abs(x - y) for s, t in zip(p["quad"], q["quad"]) for x, y in zip(s, t)])
            score = max(score, abs(p["score"] - q["score"]))
        same += a == b
        blocks += sides[0][page, "blocks"] == sides[1][page, "blocks"]
print(f"{pages} pages; the same regions in the same order on {pages - len(others)}, blocks with equal pixels on {blocks}")
print(f"corners differ by at most {corner:.4f} pixels, scores by {score:.6f}")
print("\n".join(others))
is_good = pages and len(others) <= known and corner <= 1
print("PASS" if is_good else "FAIL")
sys.exit(not is_good)
' "$ref" "$rs" "${KNOWN:-0}"
