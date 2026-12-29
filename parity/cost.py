"""parity/cost.py [--limit] <rounds> <cores> <tier>... -- <file or folder>...

Wall time, CPU time and peak memory of `mineru-kit parse` from Python and from
the port on the same files and cores, in runs that take turns. Memory is the
sum over all processes of a run (PSS), sampled ten times a second.
With --limit each run gets at most 8 GB of memory and no swap, and one that
needs more is reported as killed. BEFORE=<folder> takes the port's programs from there
instead of Python's.
"""

import ctypes
import os
import shutil
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

DATA = Path(os.environ["MINERU_RS_DATA"])
PROGRAMS = Path(os.environ.get("PARITY_PROGRAMS", DATA / "target/release"))
SIDES = {"Python": DATA / "envs/mineru/bin", "Rust": PROGRAMS}
if BEFORE := os.environ.get("BEFORE"):
    SIDES = {"Before": Path(BEFORE), "Rust": PROGRAMS}
LIMIT = "--limit" in sys.argv
if LIMIT:
    sys.argv.remove("--limit")


def pss(root: int) -> int:
    """Memory of a process and all below it, in bytes."""
    total, left = 0, [root]
    while left:
        pid = left.pop()
        try:
            with open(f"/proc/{pid}/smaps_rollup") as f:
                total += sum(int(line.split()[1]) for line in f if line.startswith("Pss:"))
            for task in os.listdir(f"/proc/{pid}/task"):
                with open(f"/proc/{pid}/task/{task}/children") as f:
                    left += map(int, f.read().split())
        except OSError:
            pass
    return total * 1024


def run(side: str, tier: str, path: Path, cores: str) -> tuple[float, float, float] | None:
    out = DATA / "tmp/cost-out"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir()
    command = ["taskset", "-c", cores, SIDES[side] / "mineru-kit", "parse", path, "--tier", tier, "-o", out]
    if LIMIT:
        scope = ["systemd-run", "--user", "--scope", "--quiet", "-p", "MemoryMax=8G", "-p", "MemorySwapMax=0"]
        command = scope + command
    env = {**os.environ, "MINERU_MODEL_ONNX_DEVICE": "cpu"}
    begin = time.monotonic()
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    peak = 0
    done = threading.Event()

    def watch() -> None:
        nonlocal peak
        while not done.wait(0.1):
            peak = max(peak, pss(process.pid))

    watcher = threading.Thread(target=watch)
    watcher.start()
    _, status, usage = os.wait4(process.pid, 0)
    wall = time.monotonic() - begin
    cpu = usage.ru_utime + usage.ru_stime
    while True:  # those that end by themselves, after the one that started them
        try:
            _, _, usage = os.wait4(-1, 0)
        except ChildProcessError:
            break
        cpu += usage.ru_utime + usage.ru_stime
    process.returncode = status
    done.set()
    watcher.join()
    written = len(list(out.rglob("*.md")))
    wanted = len(list(path.glob("*.pdf"))) if path.is_dir() else 1
    if status or written != wanted:
        if not LIMIT:
            sys.exit(f"{side} {tier} {path}: status {status}, {written} of {wanted} files converted")
        print(f"{tier:6} {path.name:28} {side:6} stopped with status {status} after {wall:.0f} s at {peak / 1e6:.0f} MB")
        return None
    return wall, cpu, peak / 1e6


def main() -> None:
    # Processes without a parent become children of this one (PR_SET_CHILD_SUBREAPER).
    if ctypes.CDLL(None, use_errno=True).prctl(36, 1, 0, 0, 0):
        sys.exit("cannot take over processes, so their CPU time would be lost")
    split = sys.argv.index("--")
    rounds, cores, tiers = int(sys.argv[1]), sys.argv[2], sys.argv[3:split]
    print(f"cores {cores}, {rounds} rounds: median wall s / CPU s / peak MB, and the ranges of the wall time and the peak")
    for tier in tiers:
        for path in map(Path, sys.argv[split + 1 :]):
            runs = {side: [] for side in SIDES}
            for _ in range(rounds):
                for side in SIDES:
                    runs[side].append(run(side, tier, path, cores))
            for side, all_runs in runs.items():
                good = [r for r in all_runs if r]
                if not good:
                    continue
                wall, cpu, peak = (statistics.median(r[i] for r in good) for i in range(3))
                low, high = min(r[0] for r in good), max(r[0] for r in good)
                least, most = min(r[2] for r in good), max(r[2] for r in good)
                print(f"{tier:6} {path.name:28} {side:6} {wall:7.2f} {cpu:7.1f} {peak:6.0f}   {low:.2f}-{high:.2f}   {least:.0f}-{most:.0f}", flush=True)


main()
