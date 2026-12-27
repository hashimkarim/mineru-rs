#!/usr/bin/env bash
# parity/upstream/record.sh: runs DocVortex's own tests for PDF (MIT, tag
# v0.10.0 in $MINERU_RS_DATA/src/docvortex) and keeps the tables they make.
# Then: parity/stage.sh recover_made upstream-tables
source "$(dirname "$0")/../common.sh"
export TABLES_OUT=$D/made/upstream-tables PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=$here/upstream
mkdir -p "$TABLES_OUT"
cd "$D/src/docvortex" || exit 1
mapfile -t files < <(grep -lE '_table_recovery|native.pdf' -r tests --include='test_*.py')
nice "$PY" -m pytest -p record_tables -p no:cacheprovider -q -n "${JOBS:-8}" "${files[@]}" | tail -5
