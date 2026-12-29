#!/usr/bin/env bash
# tools/check_package.sh <archive> <files> <out> [<tier>…]: unpacks a package into
# a folder whose name has spaces and letters of several scripts, and uses its
# programs as a user without Rust, Python or any setup would: one file, a folder,
# the parse server, and the library with its search. The outputs stay in <out>, to
# compare them with another system's (parity/systems.py). The tiers are `flash` and
# `basic` if none is given. With `standard`, only one page and llama-server.
set -euo pipefail
absolute() { [[ $1 == /* ]] && echo "$1" || echo "$PWD/$1"; }
tools=$(cd "$(dirname "$0")" && pwd)
archive=$(absolute "$1") files=$(absolute "$2") out=$(absolute "$3")
tiers=("${@:4}")
[[ -n ${tiers[*]-} ]] || tiers=(flash basic)
mkdir -p "$out"
out=$(cd "$out" && pwd)
# Not the temporary folder of macOS: the library's socket needs a short path.
work=$(mktemp -d /tmp/check.XXXXXX)
trap 'cd /; rm -rf "$work"' EXIT
odd="$work/Über uns, 日本語 Ж"
mkdir -p "$odd/temporary" "$odd/input"
cd "$odd"
exe=
clean=(env -i HOME="$odd" TMPDIR="$odd/temporary" PATH=/none)
if [[ $archive == *.zip ]]; then
  exe=.exe
  folder=$(cygpath -w "$odd")
  clean=(env -i USERPROFILE="$folder" LOCALAPPDATA="$folder" APPDATA="$folder" TEMP="$folder\\temporary"
    TMP="$folder\\temporary" SYSTEMROOT="$SYSTEMROOT" PATH=/c/Windows/System32)
  /c/Windows/System32/tar.exe -xf "$(cygpath -w "$archive")"
else
  tar xzf "$archive"
fi
# The variables that the caller wants to pass on.
for name in MINERU_LLAMA_CPP_BACKEND; do [[ -z ${!name:-} ]] || clean+=("$name=${!name}"); done
run() { local name=$1; shift; "${clean[@]}" "./mineru-rs/$name$exe" "$@"; }
fail() { echo "FAIL: $*"; exit 1; }
part() { echo "== $* ($SECONDS s)"; }
file="input/Prüfung für 文書.pdf"
cp "$tools/sample.pdf" "$file"
left() {
  part "what is left"
  "$tools/reports.sh" "$odd" || fail "ONNX Runtime keeps reports"
  [[ -z $(ls temporary) ]] || { ls -R temporary; fail "temporary files are left"; }
  ls -A
  echo "PASS ($SECONDS s)"
}

run mineru-kit hardware detect
if [[ ${tiers[*]} == standard ]]; then
  part "one page with the large model"
  run mineru-kit parse "$file" --tier standard -o "$out/standard.md" 2> log.txt || { tail -50 log.txt; fail "standard"; }
  cat log.txt "$out/standard.md"
  grep -q 'A page to try' "$out/standard.md" || fail "the text is not there"
  left
  exit
fi

part "one file"
run mineru-kit parse "$file" --tier flash -o "Ausgabe Ω/Seite ☂.md"
grep -q 'A page to try' "Ausgabe Ω/Seite ☂.md" || fail "the text is not there"
if run mineru-kit parse "gibt es nicht Ж.pdf" --tier flash -o x.md 2> log.txt; then fail "a missing file"; fi
cat log.txt
grep -q 'gibt es nicht Ж.pdf' log.txt || fail "the message is not in UTF-8"

for tier in "${tiers[@]}"; do
  part "a folder with $tier"
  rm -r input
  cp -r "$files" input
  count=$(ls input | wc -l | tr -d ' ')
  # The zip files hold Markdown, middle JSON, structured content and pictures.
  for format in markdown zip; do
    [[ $format != markdown || $tier == flash ]] || continue
    run mineru-kit parse input --tier "$tier" --format $format -o "$out/$tier/$format" 2> log.txt > stdout.txt || { cat stdout.txt log.txt; fail "$tier $format"; }
    cat stdout.txt
    grep -q "succeeded=$count, skipped=0, failed=0" stdout.txt || { cat log.txt; fail "not all files were converted"; }
  done
done

part "the parse server"
port=8765 best=${tiers[${#tiers[@]} - 1]}
"${clean[@]}" "./mineru-rs/mineru-kit$exe" api-server --port $port --tier "$best" > server.txt 2>&1 &
server=$!
at=http://127.0.0.1:$port/v1
ask() { curl -sS --fail-with-body "$@" || { cat server.txt; fail "the server says no"; }; }
value() { grep -oE "\"$1\": *\"[^\"]*\"" | head -1 | cut -d'"' -f4; }
for _ in $(seq 100); do ! curl -sf $at/health > /dev/null || break; sleep 0.2; done
ask $at/health
for tier in "${tiers[@]}"; do
  # From its input, as Git Bash would change the letters of an argument.
  made=$(ask -H 'Content-Type: application/json' -d @- $at/tasks <<< "{\"files\": [{\"file_name\": \"Ä 文.pdf\", \"bytes\": $(wc -c < "$tools/sample.pdf")}], \"tier\": \"$tier\", \"output_formats\": [\"default\"]}")
  task=$(value task_id <<< "$made") id=$(value file_id <<< "$made")
  ask -T "$tools/sample.pdf" "$at/tasks/$task/uploads/$id" > /dev/null
  for _ in $(seq 600); do
    state=$(ask "$at/tasks/$task" | value status)
    ! [[ $state =~ ^(completed|partial|failed|canceled)$ ]] || break
    sleep 0.2
  done
  ask -o answer.bin "$at/files/$id/content"
  echo "$tier: $state, $(wc -c < answer.bin) bytes"
  [[ $state == completed ]] || { ask "$at/tasks/$task"; cat server.txt; fail "the server did not convert"; }
done
if [[ -n $exe ]]; then
  kill -QUIT $server # which is Ctrl-Break; Git Bash has Ctrl-C ignored here
else
  kill -INT $server
fi
for _ in $(seq 100); do kill -0 $server 2> /dev/null || break; sleep 0.2; done
if kill -0 $server 2> /dev/null; then cat server.txt; kill -9 $server; fail "the server does not end"; fi
wait $server || true

part "the library"
library() { run mineru "$@" > log.txt 2>&1 || { cat log.txt; tail -50 .mineru/logs/* 2> /dev/null; fail "mineru $*"; }; cat log.txt; }
mkdir -p input
cp "$tools/sample.pdf" "$file"
library server start
library parse "$file" --tier flash
grep -q 'A page to try' log.txt || fail "the text is not there"
library search "page to try"
grep -q '文書' log.txt || fail "the search does not find the file"
if [[ $best != flash ]]; then
  # With the parse server that the library starts. It wants all models of the
  # tier, also those that no file has needed so far.
  run mineru-kit models download --tier "$best" > log.txt 2>&1 || { cat log.txt; fail "models download"; }
  library config set parse_server.local.managed_tier "$best"
  library config set parse_server.local.mode managed
  for _ in $(seq 60); do
    ! run mineru parse "$file" --tier "$best" --wait 300 > log.txt 2>&1 || break
    grep -q 'not ready' log.txt || break
    sleep 2
  done
  cat log.txt
  grep -q 'A page to try' log.txt || fail "the parse server of the library"
fi
library server status
library server stop
left
