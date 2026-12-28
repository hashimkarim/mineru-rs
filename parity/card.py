"""parity/card.py [--again] <tier> <file or folder>...

Converts files with Python and with the port on this computer's graphics card,
and compares the middle JSON. Both decide for themselves to use the card. With
--again Python runs twice instead, which shows what the card does by itself.
"""

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

DATA = Path(os.environ["MINERU_RS_DATA"])
PYTHON = DATA / "envs/mineru/bin/mineru-kit"
PORT = Path(os.environ.get("PARITY_PROGRAMS", DATA / "target/release")) / "mineru-kit"


def run(program: Path, name: str, tier: str, paths: list[str]) -> Path:
    root = DATA / "tmp/card" / name
    shutil.rmtree(root, ignore_errors=True)
    (root / "home").mkdir(parents=True)
    (root / "home/models").symlink_to(Path(os.environ["MINERU_HOME"], "models"))
    env = {**os.environ, "MINERU_HOME": str(root / "home")}
    env.pop("MINERU_MODEL_ONNX_DEVICE", None)
    begin = time.monotonic()
    with open(root / "log", "wb") as log:
        command = [program, "parse", *paths, "--tier", tier, "-f", "middle_json", "-o", root / "out"]
        done = subprocess.run(command, env=env, stdout=log, stderr=log)
    config = (root / "home/config.yaml").read_text() if (root / "home/config.yaml").exists() else ""
    print(f"{name}: status {done.returncode}, {time.monotonic() - begin:.1f} s, settings {config.split()}", flush=True)
    return root / "out"


def differences(a, b, at=""):
    if type(a) is not type(b):
        yield at, a, b
    elif isinstance(a, dict):
        for key in a.keys() | b.keys():
            yield from differences(a.get(key), b.get(key), f"{at}.{key}")
    elif isinstance(a, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from differences(x, y, f"{at}[{i}]")
    elif a != b:
        yield at, a, b


def main() -> None:
    words = sys.argv[1:]
    again = "--again" in words
    if again:
        words.remove("--again")
    tier, *paths = words
    one = run(PYTHON, "python", tier, paths)
    two = run(PYTHON, "python-again", tier, paths) if again else run(PORT, "port", tier, paths)
    names = sorted({path.relative_to(root) for root in (one, two) for path in root.rglob("*.json")})
    equal = 0
    for name in names:
        if not (one / name).exists() or not (two / name).exists():
            print(f"MISSING {name}: {(one / name).exists()} / {(two / name).exists()}")
            continue
        a, b = (json.loads((root / name).read_text()) for root in (one, two))
        found = list(differences(a, b))
        equal += not found
        if found:
            print(f"DIFFERENT {name}: {len(found)} values")
            for at, x, y in found[:4]:
                print(f"    {at}: {str(x)[:150]!r} / {str(y)[:150]!r}")
    print(f"{equal} of {len(names)} files equal")
    sys.exit(equal != len(names) or not names)


if __name__ == "__main__":
    main()
