"""parity/options.py [<mineru-kit of the port>]

Converts files with `mineru-kit parse` of Python and of the port, on the
processor, with the options, variables and settings that change results, and
compares the middle JSON or Markdown. Each case also has to differ from the
same without them in at least one file, so that no case tests nothing; those
that only change the memory or the speed say so.
"""

import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pypdfium2
from PIL import Image

DATA = Path(os.environ["MINERU_RS_DATA"])
CORPORA = Path(os.environ["MINERU_RS_CORPORA"])
ROOT = DATA / "tmp/options"
PYTHON = DATA / "envs/mineru/bin/mineru-kit"
SMALL = [str(path) for path in sorted((CORPORA / "sub10").glob("*.pdf"))[:4]]
SCANS = [str(path) for path in sorted((CORPORA / "olmocr/pdfs/old_scans").glob("*.pdf"))[:2]] or SMALL[:1]
TINY = [str(CORPORA / "olmocr/pdfs/long_tiny_text" / name) for name in ("11_pg146_pg1.pdf", "11_pg36_pg1.pdf")]
DOUBTFUL = [str(CORPORA / "olmocr/pdfs/arxiv_math" / name) for name in ("2503.06329_pg24.pdf", "2503.07022_pg75.pdf", "2503.08169_pg16.pdf")]
PAPER = [str(CORPORA / "docs-small/resnet-1512.03385v1.pdf")]


TURNED = [str(ROOT / "turned" / name) for name in ("some.pdf", "much.pdf", "side.pdf")]


def turn():
    """Scans that lie askew."""
    (ROOT / "turned").mkdir(parents=True)
    for path, angle in zip(TURNED, (3, -9, 90)):
        with pypdfium2.PdfDocument(SCANS[0]) as file:
            page = file[0].render(scale=2).to_pil().convert("RGB")
        page.rotate(angle, expand=True, fillcolor="white", resample=Image.Resampling.BICUBIC).save(path, resolution=144)


def case(name, files, tier="basic", args=(), env=None, config="", form="middle_json", same=False):
    return {"name": name, "files": files, "tier": tier, "args": list(args), "env": env or {}, "config": config,
            "form": form, "same": same}


CASES = [
    case("dpi 100", SMALL, env={"MINERU_PDF_RENDER_DPI": "100"}),
    case("dpi 300", SMALL[:2], env={"MINERU_PDF_RENDER_DPI": "300"}),
    case("dpi wrong", SMALL[:1], env={"MINERU_PDF_RENDER_DPI": "x"}, same=True),
    case("dpi of docvortex", SMALL[:2], env={"DOCVORTEX_PDF_RENDER_DPI": "150"}),
    case("not larger", TINY, env={"MINERU_PDF_AUTO_UPSCALE": "off"}),
    case("not larger, docvortex", TINY[:1], env={"DOCVORTEX_PDF_AUTO_UPSCALE": "0"}),
    case("larger after all", TINY[:1], env={"DOCVORTEX_PDF_AUTO_UPSCALE": "0", "MINERU_PDF_AUTO_UPSCALE": "1"}, same=True),
    case("window of 1", PAPER, env={"MINERU_PROCESSING_WINDOW_SIZE": "1"}, args=["-p", "1-3"], same=True),
    case("window of 0", PAPER, env={"MINERU_PROCESSING_WINDOW_SIZE": "0"}, args=["-p", "1-2"], same=True),
    case("read all as pictures", SMALL[:3], args=["--ocr-mode", "ocr"]),
    case("read text only", SCANS, args=["--ocr-mode", "txt"]),
    case("flash, as pictures", SMALL[:3], tier="flash", args=["--ocr-mode", "ocr"]),
    case("flash, text only", SCANS, tier="flash", args=["--ocr-mode", "txt"]),
    case("last pages", PAPER, tier="flash", args=["-p", "r2-r1"]),
    case("some pages", PAPER, tier="flash", args=["-p", "2,1,4-5"]),
    case("trusts all", DOUBTFUL, tier="flash", config="flash: {layout_confidence_threshold: 0}"),
    case("trusts little", DOUBTFUL + SMALL, tier="flash", config="flash: {layout_confidence_threshold: 1}", same=True),
    case("turned pages", TURNED, same=True),
    case("turned pages stay", TURNED, config="model: {page_rectification: false}"),
    case("other marks", PAPER, args=["-p", "1-3"], form="markdown",
         config="render: {latex_delimiters: {inline: {left: '<<', right: '>>'}, display: {left: '[[', right: ']]'}}}"),
]


def convert(program, side, one, plain=False):
    root = ROOT / one["name"].replace(" ", "-") / (side + "-plain" * plain)
    (root / "home").mkdir(parents=True)
    (root / "home/models").symlink_to(Path(os.environ["MINERU_HOME"], "models"))
    if one["config"] and not plain:
        (root / "home/config.yaml").write_text(one["config"])
    env = os.environ | {"MINERU_HOME": str(root / "home"), "MINERU_MODEL_ONNX_DEVICE": "cpu"} | ({} if plain else one["env"])
    pages = one["args"] if one["args"][:1] == ["-p"] and one["env"] or one["config"] else []
    args = (pages if plain else one["args"]) + ["--tier", one["tier"], "-f", one["form"], "-o", root / "out"]
    # a folder is made for several files only
    (root / "in").mkdir()
    for path in one["files"]:
        (root / "in" / Path(path).name).symlink_to(path)
    done = subprocess.run(["nice", program, "parse", root / "in", *args], env=env, capture_output=True, text=True)
    out = {str(p.relative_to(root / "out")): p.read_text() for p in sorted((root / "out").rglob("*")) if p.is_file()}
    if one["form"] == "middle_json":
        out = {name: json.loads(text) for name, text in out.items()}
    return done.returncode, out, done.stderr


def differences(a, b, at=""):
    if type(a) is not type(b):
        yield at, a, b
    elif isinstance(a, dict):
        for key in dict.fromkeys([*a, *b]):
            yield from differences(a.get(key), b.get(key), f"{at}.{key}")
    elif isinstance(a, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from differences(x, y, f"{at}[{i}]")
    elif a != b:
        yield at, a, b


def main():
    port = Path(sys.argv[1] if len(sys.argv) > 1 else DATA / "target/release/mineru-kit").resolve()
    shutil.rmtree(ROOT, ignore_errors=True)
    turn()

    def run(one):
        return convert(PYTHON, "python", one), convert(port, "port", one), convert(port, "port", one, plain=True)

    good = 0
    with ThreadPoolExecutor(3) as pool:
        for one, (a, b, plain) in zip(CASES, pool.map(run, CASES)):
            found = list(differences(a[:2], b[:2]))
            changes = b[1] != plain[1]
            is_good = not found and a[0] == 0 and len(a[1]) == len(one["files"]) and (changes or one["same"])
            good += is_good
            note = "" if changes else ", as without it"
            print(f"{'equal' if not found else 'DIFFERENT'} {one['name']}: {len(b[1])} files, status {b[0]}{note}", flush=True)
            for at, x, y in found[:3]:
                print(f"    {at}: {str(x)[:200]!r} / {str(y)[:200]!r}")
            if not is_good and not found:
                print("    ", (a[2] or b[2])[-300:])
    print(f"{good} of {len(CASES)} good")
    print("PASS" if good == len(CASES) else "FAIL")
    sys.exit(good != len(CASES))


if __name__ == "__main__":
    main()
