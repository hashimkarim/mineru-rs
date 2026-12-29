#!/usr/bin/env bash
# tools/package.sh [--cpu] <folder>: the programs with the libraries they load and
# all licences, in a new folder that runs on its own; with --cpu without the
# libraries for graphics cards. With TARGET set, such as
# x86_64-unknown-linux-gnu.2.28, it builds for that version of glibc, which needs
# cargo-zigbuild. Then converts a PDF with it as a user without any setup would,
# and checks that nothing is kept for Microsoft. `parity/package.sh` checks more.
set -euo pipefail
cd "$(dirname "$0")/.."
cards=()
[[ $1 != --cpu ]] || { cards=(--cpu); shift; }
out=$(realpath -m "$1")
[[ ! -e $out ]] || { echo "$out exists"; exit 1; }
built=${CARGO_TARGET_DIR:-target}
if [[ -n ${TARGET:-} ]]; then
  cargo zigbuild --release -p mineru-cli --target "$TARGET"
  built+=/x86_64-unknown-linux-gnu
else
  cargo build --release -p mineru-cli
fi
mkdir -p "$out"
cp "$built/release/mineru-kit" "$out"
ln -s mineru-kit "$out/mineru"
for name in api models-download openai-server router; do ln -s mineru-kit "$out/mineru-$name"; done
cp -r LICENSE.md README.md THIRD_PARTY.md licenses "$out"
tools/fetch_libs.sh "${cards[@]}" "$out"
if [[ -n ${TARGET:-} ]]; then
  newest=$(find "$out" -type f \( -name 'mineru-kit' -o -name 'llama-server' -o -name '*.so*' \) -exec objdump -T {} + | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1)
  [[ $(printf '%s\n' "$newest" "GLIBC_${TARGET#*gnu.}" | sort -V | tail -1) == "GLIBC_${TARGET#*gnu.}" ]] || { echo "needs $newest"; exit 1; }
fi

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
clean() { env -i HOME="$home" PATH=/usr/bin "$@" > "$home/log" 2>&1 || { cat "$home/log"; exit 1; }; }
clean "$out/mineru-kit" hardware detect
clean "$out/mineru-kit" parse tools/sample.pdf --tier flash -o "$home/sample.md"
grep -q 'A page to try' "$home/sample.md" || { echo "the text is not there"; exit 1; }
clean "$out/llama/bin/llama-server" --version
[[ -z $(find "$home" -ipath '*microsoft*') ]] || { echo "ONNX Runtime keeps reports"; exit 1; }
echo "PASS: $(du -sh "$out" | cut -f1) in $out"
