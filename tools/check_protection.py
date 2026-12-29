#!/usr/bin/env python3
"""tools/check_protection.py <folder of a package> <crash.pdf> <slow.pdf> [<part>…]: files that
crash PDFium, keep it busy for ever or make it take all memory must fail alone, on
Linux, macOS and Windows, with nothing but Python itself. `parity/robust.py` checks
more, on Linux. The two files are those of pdf.js; the others are made here."""
import http.client, json, os, re, shutil, signal, subprocess, sys, tempfile, time, zlib
from pathlib import Path

WINDOWS = os.name == "nt"
KIT = Path(sys.argv[1]).resolve() / ("mineru-kit.exe" if WINDOWS else "mineru-kit")
SAMPLE = Path(__file__).resolve().parent / "sample.pdf"
SECONDS = 4
FAILED = []


def check(what, is_good, more=""):
    print("ok     " if is_good else "FAILED ", what, "" if is_good else str(more)[-1500:], flush=True)
    if not is_good:
        FAILED.append(what)


def form(count):
    """A page with a form that draws the next one twice, and so on; one draws itself."""
    head = lambda data, more: b"<<%s/Length %d>>stream\n%s\nendstream" % (more, len(data), data)
    shape = lambda at, data: head(data, b"/Type/XObject/Subtype/Form/BBox[0 0 999 999]/Resources<</XObject<</X %d 0 R>>>>" % at)
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Resources<</XObject<</X 5 0 R>>>>/Contents 4 0 R>>", head(b"/X Do", b"")]
    objects += [shape(6 + at if count > 1 else 5, b"/X Do /X Do" if at < count - 1 or count == 1 else b"0 0 9 9 re f") for at in range(count)]
    return pdf(objects)


def path():
    """A page with one path of a very large number of points, in a small file."""
    line, pack = b"0 0 9 9 re " * (1 << 16), zlib.compressobj(9)
    data = zlib.compress(b"".join(pack.compress(line) for _ in range(1440)) + pack.flush(), 9)
    return pdf([b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Contents 4 0 R>>",
                b"<</Length %d/Filter[/FlateDecode/FlateDecode]>>stream\n%s\nendstream" % (len(data), data)])


def pdf(objects):
    out, places = b"%PDF-1.7\n", []
    for number, text in enumerate(objects, 1):
        places.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (number, text)
    table = b"".join(b"%010d 00000 n \n" % place for place in places)
    return out + b"xref\n0 %d\n0000000000 65535 f \n%strailer<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % (len(places) + 1, table, len(places) + 1, len(out))


ROOT = Path(tempfile.mkdtemp(prefix="protection-"))
FILES, TEMPORARY = ROOT / "files", ROOT / "temporary"
for folder in (FILES, TEMPORARY):
    folder.mkdir()
shutil.copy(sys.argv[2], FILES / "b-crash.pdf")
shutil.copy(sys.argv[3], FILES / "c-slow.pdf")
(FILES / "d-loop.pdf").write_bytes(form(1))
(FILES / "e-many.pdf").write_bytes(form(25))
BAD = sorted(FILES.iterdir())
for name in ("a-good.pdf", "f-good.pdf"):
    shutil.copy(SAMPLE, FILES / name)
ENV = os.environ | {"MINERU_PDF_RENDER_TIMEOUT": str(SECONDS), "TMPDIR": str(TEMPORARY), "TEMP": str(TEMPORARY), "TMP": str(TEMPORARY),
                    "HOME": str(ROOT), "USERPROFILE": str(ROOT)}


def run(*words, limit=150, **env):
    return subprocess.run([str(word) for word in (KIT, *words)], env=ENV | env, capture_output=True, encoding="utf-8", timeout=limit)


def readers():
    """The processes that read a file."""
    if WINDOWS:
        words = ["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='mineru-kit.exe'\" | ForEach-Object { \"$($_.ProcessId) $($_.CommandLine)\" }"]
    else:
        words = ["ps", "-axo", "pid=,args="]
    lines = subprocess.run(words, capture_output=True, text=True).stdout.splitlines()
    return {int(line.split()[0]) for line in lines if "read-apart" in line} - OTHERS


# Those of others, where there are some.
OTHERS = set()
OTHERS |= readers()


def wait(what, seconds=20):
    end = time.monotonic() + seconds
    while not (found := what()) and time.monotonic() < end:
        time.sleep(0.05)
    return found


def left():
    return sorted(path.name for path in TEMPORARY.iterdir())


def command():
    for path in BAD:
        begin = time.monotonic()
        done = run("parse", path, "--tier", "flash", "-o", ROOT / "x.md")
        said = done.stderr.strip().splitlines()[-1:] or [""]
        check(f"command {path.name}: {said[0][-160:]} ({time.monotonic() - begin:.1f} s)", done.returncode == 1 and "Failed to parse" in done.stderr, (done.returncode, done.stderr))


def batch():
    out = ROOT / "out"
    done = run("parse", FILES, "--tier", "flash", "-o", out)
    written = sorted(path.name for path in out.glob("*"))
    check("batch: the files before and after are written", written == ["a-good.md", "f-good.md"], (written, done.stderr))
    check("batch: the end says what became of all", done.returncode == 1 and "succeeded=2, skipped=0, failed=4, unprocessed=0" in done.stdout, (done.returncode, done.stdout, done.stderr))


