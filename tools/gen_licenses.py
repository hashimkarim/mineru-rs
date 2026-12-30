"""tools/gen_licenses.py [<site-packages> <Python LICENSE.txt>]

Collects the licence texts that THIRD_PARTY.md refers to in licenses/: those of
the Python packages that the port follows, and those of the Rust crates in
Cargo.lock, whatever system they are for. Without arguments only the latter.
jieba's package has no licence text; that file is from its repository. That of
paddlex 3.8.0 is from its package, which is not in MinerU's environment.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
OUT = ROOT / "licenses"
PACKAGES = """beautifulsoup4 docvortex fonttools mammoth metafile_render mineru mineru_magika numpy openpyxl pillow
onnxruntime_ep_webgpu pyclipper pypdf pypdfium2 reportlab ziafont ziamath python_docx rich starlette fastapi_offline watchfiles json_repair""".split()
FILE = re.compile(r"(licen[cs]e|copying|notice|copyright|unlicense|patents)", re.I)


def texts(folder, files):
    return "\n\n".join(f"---- {f.relative_to(folder)}\n\n{f.read_text(errors='replace').strip()}" for f in files)


def packages(site):
    for name in PACKAGES:
        info = next(site.glob(f"{name}-*.dist-info"), None)
        if info is None:
            sys.exit(f"{name} is not in {site}")
        files = sorted(f for f in info.rglob("*") if f.is_file() and (FILE.search(f.name) or f.parent.name == "LICENSES"))
        files = [f for f in files if "BUILD_LICENSES" not in f.parts]
        (OUT / f"{info.name.removesuffix('.dist-info')}.txt").write_text(texts(info, files) + "\n")


def pdfium(site):
    """Those of the library itself, but for parts that are not in the builds in use."""
    folder = next(site.glob("pypdfium2-*.dist-info")) / "licenses/BUILD_LICENSES"
    others = {"v8_xfa", "android", "pbin_musl", "cibw_musl"}
    build = json.loads((site / "pypdfium2_raw/version.json").read_text())["build"]
    files = sorted(f for f in folder.rglob("*") if f.is_file() and f.parent.name not in others)
    (OUT / f"pdfium-{build}.txt").write_text(texts(folder, files) + "\n")


def crates():
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=ROOT, capture_output=True, text=True, check=True).stdout
    found = {}
    data = json.loads(out)
    used = {node["id"] for node in data["resolve"]["nodes"]}
    names = []
    for package in data["packages"]:
        if package["source"] is None or package["id"] not in used:
            continue
        folder = Path(package["manifest_path"]).parent
        # Those of the libraries that a crate brings are next to their source.
        files = sorted(f for f in folder.rglob("*") if f.is_file() and FILE.match(f.name) and f.suffix in ("", ".txt", ".md", ".rst"))
        label = f"{package['name']} {package['version']} ({package['license']})"
        names.append(label if files else f"{label}: no licence file in the package")
        for file in files:
            found.setdefault(file.read_text(errors="replace").strip(), []).append(label)
    parts = ["Rust crates in the programs:\n\n" + "\n".join(sorted(names))]
    for text, users in sorted(found.items(), key=lambda t: t[1]):
        parts.append("=" * 80 + "\n" + "\n".join(sorted(set(users))) + "\n\n" + text)
    (OUT / "rust-crates.txt").write_text("\n\n".join(parts) + "\n")


OUT.mkdir(exist_ok=True)
if sys.argv[1:]:
    site = Path(sys.argv[1])
    packages(site)
    pdfium(site)
    lynx = site / "mineru/model/table/rec/lynxtsr"
    (OUT / "lynxtsr.txt").write_text(texts(lynx, [lynx / "LICENSE", lynx / "NOTICE"]) + "\n")
    onnx = site / "onnxruntime"
    (OUT / "onnxruntime-1.32.0.txt").write_text(texts(onnx, [onnx / "LICENSE", onnx / "ThirdPartyNotices.txt"]) + "\n")
    (OUT / "cpython-3.12.txt").write_text(Path(sys.argv[2]).read_text())
crates()
