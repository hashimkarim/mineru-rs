#!/usr/bin/env bash
# parity/selftest.sh [script ...]: does every comparison notice when the port
# is wrong? Runs each script with the real programs, which must pass, and then
# with programs that crash, do nothing, or make one small fault, which must
# fail. The sets of files are small. With `unmeant`, both programs are right but no answer
# may be an error: that has to fail too, as those that both sides refuse are not simply equal.
source "$(dirname "$0")/common.sh"
export REAL=$PROGRAMS JOBS=${JOBS:-2}
work=$D/tmp/selftest
[[ $# -gt 0 ]] || rm -rf "$work"
mkdir -p "$work/bin"
for program in parity mineru-kit; do
  printf '#!/bin/sh\nexec "%s" -I "%s/stand_ins/broken.py" "$(basename "$0")" "$@"\n' "$PY" "$here" > "$work/bin/$program"
  chmod +x "$work/bin/$program"
done
kit=$work/bin/mineru-kit
alone="unshare -rn"
declare -A commands=(
  [page]="$here/stage.sh page sub10"
  [flash]="$here/stage.sh flash sub10"
  [archive]="$here/stage.sh archive sub10"
  [paddleocr_vl]="$here/stage.sh paddleocr_vl sub10"
  [paddleocr_vl_zip]="$here/paddleocr_vl_zip.sh sub10"
  [basic]="$here/stage.sh basic seals"
  [to_html]="$here/stage.sh to_html documents"
  [config]="$PY $here/config.py $work/bin/parity"
  [options]="$PY $here/options.py $kit"
  [exits]="$PY $here/exit_codes.py $kit"
  [hardware]="$PY $here/hardware.py $kit"
  [vlm_server]="$PY $here/vlm_server.py $kit"
  [assist]="$PY $here/assist.py $kit titles"
  [api]="$alone $PY $here/api_server.py $kit flash"
  [remote]="$alone $PY $here/remote.py $kit"
  [file_parse]="$alone $PY $here/file_parse.py $kit"
  [router]="$alone $PY $here/router.py $kit keys"
  [library]="$alone $PY $here/library.py $kit cli"
  [robust]="$alone $PY $here/robust.py $kit batch signals"
  [planes]="$PY $here/planes.py $work/bin/parity $(corpus odd-planes | head -n 2 | tr '\n' ' ')"
  [cost]="$PY $here/cost.py 1 0-3 flash -- $B/sub10/12.pdf"
)
declare -A faults=(
  [page]="crash silent late bit number text extra missing"
  [flash]="crash silent late order kind number text extra missing"
  [archive]="crash silent late order kind number text extra missing"
  [paddleocr_vl]="crash silent late bit number text extra missing"
  [paddleocr_vl_zip]="crash silent late bit number text extra missing"
  [basic]="crash late text"
  [to_html]="crash silent text missing"
  [config]="crash silent text number"
  [options]="crash silent text extra missing"
  [exits]="crash silent"
  [hardware]="crash silent text"
  [vlm_server]="crash silent text unmeant"
  [assist]="crash silent text missing"
  [api]="crash silent text unmeant"
  [remote]="crash silent text extra missing unmeant"
  [file_parse]="crash silent text unmeant"
  [router]="crash silent text unmeant"
  [library]="crash silent text unmeant"
  [robust]="crash silent"
  [planes]="crash silent late number extra missing"
  [cost]="crash silent late missing"
)
one() { # script
  local bad=0 fault expected got
  for fault in none ${faults[$1]}; do
    export FAULT=$fault APPLIED=$work/applied-$1-$fault
    rm -f "$APPLIED"
    unset MEANT
    [[ $fault != unmeant ]] || { export MEANT=none FAULT=none; touch "$APPLIED"; }
    PARITY_PROGRAMS=$work/bin nice ${commands[$1]} > "$work/$1-$fault.txt" 2>&1 && got=pass || got=fail
    [[ $fault == none ]] && expected=pass || expected=fail
    [[ $fault == none || -e $APPLIED ]] || got="nothing: the fault was not applied"
    [[ $got == "$expected" ]] && continue
    echo "$1 with fault \"$fault\": expected $expected, got $got (see $work/$1-$fault.txt)"; bad=1
  done
  (( bad )) || echo "$1: passes as it is, fails with $(wc -w <<< "${faults[$1]}") faults"
  return $bad
}
[[ $# -gt 0 ]] || set -- "${!commands[@]}"
status=0
for script in "$@"; do
  while (( $(jobs -rp | wc -l) >= ${AT_ONCE:-3} )); do wait -n || status=1; done
  one "$script" &
done
while (( $(jobs -rp | wc -l) )); do wait -n || status=1; done
(( status == 0 )) && echo PASS || echo FAIL
exit $status
