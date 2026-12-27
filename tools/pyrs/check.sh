#!/usr/bin/env bash
# Translates the checks, builds them and compares their output with CPython's.
# Names of checks may be given.
set -euo pipefail
cd "$(dirname "$0")/../.."
source env.sh
python=$MINERU_RS_DATA/envs/mineru/bin/python
out=$MINERU_RS_DATA/tmp/checks
mkdir -p "$out"
PYTHONHASHSEED=0 "$python" tools/pyrs tools/pyrs/config_checks.py
python3 tools/gen_names.py
cargo build -q -p pycheck
check() {
    name=$1
    PYTHONHASHSEED=0 PYTHONPATH=tools/pyrs "$python" -X utf8 -c "
import sys, checks.$name as m
sys.stdout.reconfigure(errors='surrogatepass')
m.run()" > "$out/$name.py.txt" &
    "${CARGO_TARGET_DIR:-target}/debug/pycheck" "$name" > "$out/$name.rs.txt"
    wait $!
    if cmp -s "$out/$name.py.txt" "$out/$name.rs.txt"; then
        echo "same: $name ($(wc -l < "$out/$name.py.txt") lines)"
    else
        echo "DIFFERENT: $name"
        python3 tools/pyrs/diff.py "$out/$name.py.txt" "$out/$name.rs.txt" "${LINES_SHOWN:-20}"
        return 1
    fi
}
jobs=()
for f in tools/pyrs/checks/*.py; do
    name=$(basename "$f" .py)
    [ "$name" = __init__ ] && continue
    [ $# -gt 0 ] && [[ " $* " != *" $name "* ]] && continue
    check "$name" > "$out/$name.log" 2>&1 &
    jobs+=("$!:$name")
done
status=0
for j in "${jobs[@]}"; do
    wait "${j%%:*}" || status=1
    cat "$out/${j##*:}.log"
done
exit $status
