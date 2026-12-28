#!/usr/bin/env bash
# tools/package.sh [--cpu] <folder>: the programs with the libraries they load,
# in a new folder that runs without env.sh; with --cpu without the libraries
# for graphics cards. Then converts a PDF with it as a user
# who has only fetched the models would, and checks that nothing is kept for
# Microsoft.
set -euo pipefail
cd "$(dirname "$0")/.."
source env.sh
source parity/common.sh
cards=1
[[ $1 != --cpu ]] || { cards=0; shift; }
out=$(realpath -m "$1")
[[ ! -e $out ]] || { echo "$out exists"; exit 1; }
nice cargo build --release -p mineru-cli
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/release/mineru-kit" "$out"
ln -s mineru-kit "$out/mineru"
for name in api models-download openai-server router; do ln -s mineru-kit "$out/mineru-$name"; done
cp -L "$PDFIUM_LIB" "$out"
cp -L "$ORT_DYLIB_PATH" "$out/libonnxruntime.so"
llama=$(realpath "$(dirname "$MINERU_LLAMA_SERVER")/..")
mkdir -p "$out/llama/bin"
cp "$llama/bin/llama-server" "$llama/bin/libggml-cpu.so" "$out/llama/bin"
cp -rL "$llama/lib" "$out/llama"
if (( cards )); then
  cp -L "$MINERU_WEBGPU_LIBRARY" "$out"
  cp "$llama/bin/libggml-vulkan.so" "$out/llama/bin"
fi
cp -r LICENSE.md THIRD_PARTY.md licenses "$out"

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir "$home/.mineru"
ln -s "$MINERU_HOME/models" "$home/.mineru/models"
pdf=$(corpus sub10 | sort | head -1)
small=$MINERU_RS_CORPORA/sub10/12.pdf
says() { env -i HOME="$home" PATH=/usr/bin "$out/mineru-kit" hardware detect; }
says > "$home/log" || { cat "$home/log"; exit 1; }
cat "$home/log"
for tier in flash basic; do
  env -i HOME="$home" PATH=/usr/bin "$out/mineru-kit" parse "$pdf" --tier "$tier" -o "$home/$tier.md" 2> "$home/log" || { cat "$home/log"; exit 1; }
  [[ -s $home/$tier.md ]] || { echo "no Markdown with $tier"; exit 1; }
done
env -i HOME="$home" PATH=/usr/bin "$out/mineru-kit" parse "$small" --tier standard -o "$home/standard.md" 2> "$home/log" || { cat "$home/log"; exit 1; }
[[ -s $home/standard.md ]] || { echo "no Markdown with standard"; exit 1; }
# the library, with its server
library() { env -i HOME="$home" PATH=/usr/bin "$out/mineru" "$@" > "$home/log" 2>&1 || { cat "$home/log"; exit 1; }; }
library server start
library parse "$small" --tier flash --pages 1
[[ -s $home/log ]] || { echo "no text from the library"; exit 1; }
library server stop
kept=$(find "$home" -mindepth 1 ! -name '*.md' ! -name log ! -path "$home/.mineru*")
[[ -z $kept ]] || { echo "left behind: $kept"; exit 1; }
echo "PASS: $(du -sh "$out" | cut -f1) in $out"
