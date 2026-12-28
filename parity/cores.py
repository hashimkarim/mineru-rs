"""parity/cores.py <program parity> <stage> <file> ... : is what the port writes for a
file the same with every number of processor cores? CORES names the
processors, 0-7 if it is not set."""
import hashlib, os, subprocess, sys

first, last = map(int, os.environ.get("CORES", "0-7").split("-"))
counts = [n for n in (1, 2, 3, 4, 6, 8) if first + n - 1 <= last]


def main(program, stage, files):
    differ = 0
    for path in files:
        found = {}
        for count in counts:
            run = subprocess.run(["taskset", "-c", f"{first}-{first + count - 1}", "nice", program, stage, path], capture_output=True)
            result = hashlib.sha256(run.stdout).hexdigest()[:12] if run.returncode == 0 and run.stdout else f"status {run.returncode}"
            found.setdefault(result, []).append(count)
        if len(found) > 1 or any(result.startswith("status") for result in found):
            differ += 1
            print("DIFFERS", path, found, flush=True)
    print(f"{len(files) - differ} of {len(files)} files equal with {', '.join(map(str, counts))} cores")
    print("FAIL" if differ or not files else "PASS")
    return bool(differ or not files)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2], sys.argv[3:]))
