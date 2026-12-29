#!/usr/bin/env bash
# tools/package.sh [--cpu] <folder>: the programs with the libraries they load and
# all licences, in a new folder that runs on its own, for this system (on Windows
# in Git Bash); with --cpu without the libraries for graphics cards, which only
# Linux has. With TARGET set, such as x86_64-unknown-linux-gnu.2.28, it builds for
# that version of glibc, which needs cargo-zigbuild. Then converts a PDF with it
# as a user without any setup would. `tools/check_package.sh` and
# `parity/package.sh` check more.
set -euo pipefail
cd "$(dirname "$0")/.."
cards=()
[[ $1 != --cpu ]] || { cards=(--cpu); shift; }
[[ $1 == /* ]] && out=$1 || out=$PWD/$1
[[ ! -e $out ]] || { echo "$out exists"; exit 1; }
built=${CARGO_TARGET_DIR:-target}
exe=
case $(uname -s) in
  Darwin) export MACOSX_DEPLOYMENT_TARGET=14.0 ;; # as ONNX Runtime
  Linux) ;;
  *) exe=.exe ;;
esac
if [[ -n ${TARGET:-} ]]; then
  cargo zigbuild --release -p mineru-cli --target "$TARGET"
  built+=/x86_64-unknown-linux-gnu
else
  cargo build --release -p mineru-cli ${exe:+-p launcher}
fi
mkdir -p "$out"
cp "$built/release/mineru-kit$exe" "$out"
for name in mineru mineru-{api,models-download,openai-server,router}; do
  # An archive for Windows cannot hold links.
  if [[ -n $exe ]]; then cp "$built/release/launcher.exe" "$out/$name.exe"; else ln -s mineru-kit "$out/$name"; fi
done
cp -r LICENSE.md README.md THIRD_PARTY.md licenses "$out"
tools/fetch_libs.sh ${cards[@]+"${cards[@]}"} "$out"
if [[ -n ${TARGET:-} ]]; then
  newest=$(find "$out" -type f \( -name 'mineru-kit' -o -name 'llama-server' -o -name '*.so*' \) -exec objdump -T {} + | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1)
  [[ $(printf '%s\n' "$newest" "GLIBC_${TARGET#*gnu.}" | sort -V | tail -1) == "GLIBC_${TARGET#*gnu.}" ]] || { echo "needs $newest"; exit 1; }
fi

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
if [[ -n $exe ]]; then
  folder=$(cygpath -w "$home")
  environment=(USERPROFILE="$folder" LOCALAPPDATA="$folder" APPDATA="$folder" TEMP="$folder" TMP="$folder" SYSTEMROOT="$SYSTEMROOT" PATH=/c/Windows/System32)
else
  environment=(HOME="$home" PATH=/usr/bin)
fi
clean() { env -i "${environment[@]}" "$@" > "$home/log" 2>&1 || { cat "$home/log"; exit 1; }; }
clean "$out/mineru-kit$exe" hardware detect
clean "$out/mineru$exe" --version
clean "$out/mineru-kit$exe" parse tools/sample.pdf --tier flash -o "$home/sample.md"
grep -q 'A page to try' "$home/sample.md" || { echo "the text is not there"; exit 1; }
clean "$out/llama/bin/llama-server$exe" --version
tools/reports.sh "$home" || { echo "ONNX Runtime keeps reports"; exit 1; }
echo "PASS: $(du -sh "$out" | cut -f1) in $out"