def available():
    """The free memory in bytes, but for macOS, whose machines have little."""
    if WINDOWS:
        import ctypes
        state = (ctypes.c_uint64 * 8)(64)
        assert ctypes.windll.kernel32.GlobalMemoryStatusEx(state)
        return min(state[2], state[4])
    if os.path.exists("/proc/meminfo"):
        return int(re.search(r"MemAvailable: *(\d+)", Path("/proc/meminfo").read_text())[1]) << 10
    return 0


def memory():
    """All but 1.5 GB is taken before, so that the limit is low. Else PDFium ends
    itself first, as it does for a form that draws itself: that needs memory and
    stack. macOS has no limit that a process feels, so there the form will do."""
    taken, block = [], os.urandom(64 << 20)
    while available() > 3 << 29:
        taken.append(bytearray(block))
    file = FILES / "d-loop.pdf" if sys.platform == "darwin" else ROOT / "path.pdf"
    if not file.exists():
        file.write_bytes(path())
    begin = time.monotonic()
    done = run("parse", file, SAMPLE, "--tier", "flash", "-o", ROOT / "memory", limit=400, MINERU_PDF_RENDER_TIMEOUT="300")
    why = re.search(r"needs more memory than there is \(\d+ MB\)", done.stderr)
    check(f"memory: {why and why[0]}, {time.monotonic() - begin:.0f} s", done.returncode == 1 and "[resource_limit]" in done.stderr, (done.returncode, done.stderr))
    check("memory: the next one is written", "succeeded=1, skipped=0, failed=1, unprocessed=0" in done.stdout, done.stdout)


def server():
    port, log = 18061, open(ROOT / "server.log", "wb")
    group = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if WINDOWS else {}
    process = subprocess.Popen([KIT, "api-server", "--port", str(port), "--tier", "flash", "--concurrency", "3"], env=ENV, stdout=log, stderr=log, **group)

    def ask(method, path, body=None):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
        kind = {"Content-Type": "application/json"} if isinstance(body, str) else {}
        connection.request(method, path, body, kind)
        return connection.getresponse().read()

    def answers():
        try:
            return ask("GET", "/v1/health")
        except OSError:
            return None

    def convert(paths):
        made = json.loads(ask("POST", "/v1/tasks", json.dumps({"files": [{"file_name": path.name, "bytes": path.stat().st_size} for path in paths], "tier": "flash"})))
        for entry, path in zip(made["files"], paths):
            ask("PUT", f"/v1/tasks/{made['task_id']}/uploads/{entry['file_id']}", path.read_bytes())

        def state():
            found = json.loads(ask("GET", f"/v1/tasks/{made['task_id']}"))
            return found if found["status"] in ("completed", "partial", "failed", "canceled") else None
        found = wait(state, 200)
        return [entry["status"] for entry in found["files"]] if found else None
    try:
        check("server: starts", wait(answers))
        paths = sorted(FILES.iterdir())
        found = convert(paths)
        check("server: only the bad files fail", found == ["failed" if path in BAD else "completed" for path in paths], found)
        found = convert(paths[:1])
        check("server: goes on afterwards", found == ["completed"], found)
    except (OSError, ValueError, KeyError) as e:
        check("server: answers", False, (repr(e), (ROOT / "server.log").read_text("utf-8")))
    process.send_signal(signal.CTRL_BREAK_EVENT if WINDOWS else signal.SIGINT)
    check("server: ends when it is told to", wait(lambda: process.poll() is not None), process.poll())
    check("server: its readers end with it", wait(lambda: not readers(), 10), readers())


def library():
    def mineru(*words):
        return subprocess.run([str(KIT.with_name(KIT.name.replace("-kit", ""))), *map(str, words)], env=ENV, capture_output=True, encoding="utf-8", timeout=150)
    done = mineru("server", "start")
    check("library: starts", done.returncode == 0, (done.stdout, done.stderr))
    for path in sorted(FILES.iterdir()):
        done = mineru("parse", path, "--tier", "flash", "--wait", "100")
        check(f"library {path.name}: {'fails' if path in BAD else 'is read'}", (done.returncode != 0) == (path in BAD) and ("A page to try" in done.stdout) != (path in BAD), (done.returncode, done.stdout, done.stderr))
    done = mineru("server", "stop")
    check("library: stops", done.returncode == 0, (done.stdout, done.stderr))
    check("library: nothing runs on", wait(lambda: not readers(), 10), readers())


def parent():
    """No process outlives the one that started it."""
    process = subprocess.Popen([KIT, "parse", FILES / "c-slow.pdf", "--tier", "flash", "-o", ROOT / "x.md"], env=ENV | {"MINERU_PDF_RENDER_TIMEOUT": "100"}, stderr=subprocess.DEVNULL)
    check("parent: another process reads the file", wait(readers))
    time.sleep(1)
    process.kill()
    process.wait()
    check("parent: it ends with the one that started it", wait(lambda: not readers(), 10), readers())


PARTS = {part.__name__: part for part in (command, batch, memory, library, server, parent)}
for name in sys.argv[4:] or PARTS:
    PARTS[name]()
    if name == "parent":
        # What a killed program leaves is removed by the next one.
        run("parse", SAMPLE, "--tier", "flash", "-o", ROOT / "x.md")
    check(f"{name}: no temporary files are left", wait(lambda: not left(), 5), left())
shutil.rmtree(ROOT, True)
print(f"{len(FAILED)} failed" if FAILED else "PASS")
sys.exit(bool(FAILED))
