#!/usr/bin/env bash
# parity/package.sh <folder made by tools/package.sh>: converts files with three
# tiers and with the library, as a user who has only fetched the models would, and
# checks that nothing is left behind or kept for Microsoft.
source "$(dirname "$0")/common.sh"
set -e
out=$(realpath "$1")
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir "$home/.mineru"
ln -s "$MINERU_HOME/models" "$home/.mineru/models"
pdf=$(corpus sub10 | head -1)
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
echo "PASS: $out"
