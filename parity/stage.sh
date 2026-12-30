#!/usr/bin/env bash
# parity/stage.sh STAGE [CORPUS ...]: one stage from the port and from Python,
# line by line. Python's lines are kept; REF=1 makes them again. JOBS files run
# at the same time.
source "$(dirname "$0")/common.sh"
stage=$1 status=0; shift
[[ $# -gt 0 ]] || set -- sub10 docs olmocr hostile
PYTHON=$PY
[[ $stage == paddleocr_vl ]] && PYTHON=$MINERU_RS_PADDLE/env/bin/python
export stage PROGRAMS here
# The points and lines of a table, which nothing shows, are whole numbers in Python now and then.
[[ $stage == tables || $stage == recover || $stage == recover_made ]] && export NUMBERS=1

run() { # SIDE OUTPUT-DIR < files: one result per file, or none if it stopped
  export side=$1 dir=$2
  if [[ $side == python ]]; then
    # Many files per process, as importing takes longer than most files do.
    nice xargs -d '\n' -P "${JOBS:-8}" -n "${BATCH:-8}" "$PYTHON" -I "$here/run_stage.py" "$stage" "$dir"
    return
  fi
  xargs -d '\n' -P "${JOBS:-8}" -I{} bash -c '
    out=$dir/$(printf %s "$1" | md5sum | cut -c1-12).jsonl
    [[ -f $out ]] && exit 0
    nice "$PROGRAMS/parity" "$stage" "$1" > "$out.new" 2> "$out.log" && mv "$out.new" "$out" || echo "$side stopped: $1"' _ {}
}

for name in "$@"; do
  ref=$STAGES/ref/$stage/$name rs=$STAGES/rs/$stage/$name
  [[ ${REF:-0} == 1 ]] && rm -rf "${STAGES:?}/ref/$stage/$name"
  rm -rf "${STAGES:?}/rs/$stage/$name"
  mkdir -p "$ref" "$rs"
  # Some stages look at the first $PAGES pages or $REGIONS regions only; both sides have to.
  part="${PAGES:+PAGES=$PAGES }${REGIONS:+REGIONS=$REGIONS }"
  if [[ -n $(ls "$ref") && $(cat "$ref/part" 2>/dev/null) != "$part" ]]; then
    echo "== $stage $name: Python's lines need \"$(cat "$ref/part" 2>/dev/null)\"; set that, or REF=1"; status=1; continue
  fi
  [[ -z $part ]] || echo "$part" > "$ref/part"
  corpus "$name" | run python "$ref"
  corpus "$name" | run port "$rs"
  echo "== $stage $name"
  corpus "$name" | "$PY" -I "$here/compare.py" "$ref" "$rs" || status=1
done
(( status == 0 )) && echo PASS || echo FAIL
exit $status
