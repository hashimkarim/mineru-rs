"""parity/texts.py [<mineru-kit of the port>]: what `mineru-kit` of Python and
of the port tell a user, in English and Chinese. All of it has to be equal but
for how lines are broken and the frames around errors of usage. Help texts are
not compared, as the port has them without frames."""

import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

DATA = os.environ["MINERU_RS_DATA"]
PYTHON = DATA + "/envs/mineru/bin/mineru-kit"
PORT = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else DATA + "/target/release/mineru-kit"
FOLDER = DATA + "/tmp/texts"
B = os.environ["MINERU_RS_CORPORA"]
GOOD, OTHER = B + "/sub10/12.pdf", B + "/office-sample"
os.makedirs(FOLDER + "/empty", exist_ok=True)
os.makedirs(FOLDER + "/mixed", exist_ok=True)
for name in ("bad.pdf", "a.xyz", "mixed/bad.pdf"):
    with open(f"{FOLDER}/{name}", "w") as file:
        file.write("hello")
if not os.path.exists(FOLDER + "/mixed/good.pdf"):
    os.symlink(GOOD, FOLDER + "/mixed/good.pdf")
    os.symlink(GOOD, FOLDER + "/same.pdf")
FLASH = ["--tier", "flash"]
CASES = [
    ["models", "show"], ["models", "show", "--small-backend", "onnx", "--vlm-engine", "llama-cpp"], ["models", "verify"],
    ["models", "verify", "--tier", "basic"], ["models", "download"], ["models", "download", "x", "--tier", "basic"],
    ["models", "download", "--tier", "basic", "--source", "x"], ["models", "download", "--tier", "basic", "-v"],
    ["parse", GOOD, "-o", "OUT/a.md", *FLASH], ["parse", GOOD, "-o", "OUT/v.md", *FLASH, "-v"],
    ["parse", FOLDER + "/mixed", "-o", "OUT/mixed", *FLASH, "-v"], ["parse", FOLDER + "/mixed", "-o", GOOD, *FLASH],
    ["parse", FOLDER + "/empty", "-o", "OUT/empty", *FLASH], ["parse", GOOD, FOLDER + "/a.xyz", "-o", "OUT/two", *FLASH],
    ["parse", GOOD, FOLDER + "/mixed/good.pdf", GOOD, "-o", "OUT/same", *FLASH], ["parse", FOLDER + "/same.pdf", "-o", FOLDER + "/same.pdf", *FLASH],
    ["parse", FOLDER + "/a.xyz", "-o", "OUT/x.md", *FLASH], ["parse", GOOD, "-o", "OUT/m.md", *FLASH, "--ocr-mode", "x"],
    ["parse", GOOD, "-o", "OUT/f.md", *FLASH, "-f", "x"], ["parse", GOOD, "-o", "OUT/r.md", "--remote", "--remote-url", "http://127.0.0.1:1"],
    ["router", "--worker-tier", "x"], ["vlm-server", "--engine", "x"], ["version"],
]
# The port has no Python to name.
KNOWN = {("version",)}


def run(side, words, language):
    folder = f"{FOLDER}/{side}"
    os.makedirs(folder, exist_ok=True)
    env = os.environ | {"MINERU_MODEL_ONNX_DEVICE": "cpu", "MINERU_LANG": language, "COLUMNS": "400", "NO_COLOR": "1"}
    words = [word.replace("OUT", folder) for word in words]
    done = subprocess.run([PYTHON if side == "python" else PORT, *words], capture_output=True, text=True, env=env, timeout=100)
    text_of = lambda text: re.sub(r"[^\r\n]*\d+%\|.*?\]", " ", text)  # bars that show progress
    clean = lambda text: re.sub(r"\s+", " ", re.sub("[│╭╮╰╯─]", " ", text_of(text))).replace(folder, "OUT").strip()
    # The log of Python's parts goes to stderr too.
    says = "\n".join(line for line in done.stderr.splitlines() if not re.match(r"\d{4}-\d\d-\d\d ", line))
    return clean(done.stdout), clean(says)


def main():
    good = 0
    cases = [(words, language) for words in CASES for language in ("en", "zh")]
    with ThreadPoolExecutor(3) as pool:
        runs = [[pool.submit(run, side, *case) for side in ("python", "port")] for case in cases]
        for (words, language), (python, port) in zip(cases, runs):
            python, port = python.result(), port.result()
            is_equal = python == port
            is_known = tuple(words) in KNOWN and python[0].startswith(port[0])
            good += is_equal or is_known
            if not is_equal:
                print("known" if is_known else "DIFFERENT", language, *words, sep=" ")
                for a, b in zip(python, port):
                    if a != b:
                        print("   ", a[-400:], "\n   ", b[-400:])
    print(f"{good} of {len(cases)} equal")
    print("PASS" if good == len(cases) else "FAIL")
    sys.exit(good != len(cases))


if __name__ == "__main__":
    main()
