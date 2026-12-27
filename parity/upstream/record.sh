#!/usr/bin/env bash
# parity/upstream/record.sh [tables|pdfs]: runs DocVortex's own tests for PDF
# (MIT, tag v0.10.0 in $MINERU_RS_DATA/src/docvortex) and keeps the tables or
# the PDF files they make, as the corpora upstream-tables and upstream-pdfs.
source "$(dirname "$0")/../common.sh"
what=${1:-tables}
export TABLES_OUT=$D/made/upstream-tables PDFS_OUT=$D/made/upstream-pdfs
export PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=$here/upstream
mkdir -p "$TABLES_OUT" "$PDFS_OUT"
cd "$D/src/docvortex" || exit 1
mapfile -t files < <(grep -lE '_table_recovery|native.pdf|pdfium|PDFDocument' -r tests --include='test_*.py')
nice "$PY" -m pytest -p "record_$what" -p no:cacheprovider -q -n "${JOBS:-8}" "${files[@]}" | tail -5
