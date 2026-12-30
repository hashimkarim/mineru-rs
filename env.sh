# Source this before any work on the shared machine that the port is made on, and
# before the scripts in parity: it keeps builds, downloads and temporary files on
# the hard disk instead of the system disk.
export MINERU_RS_DATA="${MINERU_RS_DATA:-/mnt/mir-project/cache/mineru-rs}"
export CARGO_HOME="$MINERU_RS_DATA/cargo-home"
export CARGO_TARGET_DIR="$MINERU_RS_DATA/target"
export CARGO_BUILD_JOBS=10
export UV_CACHE_DIR="$MINERU_RS_DATA/uv"
export UV_PYTHON_INSTALL_DIR="$MINERU_RS_DATA/uv-python"
export HF_HOME="$MINERU_RS_DATA/hf"
export MODELSCOPE_CACHE="$MINERU_RS_DATA/modelscope"
export XDG_CACHE_HOME="$MINERU_RS_DATA/xdg"
export TMPDIR="$MINERU_RS_DATA/tmp"
export PATH="$MINERU_RS_DATA/tools/bin:/mnt/mir-project/cache/marker-rs/tools/bin:$HOME/.cargo/bin:$PATH"
# The Python reference: its home, no usage data, no check for updates.
export MINERU_HOME="$MINERU_RS_DATA/mineru-home"
export MINERU_TELEMETRY_DISABLED=1
export HF_HUB_DISABLE_TELEMETRY=1
export DO_NOT_TRACK=1
# ONNX Runtime reports to Microsoft while it loads unless this is set before.
export ORT_DISABLE_TELEMETRY=1
# The port uses the same builds of PDFium and ONNX Runtime as the reference.
export PDFIUM_LIB="${PDFIUM_LIB:-$MINERU_RS_DATA/envs/mineru/lib/python3.12/site-packages/pypdfium2_raw/libpdfium.so}"
export ORT_DYLIB_PATH="${ORT_DYLIB_PATH:-$MINERU_RS_DATA/envs/mineru/lib/python3.12/site-packages/onnxruntime/capi/libonnxruntime.so.1.32.0}"
export MINERU_WEBGPU_LIBRARY="${MINERU_WEBGPU_LIBRARY:-$MINERU_RS_DATA/envs/mineru/lib/python3.12/site-packages/onnxruntime_ep_webgpu/libonnxruntime_providers_webgpu.so}"
export MINERU_UPDATE_CHECK_ENABLED=false
# PaddleOCR 3.8.0 in an environment of its own, the reference of one tier.
export MINERU_RS_PADDLE="${MINERU_RS_PADDLE:-/mnt/mir-project/cache/paddlevl}"
# Test documents, shared with marker-rs and read-only.
export MINERU_RS_CORPORA="${MINERU_RS_CORPORA:-/mnt/mir-project/cache/marker-rs/bench}"
# The scorer of the olmOCR-Bench with its browser, also of marker-rs.
export MINERU_RS_SCORER="${MINERU_RS_SCORER:-/mnt/mir-project/cache/marker-rs}"
# No core dumps: systemd stores them on the system disk.
ulimit -S -c 0
# The same build of llama.cpp as the reference.
export MINERU_LLAMA_SERVER="${MINERU_LLAMA_SERVER:-$MINERU_RS_DATA/envs/mineru/lib/python3.12/site-packages/mineru_llama_cpp/bin/llama-server}"
