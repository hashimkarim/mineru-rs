#!/usr/bin/env bash
# tools/reports.sh <home>: fails if ONNX Runtime has kept anything to report in
# a home folder or, on Windows, in the registry of the user.
set -euo pipefail
found=$(find "$1" -ipath '*microsoft*onnxruntime*')
if command -v reg.exe > /dev/null; then
  found+=$(MSYS2_ARG_CONV_EXCL='*' reg.exe query 'HKCU\SOFTWARE\Microsoft\DeveloperTools\.onnxruntime' 2> /dev/null || true)
fi
[[ -z $found ]] || { echo "$found"; exit 1; }
