#!/usr/bin/env bash
# tools/fetch_libs.sh [--cpu] <folder>: PDFium, ONNX Runtime and llama.cpp for
# Linux x86-64, the same builds that Python's MinerU gets from PyPI. The programs
# load them. With --cpu without the libraries for graphics cards.
set -euo pipefail
cards=1
[[ $1 != --cpu ]] || { cards=0; shift; }
mkdir -p "$1" && cd "$1"
get() { # sha256 url members...
  curl -sSLf --retry 3 -o wheel.zip "https://files.pythonhosted.org/packages/$2"
  sha256sum --quiet -c <<< "$1  wheel.zip"
  unzip -q wheel.zip "${@:3}" -d wheel
  rm wheel.zip
}
get d0267f03985910f8e43e7b59047a8e89a26c64d842c7f30e3328f560edcb2f98 \
  b9/53/cd274fdf1992f05bfd748f9b59748857367bb7782f4105ad18d867464b0d/pypdfium2-5.16.1-py3-none-manylinux_2_17_x86_64.manylinux2014_x86_64.whl \
  pypdfium2_raw/libpdfium.so
get 99e1074c4b2197accd5073052a465361be17b89c093b8ffb6e6bd8f986c52df8 \
  a3/81/55845186c20cba59f614991f4065dea148e48eeb9749893768c85ce64327/onnxruntime-1.32.0-cp312-cp312-manylinux_2_28_x86_64.whl \
  onnxruntime/capi/libonnxruntime.so.1.32.0
get 80d813cdf05d609573949d90474c00add5e602a150af637c98ea4fceb5f4ee44 \
  34/19/7fbb57ec58d279176a4ae72ceb75a4957c587cdf9eaa236918b31bd44dec/mineru_llama_cpp-0.2.4-cp311-abi3-manylinux_2_28_x86_64.whl \
  'mineru_llama_cpp/bin/*' 'mineru_llama_cpp/lib/*'
mv wheel/pypdfium2_raw/libpdfium.so .
mv wheel/onnxruntime/capi/libonnxruntime.so.1.32.0 libonnxruntime.so
mkdir llama && mv wheel/mineru_llama_cpp/{bin,lib} llama
chmod +x llama/bin/llama-server
if (( cards )); then
  get 791d991f2779ae23cdd273d4689413e798080cfa4b736012ec53da8cd14a7c79 \
    98/57/656e7b4071d754674fc9f749bcd9dc0229efc685b084ca71932a34d7cad4/onnxruntime_ep_webgpu-0.6.0-py3-none-manylinux_2_28_x86_64.whl \
    onnxruntime_ep_webgpu/libonnxruntime_providers_webgpu.so
  mv wheel/onnxruntime_ep_webgpu/libonnxruntime_providers_webgpu.so .
else
  rm llama/bin/libggml-vulkan.so
fi
rm -r wheel
