#!/usr/bin/env bash
# tools/package.sh <folder>: the programs with the libraries they load, in a
# new folder that runs without env.sh. Then converts a PDF with it as a user
# who has only fetched the models would, and checks that nothing is kept for
# Microsoft.
set -euo pipefail
cd "$(dirname "$0")/.."
source env.sh
source parity/common.sh
out=$(realpath -m "$1")
[[ ! -e $out ]] || { echo "$out exists"; exit 1; }
nice cargo build --release -p mineru-cli
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/release/mineru-kit" "$out"
cp -L "$PDFIUM_LIB" "$out"
cp -L "$ORT_DYLIB_PATH" "$out/libonnxruntime.so"
cp -r LICENSE.md THIRD_PARTY.md licenses "$out"

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir "$home/.mineru"
ln -s "$MINERU_HOME/models" "$home/.mineru/models"
pdf=$(corpus sub10 | sort | head -1)
for tier in flash basic; do
  env -i HOME="$home" PATH=/usr/bin "$out/mineru-kit" parse "$pdf" --tier "$tier" -o "$home/$tier.md" 2> "$home/log" || { cat "$home/log"; exit 1; }
  [[ -s $home/$tier.md ]] || { echo "no Markdown with $tier"; exit 1; }
done
kept=$(find "$home" -mindepth 1 ! -name '*.md' ! -name log ! -path "$home/.mineru*")
[[ -z $kept ]] || { echo "left behind: $kept"; exit 1; }
echo "PASS: $(du -sh "$out" | cut -f1) in $out"
