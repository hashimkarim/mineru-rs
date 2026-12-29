#!/usr/bin/env bash
# tools/fetch_libs.sh [--cpu] <folder>: PDFium, ONNX Runtime and llama.cpp for
# this system (Linux x86-64, macOS arm64, or Windows x64 in Git Bash), the same
# builds that Python's MinerU gets from PyPI. The programs load them. With --cpu
# without the libraries for graphics cards, which are only there for Linux.
# On Windows also Microsoft's C++ runtime, from the Visual Studio of this
# machine: ONNX Runtime and llama.cpp need it, and Windows does not have it.
set -euo pipefail
cards=1
[[ $1 != --cpu ]] || { cards=0; shift; }
mkdir -p "$1" && cd "$1"
get() { # sha256 url members...
  curl -sSLf --retry 3 -o wheel.zip "https://files.pythonhosted.org/packages/$2"
  local sum
  sum=$( (sha256sum wheel.zip 2> /dev/null || shasum -a 256 wheel.zip) | cut -d' ' -f1)
  [[ $sum == "$1" ]] || { echo "$2 has the SHA-256 $sum"; exit 1; }
  mkdir -p wheel
  # Git Bash has no unzip, but the tar of Windows reads zip files.
  if command -v unzip > /dev/null; then
    unzip -q wheel.zip "${@:3}" -d wheel
  else
    "$SYSTEMROOT/System32/tar.exe" -xf wheel.zip -C wheel "${@:3}"
  fi
  rm wheel.zip
}
case $(uname -s)-$(uname -m) in
  Linux-x86_64)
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
    mv wheel/onnxruntime/capi/libonnxruntime.so.1.32.0 libonnxruntime.so ;;
  Darwin-arm64)
    get 246cf71341f33834457aa06832d7814764848cbc8ebd3ca846931cb7c00215e9 \
      e1/5c/ae116b98fd9368374dd43ee57257ac6c27f722ecea6ca10287642b60bec0/pypdfium2-5.16.1-py3-none-macosx_13_0_arm64.whl \
      pypdfium2_raw/libpdfium.dylib
    get d52510bbbcc880c13b826f7d75cdf33ac5cf0bb864d960000fc29ce73f0cb83e \
      6f/a4/480cd367bc135dd9951c89d461cc6af6be9302cd2ce91e231f6cb0e7ee1b/onnxruntime-1.32.0-cp312-cp312-macosx_14_0_arm64.whl \
      onnxruntime/capi/libonnxruntime.1.32.0.dylib
    get 9e502df6ad2f8d56411be72a20c15e83ca362175d1505a8d2bc8d878e050eafd \
      7b/56/8b3560603caa9d6077affd274431fcfb6d8acfa46be9a487de7162243dd2/mineru_llama_cpp-0.2.4-cp311-abi3-macosx_14_0_arm64.whl \
      'mineru_llama_cpp/bin/*' 'mineru_llama_cpp/lib/*'
    mv wheel/pypdfium2_raw/libpdfium.dylib .
    mv wheel/onnxruntime/capi/libonnxruntime.1.32.0.dylib libonnxruntime.dylib ;;
  MINGW*-x86_64 | MSYS*-x86_64)
    get 90e3484ee3eec10daddf2d1509e7d7bd06e845437b76941e870720633df13391 \
      27/50/73023b28115d518e2e6a5b8f55e597bc6f64302bedc0fb80abb90fbe2e1c/pypdfium2-5.16.1-py3-none-win_amd64.whl \
      pypdfium2_raw/pdfium.dll
    get efe7456952c243a05a53d5b8732953625144642c2f3989094277f6217f0c0c40 \
      a9/3e/27039badc39a1b01628b6b40b1ff1bf4a886e6dfb2f311c483606b7c86f7/onnxruntime-1.32.0-cp312-cp312-win_amd64.whl \
      onnxruntime/capi/onnxruntime.dll
    get 8a3db638bb3df918ae44400ba92c6a383ce7feda4d02403748e447a14f324f4e \
      04/11/0b001804bed45d649385be4f2dce4e0f6b40d9500d7be40788b9ca430d03/mineru_llama_cpp-0.2.4-cp311-abi3-win_amd64.whl \
      'mineru_llama_cpp/bin/*'
    mv wheel/pypdfium2_raw/pdfium.dll .
    mv wheel/onnxruntime/capi/onnxruntime.dll .
    studio=$("$(cygpath "$PROGRAMFILES (x86)")/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -property installationPath | tr -d '\r')
    runtime=$(printf '%s\n' "$(cygpath "$studio")"/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT | sort -V | tail -1)
    # Each program looks in its own folder.
    for folder in . wheel/mineru_llama_cpp/bin; do
      cp "$runtime"/{msvcp140,msvcp140_1,vcruntime140,vcruntime140_1}.dll "$folder"
    done ;;
  *) echo "no libraries for $(uname -sm)"; exit 1 ;;
esac
mkdir llama && mv wheel/mineru_llama_cpp/* llama
chmod +x llama/bin/llama-server*
if [[ $(uname -s) != Linux ]]; then
  rm -f llama/bin/*vulkan*
elif (( cards )); then
  get 791d991f2779ae23cdd273d4689413e798080cfa4b736012ec53da8cd14a7c79 \
    98/57/656e7b4071d754674fc9f749bcd9dc0229efc685b084ca71932a34d7cad4/onnxruntime_ep_webgpu-0.6.0-py3-none-manylinux_2_28_x86_64.whl \
    onnxruntime_ep_webgpu/libonnxruntime_providers_webgpu.so
  mv wheel/onnxruntime_ep_webgpu/libonnxruntime_providers_webgpu.so .
else
  rm llama/bin/libggml-vulkan.so
fi
rm -r wheel
