"""parity/exit_codes.py [<mineru-kit of the port>]: how `mineru-kit` of Python and of the port ends when
it is called in right and wrong ways."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

DATA = os.environ["MINERU_RS_DATA"]
PYTHON = DATA + "/envs/mineru/bin/mineru-kit"
PORT = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else DATA + "/target/release/mineru-kit"
FOLDER = DATA + "/tmp/exit-codes"
os.makedirs(FOLDER, exist_ok=True)
GOOD = os.environ["MINERU_RS_CORPORA"] + "/sub10/12.pdf"
BAD, UNKNOWN = FOLDER + "/bad.pdf", FOLDER + "/a.xyz"
for path in (BAD, UNKNOWN):
    with open(path, "w") as file:
        file.write("hello")
PARSE = ["parse", GOOD, "-o", FOLDER + "/out.md", "--tier", "flash"]
NOWHERE = "http://127.0.0.1:1"
# a server that starts would not end, so all of these are wrong or help
CASES = [
    [], ["nope"], ["--nope"], ["--help"], ["--version"], ["version"], ["version", "x"], ["version", "--nope"],
    ["parse"], ["parse", GOOD], ["parse", GOOD, "-o"], ["parse", "/nowhere.pdf", *PARSE[2:]], ["parse", "--help"],
    ["parse", BAD, *PARSE[2:]], ["parse", UNKNOWN, *PARSE[2:]], PARSE, [*PARSE, "--nope"], [*PARSE, "--tier", "x"],
    [*PARSE, "-f", "x"], [*PARSE, "--ocr-mode", "x"], [*PARSE, "-p", "x"], [*PARSE, "-p", "99"],
    [*PARSE, "--remote", "--remote-url", NOWHERE], [*PARSE, "--remote-url", NOWHERE],
    ["models"], ["models", "--help"], ["models", "x"], ["models", "show"], ["models", "show", "x"], ["models", "download"],
    ["models", "download", "--tier", "x"], ["models", "verify", "--tier", "x"], ["models", "verify", "x"],
    ["hardware"], ["hardware", "x"], ["hardware", "detect", "x"], ["hardware", "info", "--nope"],
    ["router", "--help"], ["router", "--nope"], ["router", "--port", "x"], ["router", "--tier", "x"], ["router", "--worker-tier", "x"],
    ["router", "--local-gpus", ","], ["router", "x"],
    ["api-server", "--nope"], ["api-server", "--port", "x"], ["api-server", "--tier", "x"], ["api-server", "--log-level", "x"], ["api-server", "x"],
    ["file-parse-server", "--nope"], ["file-parse-server", "--port", "x"], ["file-parse-server"], ["file-parse-server", "--api-url", "x"],
    ["vlm-server", "--engine", "x"], ["vlm-server", "--engine"], ["vlm-server", "--help"],
]
# uvicorn ends with 3 if a server cannot start; the port has read the option before
KNOWN = {("router", "--local-gpus", ","): (3, 1)}


def run(program, words):
    env = os.environ | {"MINERU_MODEL_ONNX_DEVICE": "cpu"}
    try:
        done = subprocess.run([program, *words], capture_output=True, text=True, timeout=60, env=env)
    except subprocess.TimeoutExpired:
        return "does not end", ""
    return done.returncode, " ".join((done.stderr or done.stdout).split())[-200:]


def main():
    equal = 0
    with ThreadPoolExecutor(4) as pool:
        ends = zip(*(pool.map(run, [program] * len(CASES), CASES) for program in (PYTHON, PORT)))
        for words, (a, b) in zip(CASES, ends):
            is_known = KNOWN.get(tuple(words)) == (a[0], b[0])
            equal += a[0] == b[0] or is_known
            if a[0] != b[0]:
                print("known" if is_known else "DIFFERENT", " ".join(words), a, b, sep="\n    ", flush=True)
    print(f"{equal} of {len(CASES)} as expected")
    print("PASS" if equal == len(CASES) else "FAIL")
    sys.exit(equal != len(CASES))


main()
