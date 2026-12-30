#!/usr/bin/env bash
# parity/paddleocr_vl_zip.sh [CORPUS]: the archives of the tier `paddleocr-vl`, made
# with the recorded results of both models. Their Markdown has to be PaddleOCR's and
# the plain one, but for the addresses of pictures. Every picture has to be there,
# and the blocks have to follow the regions that PaddleOCR keeps, on all pages.
# `parity/stage.sh paddleocr_vl` has to come first. `KNOWN` files may lack an answer.
source "$(dirname "$0")/common.sh"
name=${1:-olmocr} ref=$STAGES/ref/paddleocr_vl/${1:-olmocr} rs=$STAGES/rs/paddleocr_vl_zip/${1:-olmocr}
rm -rf "$rs"; mkdir -p "$rs"
export rs PROGRAMS
corpus "$name" | xargs -d '\n' -P "${JOBS:-6}" -I{} bash -c '
  out=$rs/$(printf %s "$1" | md5sum | cut -c1-12).jsonl
  nice "$PROGRAMS/parity" paddleocr_vl_zip "$1" > "$out.new" 2> "$out.log" && mv "$out.new" "$out"' _ {}
corpus "$name" | "$PY" -I "$here/paddleocr_vl_zip.py" "$ref" "$rs" "${KNOWN:-0}"
