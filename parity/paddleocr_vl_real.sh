#!/usr/bin/env bash
# parity/paddleocr_vl_real.sh [CORPUS]: converts a corpus with the tier
# `paddleocr-vl` and its real model, as a user would, says how long a page takes,
# and leaves the Markdown for `parity/score.sh port paddleocr_vl_real`. Goes on
# where it was stopped; REF=1 starts anew. In a network of its own:
# unshare -rn sh -c 'ip link set lo up; parity/paddleocr_vl_real.sh'
source "$(dirname "$0")/common.sh"
name=${1:-olmocr} out=$STAGES/rs/paddleocr_vl_real/${1:-olmocr} status=0
unset MINERU_MODEL_ONNX_DEVICE
[[ ${REF:-0} == 1 ]] && rm -rf "$out"
mkdir -p "$out"
# Files of the same name are in different folders, and the models load once for each.
while read -r folder; do
  to=$out/$(printf %s "$folder" | md5sum | cut -c1-12)
  [[ -f $to/done ]] && continue
  mkdir -p "$to"
  corpus "$name" | grep -E "^$folder/[^/]*$" | nice xargs -d '\n' "$PROGRAMS/mineru-kit" parse --tier paddleocr-vl -v -o "$to" 2> "$to/log" |
    while read -r line; do echo "$(date +%s.%N) $line"; done > "$to/times"
  (( PIPESTATUS[2] == 0 )) && touch "$to/done" || { echo "stopped or failed: $folder, see $to/log"; status=1; }
done < <(corpus "$name" | xargs -d '\n' dirname | sort -u)
corpus "$name" | "$PY" -I -c '
import hashlib, json, os, statistics, sys
out, times = sys.argv[1], []
for file in map(str.strip, sys.stdin):
    name = hashlib.md5(file.encode()).hexdigest()[:12]
    folder = os.path.join(out, hashlib.md5(os.path.dirname(file).encode()).hexdigest()[:12])
    path = os.path.join(folder, os.path.splitext(os.path.basename(file))[0] + ".md")
    if os.path.exists(path):
        with open(path, encoding="utf-8", newline="") as text, open(os.path.join(out, name + ".jsonl"), "w") as line:
            line.write(json.dumps({"file": file, "markdown": text.read()}) + "\n")
for folder in os.scandir(out):
    if folder.is_dir():
        with open(os.path.join(folder, "times")) as lines:
            done = [float(line.split()[0]) for line in lines if "{" in line]
        times += [b - a for a, b in zip(done, done[1:])]
print(f"{len(times)} files after the first of each folder: median {statistics.median(times):.2f} s, mean {statistics.mean(times):.2f} s, longest {max(times):.1f} s")
' "$out" || status=1
(( status == 0 )) && echo PASS || echo FAIL
exit $status
