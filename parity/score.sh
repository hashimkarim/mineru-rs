#!/usr/bin/env bash
# parity/score.sh <python|port> <stage>: scores the Markdown that a stage
# (flash, basic, high, xhigh) wrote for the corpus `olmocr` with the scorer of
# the olmOCR-Bench. Every page has to be there. `parity/stage.sh <stage> olmocr`
# has to come first.
source "$(dirname "$0")/common.sh"
set -e
side=$1 stage=$2 name=$2-$1
[[ $side == python ]] && results=$STAGES/ref/$stage/olmocr || results=$STAGES/rs/$stage/olmocr
[[ $side == python || $side == port ]] || { echo "python or port?"; exit 2; }
data=$D/score/$name out=$D/score/$name.txt
export PLAYWRIGHT_BROWSERS_PATH=$MINERU_RS_SCORER/tools/playwright PYTHONPATH=$B/olmocr-src PYTHONDONTWRITEBYTECODE=1
rm -rf "$data" "$out"; mkdir -p "$data"
ln -s "$B"/olmocr/pdfs "$B"/olmocr/*.jsonl "$data"
"$PY" -I - "$results" "$data/$name" "$B/olmocr/pdfs" <<'P'
import json, sys
from pathlib import Path
results, target, pdfs = map(Path, sys.argv[1:])
pages = {}
for path in results.glob("*.jsonl"):
    for line in open(path):
        if "markdown" in (value := json.loads(line)):
            pages[value["file"]] = value["markdown"]
wanted = [str(path) for path in sorted(pdfs.glob("*/*.pdf"))]
if missing := [path for path in wanted if path not in pages]:
    sys.exit(f"FAIL: no result for {len(missing)} pages, such as {missing[0]}")
for path in map(Path, wanted):
    folder = target / path.parent.name
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{path.stem}_pg1_repeat1.md").write_text(pages[str(path)], encoding="utf-8")
P
cd "$data"
nice "$MINERU_RS_SCORER/envs/scorer/bin/python" -m olmocr.bench.benchmark --dir "$data" --candidate "$name" > "$out" 2>&1 || true
grep -q 'Final Summary' "$out" || { tail "$out"; echo FAIL; exit 1; }
sed -n '/Final Summary/,$p' "$out"
