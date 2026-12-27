#!/usr/bin/env bash
# parity/stage.sh STAGE [CORPUS ...]: one stage from the port and from Python,
# line by line. Python's lines are kept; REF=1 makes them again. JOBS files run
# at the same time.
source "$(dirname "$0")/common.sh"
stage=$1 status=0; shift
[[ $# -gt 0 ]] || set -- sub10 docs olmocr hostile
export stage PY PROGRAMS here

run() { # SIDE OUTPUT-DIR < files: one result per file, or none if it stopped
  export side=$1 dir=$2
  xargs -d '\n' -P "${JOBS:-8}" -I{} bash -c '
    out=$dir/$(printf %s "$1" | md5sum | cut -c1-12).jsonl
    [[ -f $out ]] && exit 0
    if [[ $side == python ]]; then command=("$PY" -I "$here/$stage.py"); else command=("$PROGRAMS/parity" "$stage"); fi
    nice "${command[@]}" "$1" > "$out.new" 2> "$out.log" && mv "$out.new" "$out" || echo "$side stopped: $1"' _ {}
}

for name in "$@"; do
  ref=$STAGES/ref/$stage/$name rs=$STAGES/rs/$stage/$name
  [[ ${REF:-0} == 1 ]] && rm -rf "${STAGES:?}/ref/$stage/$name"
  rm -rf "${STAGES:?}/rs/$stage/$name"
  mkdir -p "$ref" "$rs"
  corpus "$name" | run python "$ref"
  corpus "$name" | run port "$rs"
  echo "== $stage $name"
  corpus "$name" | python3 "$here/compare.py" "$ref" "$rs" || status=1
done
(( status == 0 )) && echo PASS || echo FAIL
exit $status
