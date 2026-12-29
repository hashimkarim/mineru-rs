"""parity/robust.py <mineru-kit of the port> [<part>…]: files that crash PDFium, keep it busy
for ever or make it take all memory must fail alone, and what else is promised about the
port as a program. Python is only asked where it does the same.

Runs in a network of its own, as `contacts` has a document converted by the remote server,
which must never be reached:
    unshare -rn python parity/robust.py target/release/mineru-kit
Parts: `command`, `batch`, `servers`, `library` (the files in each of them), `parent` (no
process outlives the one that started it), `folders` (who can look into temporary ones),
`noexec`, `home` (rights of ~/.mineru, as in Python), `contacts` (which servers are asked),
`signals` (a second one ends a server at once), `memory` (files that want all of it),
`large` (files that are larger than it), `answers` (a reading process that says nonsense or
nothing), `quick` (how long the library takes while it reads a slow file), `names` (names of
files that are no text)."""
import atexit, json, os, re, shutil, signal, socket, stat, subprocess, sys, tempfile, threading, time, zlib
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import quote

from api_server import CORPORA, Server, upload

PYTHON = Path(sys.executable).parent / "mineru-kit"
SECONDS = 4
GOOD = CORPORA / "sub10/2503.04226_pg3.pdf"
# Like `cost.py`, with little memory, so that a file that wants all of it ends soon.
LITTLE = ["systemd-run", "--user", "--scope", "--quiet", "-p", "MemoryMax=3G", "-p", "MemorySwapMax=0", "nice"]
FAILED = []


def check(what, is_good, more=""):
    print("ok     " if is_good else "FAILED ", what, "" if is_good else str(more)[-700:], flush=True)
    if not is_good:
        FAILED.append(what)


def form(count):
    """A page with a form that draws the next one twice, and so on; one draws itself."""
    head = lambda data, more: b"<<%s/Length %d>>stream\n%s\nendstream" % (more, len(data), data)
    shape = lambda at, data: head(data, b"/Type/XObject/Subtype/Form/BBox[0 0 999 999]/Resources<</XObject<</X %d 0 R>>>>" % at)
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Resources<</XObject<</X 5 0 R>>>>/Contents 4 0 R>>", head(b"/X Do", b"")]
    objects += [shape(6 + at if count > 1 else 5, b"/X Do /X Do" if at < count - 1 or count == 1 else b"0 0 9 9 re f") for at in range(count)]
    out, places = b"%PDF-1.7\n", []
    for number, text in enumerate(objects, 1):
        places.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (number, text)
    table = b"".join(b"%010d 00000 n \n" % place for place in places)
    return out + b"xref\n0 %d\n0000000000 65535 f \n%strailer<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % (len(places) + 1, table, len(places) + 1, len(out))


class Place:
    """A folder for one part, with the files in it."""
    def __init__(self):
        self.path = Path(tempfile.mkdtemp(prefix="robust-"))
        atexit.register(shutil.rmtree, self.path, True)
        self.files = self.path / "files"
        self.temporary = self.path / "temporary"
        for folder in (self.files, self.temporary):
            folder.mkdir()
        shutil.copy(CORPORA / "pdfjs-crash/jpx_numcomps.pdf", self.files / "b-crash.pdf")
        shutil.copy(CORPORA / "pdfjs-slow/tiling-pattern-tiny-steps.pdf", self.files / "c-slow.pdf")
        (self.files / "d-loop.pdf").write_bytes(form(1))
        (self.files / "e-many.pdf").write_bytes(form(25))
        self.bad = sorted(self.files.iterdir())
        for name in ("a-good.pdf", "f-good.pdf"):
            shutil.copy(GOOD, self.files / name)
        self.env = {**os.environ, "MINERU_PDF_RENDER_TIMEOUT": str(SECONDS), "TMPDIR": str(self.temporary)}

    def run(self, *command, env=None, limit=100):
        return subprocess.run([str(word) for word in command], env=self.env | (env or {}), capture_output=True, text=True, timeout=limit)


def readers(place):
    """The processes that read a file of this part. Others may run at the same time."""
    found = []
    for folder in Path("/proc").iterdir():
        if folder.name.isdigit():
            try:
                words = (folder / "cmdline").read_bytes().split(b"\0")
                own = f"TMPDIR={place.temporary}".encode() in (folder / "environ").read_bytes().split(b"\0")
                if words[1:2] == [b"read-apart"] and own:
                    found.append(int(folder.name))
            except OSError:
                pass
    return found


def wait(what, seconds=20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if found := what():
            return found
        time.sleep(0.05)
    return what()


def command(program):
    place = Place()
    for path in place.bad:
        begin = time.monotonic()
        done = place.run(*LITTLE, program, "parse", path, "--tier", "flash", "-o", place.path / "x.md")
        check(f"command {path.name}: fails with an error, {time.monotonic() - begin:.1f} s", done.returncode == 1 and "Failed to parse" in done.stderr, (done.returncode, done.stderr))


def batch(program):
    place = Place()
    out = place.path / "out"
    done = place.run(*LITTLE, program, "parse", place.files, "--tier", "flash", "-o", out)
    written = sorted(path.name for path in out.glob("*")) if out.exists() else []
    check("batch: the files before and after are written", written == ["a-good.md", "f-good.md"], (written, done.stderr))
    check("batch: the end says what became of all", done.returncode == 1 and "succeeded=2, skipped=0, failed=4, unprocessed=0" in done.stdout, (done.returncode, done.stdout, done.stderr))


def through(server, place, what):
    """Has a server convert all files at once, and then a good one."""
    def convert(paths):
        data = [path.read_bytes() for path in paths]
        _, _, made = server.ask("POST", "/v1/tasks", {"files": [upload(one, path.name) for one, path in zip(data, paths)], "tier": "flash"})
        made = json.loads(made)
        for entry, one in zip(made["files"], data):
            server.ask("PUT", f"/v1/tasks/{made['task_id']}/uploads/{entry['file_id']}", one)

        def state():
            found = json.loads(server.ask("GET", f"/v1/tasks/{made['task_id']}")[2])
            return found if found["status"] in ("completed", "partial", "failed", "canceled") else None
        found = wait(state, 200)
        return [entry["status"] for entry in found["files"]] if found else None
    try:
        paths = sorted(place.files.iterdir())
        found = convert(paths)
        check(f"{what}: only the bad files fail", found == ["failed" if path in place.bad else "completed" for path in paths], found)
        found = convert(paths[:1])
        check(f"{what}: goes on afterwards", found == ["completed"], found)
    except (OSError, ValueError, KeyError) as e:
        check(f"{what}: answers", False, (repr(e), server.said()))


def servers(program):
    place = Place()
    env = {key: place.env[key] for key in ("MINERU_PDF_RENDER_TIMEOUT", "TMPDIR")}
    for number, (name, options) in enumerate({"api-server": ["--tier", "flash", "--concurrency", "3"],
                                              "router": ["--local-gpus", "none", "--worker-tier", "flash"]}.items()):
        options = options if name == "api-server" else ["--worker-tier", "flash", "--worker-concurrency", "2"]
        server = Server([*LITTLE, program], 18061 + number, options, env, name)
        through(server, place, name)
        if name == "api-server":
            gate = Server([program], 18065, ["--api-url", f"http://127.0.0.1:{server.port}", "--state-dir", str(place.path / "state")], env, "file-parse-server")
            for path in sorted(place.files.iterdir()):
                body = b"--x\r\nContent-Disposition: form-data; name=\"file\"; filename=\"%s\"\r\n\r\n%s\r\n--x--\r\n" % (path.name.encode(), path.read_bytes())
                status = gate.ask("POST", "/v1/file_parse", body, {"Content-Type": "multipart/form-data; boundary=x"})[0]
                check(f"file-parse-server {path.name}: {status}", (status == 200) == (path not in place.bad) and status != 0)
            gate.close()
        server.close()


class Home:
    """The document library in a home of its own."""
    def __init__(self, program, place, limit=(), **more):
        from library import Side
        self.folder = place.path / "home"
        self.folder.mkdir()
        self.side = Side("port", self.folder / ".mineru", [*limit, program, "library-server"], None)
        self.side.env |= {"MINERU_PDF_RENDER_TIMEOUT": str(SECONDS), "TMPDIR": str(place.temporary)} | more
        self.side.start()
        self.ask = self.side.ask


def library(program):
    place = Place()
    home = Home(program, place)
    for path in sorted(place.files.iterdir()):
        status, said = home.ask("POST", "/api/v1/parses", {"path": str(path), "tier": "flash", "page_range": "1"})
        made = (said.get("wait_parse_ids") or [None])[0]

        def done():
            said = home.ask("GET", f"/api/v1/parses/{made}")[1]
            return said if said.get("status") in ("done", "failed") else None
        said = (wait(done, 30) if made else None) or said
        check(f"library {path.name}: {'fails' if path in place.bad else 'is read'}", said.get("status") == ("failed" if path in place.bad else "done"), said)
    check("library: goes on afterwards", home.ask("GET", "/api/v1/server/status")[0] == 200)
    home.side.stop()


def parent(program):
    place = Place()
    env = place.env | {"MINERU_PDF_RENDER_TIMEOUT": "100"}
    before = set(readers(place))
    process = subprocess.Popen([program, "parse", place.files / "c-slow.pdf", "--tier", "flash", "-o", place.path / "x.md"], env=env, stderr=subprocess.DEVNULL)
    own = wait(lambda: set(readers(place)) - before)
    check("parent: another process reads the file", own)
    time.sleep(1)
    process.kill()
    process.wait()
    check("parent: it ends with the one that started it", own and wait(lambda: not own & set(readers(place)), 3), own)


def modes(folder):
    return {path.name: oct(stat.S_IMODE(path.stat().st_mode)) for path in folder.iterdir() if path.is_dir()}


def folders(program):
    place = Place()
    env = {"TMPDIR": place.env["TMPDIR"], "MINERU_PDF_RENDER_TIMEOUT": "6"}
    os.umask(0o022)
    slow = (place.files / "c-slow.pdf").read_bytes()
    server = Server([program], 18071, ["--tier", "flash"], env)
    router = Server([program], 18072, ["--worker-tier", "flash"], env, "router")
    remote = place.path / "remote"
    remote.mkdir()
    client = subprocess.Popen([program, "parse", place.files / "c-slow.pdf", "--remote-url", f"http://127.0.0.1:{server.port}", "--tier", "flash", "-o", place.path / "x.md"],
                              env=place.env | {"TMPDIR": str(remote)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    seen = {}
    while client.poll() is None:
        seen |= modes(remote) | modes(place.temporary)
        time.sleep(0.02)
    good = subprocess.Popen([program, "parse", GOOD, "--remote-url", f"http://127.0.0.1:{server.port}", "--tier", "flash", "-o", place.path / "x.md"],
                            env=place.env | {"TMPDIR": str(remote)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    kinds = set()
    while good.poll() is None:
        kinds |= set(modes(remote))
        seen |= modes(remote) | modes(place.temporary)
        time.sleep(0.002)
    check(f"folders: --remote made one of {len(seen)}", kinds, seen)
    check("folders: the servers and --remote let nobody else in", len(seen) >= 3 and set(seen.values()) == {"0o700"}, seen)
    server.close()
    router.close()
    check("folders: they are gone at the end", not modes(place.temporary) and not modes(remote), modes(place.temporary))


def noexec(program):
    place = Place()
    inside = f"mount -t tmpfs -o noexec tmpfs {place.temporary} && {program} parse {CORPORA}/docs/resnet-1512.03385v1.pdf --tier flash -o {place.path}/x.md"
    done = place.run("unshare", "-rm", "sh", "-c", inside)
    check("noexec: a PDF is read by several threads", done.returncode == 0 and (place.path / "x.md").stat().st_size > 10000, done.stderr)


def home(program):
    found, links = {}, Place()
    (links.path / "mineru").symlink_to(program)
    for name, start in {"Python": [PYTHON.parent / "mineru", "server", "start"], "port": [links.path / "mineru", "server", "start"]}.items():
        for before in (None, 0o777, 0o2775):
            place = Place()
            env = {"HOME": str(place.path), "MINERU_UPDATE_CHECK_ENABLED": "false"}
            place.env.pop("MINERU_HOME", None)
            place.env.pop("MINERU_CONFIG", None)
            folder = place.path / ".mineru"
            if before:
                folder.mkdir()
                folder.chmod(before)
            words = " ".join(map(str, start))
            place.run("unshare", "-rn", "sh", "-c", f"umask 0002; {words}; {words.replace(' start', ' stop')}", env=env)
            found.setdefault(name, []).append(oct(stat.S_IMODE(folder.stat().st_mode)) if folder.exists() else None)
    check(f"home: the rights are those of Python, {found['Python']}", found["Python"] == found["port"] and None not in found["port"], found)


WATCHER = r"""
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <netdb.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
static void say(const char *what) {
  int file = open(getenv("CONTACTS"), O_WRONLY | O_APPEND | O_CREAT, 0600);
  dprintf(file, "%s\n", what);
  close(file);
}
int getaddrinfo(const char *name, const char *service, const struct addrinfo *hints, struct addrinfo **found) {
  say(name ? name : "-");
  if (name && strncmp(name, "127.", 4) && strcmp(name, "localhost")) return EAI_AGAIN;
  int (*next)() = dlsym(RTLD_NEXT, "getaddrinfo");
  return next(name, service, hints, found);
}
int connect(int file, const struct sockaddr *to, socklen_t length) {
  char text[80];
  const void *place = to->sa_family == AF_INET ? (void *)&((struct sockaddr_in *)to)->sin_addr : (void *)&((struct sockaddr_in6 *)to)->sin6_addr;
  if ((to->sa_family == AF_INET || to->sa_family == AF_INET6) && inet_ntop(to->sa_family, place, text, sizeof text)) say(text);
  int (*next)() = dlsym(RTLD_NEXT, "connect");
  return next(file, to, length);
}
"""


def has_network():
    """Whether this computer has a way to others: a route, or an address besides its own."""
    routes = Path("/proc/net/route").read_text().splitlines()[1:]
    return bool(routes) or any(line.split()[-1] != "lo" for line in Path("/proc/net/if_inet6").read_text().splitlines())


def contacts(program):
    """Runs without a network, so that nothing is reached; what is asked for is noted."""
    place = Place()
    (place.path / "watcher.c").write_text(WATCHER)
    subprocess.run(["cc", "-std=gnu17", "-shared", "-fPIC", "-w", "-o", place.path / "watcher.so", place.path / "watcher.c", "-ldl"], check=True)
    log = place.path / "contacts"
    watched = {"LD_PRELOAD": str(place.path / "watcher.so"), "CONTACTS": str(log), "MINERU_DOCLIB_PARSE_SERVER_HEALTH_CHECK_INTERVAL_SEC": "1", "MINERU_API_KEY": ""}

    def asked():
        names = set(log.read_text().split()) if log.exists() else set()
        log.unlink(missing_ok=True)
        return sorted(name for name in names if not name.startswith("127.") and name not in ("localhost", "::1", "0.0.0.0"))
    os.environ.pop("MINERU_API_KEY", None)
    watched.pop("MINERU_UPDATE_CHECK_ENABLED", None)
    place.run(program, "parse", GOOD, "--tier", "flash", "-o", place.path / "x.md", env=watched)
    found = asked()
    check("contacts: none when a file is converted here", found == [], found)
    home = Home(program, place, **watched)
    home.ask("POST", "/api/v1/parses", {"path": str(GOOD), "tier": "flash", "page_range": "1"})
    time.sleep(3)
    found = asked()
    check("contacts: none of the library", found == [], found)
    said = home.ask("POST", "/api/v1/parses", {"path": str(GOOD), "remote": True, "page_range": "1"})
    found = wait(lambda: asked(), 5)
    check("contacts: the remote server when --remote is asked for", found and found[0] == "mineru.net", (found, said))
    time.sleep(2)
    asked()
    time.sleep(3)
    found = asked()
    check("contacts: none after that", found == [], found)
    said = home.ask("PUT", "/api/v1/configs/parse_server.remote.api_key", {"value": "a-key-of-the-user"})
    found = wait(lambda: asked(), 5)
    check("contacts: the remote server once it is set up", found and found[0] == "mineru.net", (found, said))
    home.side.stop()


def signals(program):
    place = Place()
    env = {"TMPDIR": place.env["TMPDIR"], "MINERU_PDF_RENDER_TIMEOUT": "100"}

    def begin(port, path, more):
        server = Server([program], port, ["--tier", "flash"], env | more)
        before, data = set(readers(place)), path.read_bytes()
        made = json.loads(server.ask("POST", "/v1/tasks", {"files": [upload(data, path.name)], "tier": "flash"})[2])
        server.ask("PUT", f"/v1/tasks/{made['task_id']}/uploads/{made['files'][0]['file_id']}", data)
        own = wait(lambda: set(readers(place)) - before)
        time.sleep(1)
        return server, own

    def end(server, seconds):
        server.process.send_signal(signal.SIGINT)
        try:
            return server.process.wait(seconds)
        except subprocess.TimeoutExpired:
            return None
    server, own = begin(18075, place.files / "c-slow.pdf", {})
    status = end(server, 3)
    check("signals: the first stops a file that is read", own and status == 0, (own, status))

    # Models that never come: this is waited for.
    silent = socket.create_server(("127.0.0.1", 0))
    models = {"MINERU_HOME": str(place.path / "empty"), "HF_ENDPOINT": f"http://127.0.0.1:{silent.getsockname()[1]}", "MINERU_MODEL_SOURCE": "huggingface"}
    server, own = begin(18076, CORPORA / "images/001-rgb-0.png", models)
    status = end(server, 2)
    check("signals: a model that is loaded is waited for", own and status is None, (own, status))
    status = end(server, 2)
    check("signals: the second ends the server", status == 130, status)
    check("signals: nothing is left", wait(lambda: not set(readers(place)) & (own or set()) and not modes(place.temporary), 3), modes(place.temporary))


def memory(program):
    """With time enough these files end by what they take, and that is what is said."""
    place = Place()
    env = {"MINERU_PDF_RENDER_TIMEOUT": "100"}
    for path in (place.files / "d-loop.pdf",):
        done = place.run(*LITTLE, program, "parse", path, GOOD, "--tier", "flash", "-o", place.path / "out", env=env, limit=110)
        check(f"memory {path.name}: needs too much", done.returncode == 1 and "[resource_limit]" in done.stderr, (done.returncode, done.stderr))
        check(f"memory {path.name}: the next one is written", "succeeded=1, skipped=0, failed=1, unprocessed=0" in done.stdout, done.stdout)


# More than the 3 GB of `LITTLE`. PDFium looks through files from 4 GB on byte by byte.
LARGE = 7 << 29


def with_hole(path, size):
    """A good file with an object of zeros in it, which takes no room on the disk."""
    from pypdf import PdfReader, PdfWriter
    import io
    writer, out = PdfWriter(clone_from=PdfReader(GOOD)), io.BytesIO()
    writer.write(out)
    data, count = out.getvalue(), len(writer._objects)
    table = data.rindex(b"xref\n0 ")
    trailer = data[data.index(b"trailer", table):data.rindex(b"startxref")]
    with open(path, "wb") as file:
        file.write(data[:table])
        head = b"%d 0 obj\n<</Length %d>>stream\n" % (count + 1, size)
        file.write(head)
        file.seek(size, 1)
        file.write(b"\nendstream\nendobj\n")
        start = file.tell()
        lines = data[table:data.index(b"trailer", table)].split(b"\n", 2)
        file.write(b"xref\n0 %d\n" % (count + 2) + lines[2] + b"%010d 00000 n \n" % table)
        file.write(trailer.replace(b"/Size %d" % (count + 1), b"/Size %d" % (count + 2)) + b"startxref\n%d\n%%%%EOF\n" % start)


def large_files(place):
    """Next to a good one: nothing but zeros, and a good one with a hole. Each is larger than the memory."""
    # This is about sizes, not times.
    place.env["MINERU_PDF_RENDER_TIMEOUT"] = "100"
    for path in place.files.iterdir():
        path.unlink()
    shutil.copy(GOOD, place.files / "a.pdf")
    with open(place.files / "b.pdf", "wb") as file:
        file.truncate(LARGE)
    with_hole(place.files / "c.pdf", LARGE)
    shutil.copy(GOOD, place.files / "d.pdf")


def large_batch(program):
    place = Place()
    large_files(place)
    done = place.run(*LITTLE, program, "parse", place.files, "--tier", "flash", "-o", place.path / "out")
    written = {path.name: path.read_bytes() for path in sorted((place.path / "out").glob("*"))}
    check("large: a batch goes on, and skips what is no PDF", done.returncode == 0 and "succeeded=3, skipped=1, failed=0, unprocessed=0" in done.stdout, (done.returncode, done.stdout, done.stderr))
    check("large: a good file is read whatever its size", list(written) == ["a.md", "c.md", "d.md"] and written["a.md"] == written["c.md"] == written["d.md"], {name: len(data) for name, data in written.items()})


def send_file(port, method, target, path, headers):
    """Sends a file in pieces, so that this script does not hold it."""
    import http.client
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=300)
    connection.request(method, target, open(path, "rb"), headers | {"Content-Length": str(path.stat().st_size)})
    answer = connection.getresponse()
    return answer.status, answer.read()


def large_server(program, name, port, options):
    place = Place()
    large_files(place)
    path = place.files / "b.pdf"
    path.unlink()
    with open(path, "wb") as file:
        file.truncate(5 << 27)
    little = [word.replace("3G", "500M") for word in LITTLE]
    server = Server([*little, program], port, options, {"TMPDIR": str(place.temporary)}, name)
    try:
        for file, wanted in ((path, "failed"), (place.files / "a.pdf", "completed")):
            made = json.loads(server.ask("POST", "/v1/tasks", {"files": [{"file_name": file.name, "bytes": file.stat().st_size}], "tier": "flash"})[2])
            sent = send_file(port, "PUT", f"/v1/tasks/{made['task_id']}/uploads/{made['files'][0]['file_id']}", file, {})

            def state():
                found = json.loads(server.ask("GET", f"/v1/tasks/{made['task_id']}")[2])
                return found if found["status"] in ("completed", "partial", "failed", "canceled") else None
            found = wait(state, 200)
            check(f"large: {name}, {file.name} is {wanted}", sent[0] in (200, 202, 204) and found and found["files"][0]["status"] == wanted, (sent, found))
    except (OSError, ValueError, KeyError) as e:
        check(f"large: {name} answers", False, (repr(e), server.said()))
    try:
        server.close()
    except OSError:
        pass
    check(f"large: {name} leaves nothing", not modes(place.temporary), modes(place.temporary))


def large_library(program):
    place = Place()
    large_files(place)
    with open(place.files / "long.txt", "wb") as file:
        file.write(b"whales at the start\n")
        file.truncate(LARGE)
    home = Home(program, place, LITTLE, MINERU_PDF_RENDER_TIMEOUT="100")
    try:
        for name in ("a.pdf", "b.pdf", "c.pdf", "long.txt"):
            status, said = home.ask("POST", "/api/v1/parses", {"path": str(place.files / name), "tier": "flash", "page_range": "1"})
            made = (said.get("wait_parse_ids") or [None])[0]

            def done():
                found = home.ask("GET", f"/api/v1/parses/{made}")[1]
                return found if found.get("status") in ("done", "failed") else None
            found = (wait(done, 60) or {}).get("status") if made else status
            wanted = {"a.pdf": "done", "b.pdf": "failed", "c.pdf": "done", "long.txt": 400}[name]
            check(f"large: the library, {name}: {wanted}", found == wanted, (found, said))
        found = home.ask("GET", "/api/v1/search?query=whales")
        check("large: the library finds the text", found[0] == 200 and "whales" in str(found[1].get("results") or found[1]), found)
    except (OSError, ValueError, KeyError) as e:
        check("large: the library answers", False, repr(e))
    home.side.process.send_signal(signal.SIGTERM)
    home.side.process.wait(30)


def large(program):
    # One after the other they would take minutes; each has its own limit.
    parts = [lambda: large_batch(program), lambda: large_library(program), lambda: large_server(program, "api-server", 18081, ["--tier", "flash"]),
             lambda: large_server(program, "router", 18083, ["--worker-tier", "flash"])]
    with ThreadPoolExecutor(len(parts)) as pool:
        for part in [pool.submit(part) for part in parts]:
            part.result()


TALKER = r"""
#include <signal.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static void send_all(const void *data, size_t left) {
  const char *at = data;
  while (left) { ssize_t sent = write(0, at, left); if (sent <= 0) _exit(3); at += sent; left -= sent; }
}
static void head(uint64_t length, uint32_t number, uint8_t kind) {
  char out[13];
  memcpy(out, &length, 8); memcpy(out + 8, &number, 4); out[12] = kind;
  send_all(out, 13);
}
static void skip(void) {
  char data[4096]; uint64_t length; size_t there = 0;
  while (there < 13) { ssize_t got = read(0, data + there, 13 - there); if (got <= 0) _exit(4); there += got; }
  memcpy(&length, data, 8);
  while (length) { ssize_t got = read(0, data, length < 4096 ? length : 4096); if (got <= 0) _exit(4); length -= got; }
}
__attribute__((constructor)) static void talk(int count, char **words) {
  const char *how = getenv("TALK");
  if (!how || count < 2 || strcmp(words[1], "read-apart")) return;
  static char zeros[1 << 20];
  skip(); skip();
  if (!strcmp(how, "endless")) { head(1ull << 62, 0, 255); for (;;) send_all(zeros, sizeof zeros); }
  if (!strcmp(how, "long")) { head(8ull << 30, 0, 255); for (;;) send_all(zeros, sizeof zeros); }
  if (!strcmp(how, "silent")) for (;;) pause();
  if (!strcmp(how, "stops")) { head(1000, 0, 255); send_all(zeros, 10); for (;;) pause(); }
  if (!strcmp(how, "questions")) for (uint32_t number = 1;; number++) { head(5, number, 16 + number % 4); send_all("\1\0\0\0\0", 5); }
  if (!strcmp(how, "nonsense")) { memset(zeros, 0xab, 100); head(100, 0, 255); send_all(zeros, 100); skip(); }
  _exit(9);
}
"""


def answers(program):
    """The process that reads is another one here, which does not do what it should."""
    place = Place()
    (place.path / "talker.c").write_text(TALKER)
    subprocess.run(["cc", "-std=gnu17", "-shared", "-fPIC", "-o", place.path / "talker.so", place.path / "talker.c"], check=True)
    # As long as a process may say nothing, and some more.
    longest = 150

    def one(how):
        begin = time.monotonic()
        words = [str(word) for word in (*LITTLE, "env", f"LD_PRELOAD={place.path / 'talker.so'}", f"TALK={how}", program, "parse", GOOD, "--tier", "flash", "-o", place.path / f"{how}.md")]
        process = subprocess.Popen(words, env=place.env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, start_new_session=True)
        try:
            _, said = process.communicate(timeout=longest)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.communicate()
            return how, None, "never ends", longest
        return how, process.returncode, said, time.monotonic() - begin
    with ThreadPoolExecutor(6) as pool:
        for how, status, said, seconds in pool.map(one, ("endless", "long", "silent", "stops", "questions", "nonsense")):
            check(f"answers: {how}: the file fails, {seconds:.0f} s", status == 1 and "Failed to parse" in said and "panicked" not in said, (status, said))


QUICK = 8


def quick(program):
    """While the library reads a slow file for 25 seconds, all else is done as soon as ever."""
    place = Place()
    home = Home(program, place, MINERU_PDF_RENDER_TIMEOUT="25")

    def order(path):
        said = home.ask("POST", "/api/v1/parses", {"path": str(path), "tier": "flash"} | ({"page_range": "1"} if path.suffix == ".pdf" else {}))[1]
        return said, (said.get("wait_parse_ids") or [None])[0]

    def result(number):
        return wait(lambda: home.ask("GET", f"/api/v1/parses/{number}")[1].get("status") in ("done", "failed"), 40)
    first, number = order(place.files / "a-good.pdf")
    result(number)
    slow = order(place.files / "c-slow.pdf")[1]
    time.sleep(1.5)
    picture = f"/api/v1/content?locator={quote('doc:' + first['short_id'] + '/tier:flash/page:1', safe='')}&format=image&image_format=png"
    office = next(path for path in sorted((CORPORA / "office").rglob("*.docx")) if path.stat().st_size < 100_000)
    work = {
        "a page is drawn": lambda: home.ask("GET", picture)[0] == 200,
        "a PDF is ordered": lambda: "sha256" in order(CORPORA / "docs/resnet-1512.03385v1.pdf")[0],
        "a Word file is ordered": lambda: "sha256" in order(office)[0],
        "a picture is ordered": lambda: "sha256" in order(CORPORA / "images/001-rgb-0.png")[0],
        "the state is told": lambda: home.ask("GET", "/api/v1/server/status")[0] == 200,
    }

    def timed(name):
        begin = time.monotonic()
        return name, work[name](), time.monotonic() - begin
    with ThreadPoolExecutor(len(work)) as pool:
        for name, is_good, seconds in pool.map(timed, work):
            check(f"quick: {name}: {seconds:.1f} s", is_good and seconds < QUICK, is_good)
    # The library reads two files at a time.
    begin = time.monotonic()
    is_read = result(order(CORPORA / "sub10/022b5843eb82c5e76fb3da69a0c432187f6c_pg1_pg1.pdf")[1])
    seconds = time.monotonic() - begin
    check(f"quick: a second PDF is read: {seconds:.1f} s", is_read and seconds < QUICK, is_read)
    check("quick: the slow file was still being read", home.ask("GET", f"/api/v1/parses/{slow}")[1].get("status") == "parsing")
    home.side.stop()


def names(program):
    """Names that are no text, as they come from other systems, with both programs."""
    found = {}
    for side, kit in (("Python", PYTHON), ("port", program)):
        place = Place()
        folder = os.fsencode(place.path) + b"/odd"
        os.mkdir(folder)
        for name in (b"b\xe9.pdf", b"c.pdf"):
            shutil.copy(os.fsencode(GOOD), folder + b"/" + name)
        out = os.fsencode(place.path) + b"/o\xe9"
        ends = []
        for words in ([folder + b"/b\xe9.pdf", b"-o", out + b".md"], [folder, b"-o", out], [folder + b"/b\xe9.pdf", folder + b"/none\xe9.pdf", b"--output=" + out + b"2"]):
            done = subprocess.run([os.fsencode(kit), b"parse", *words, b"--tier", b"flash"], env=place.env | {"PYTHONIOENCODING": "utf-8:surrogateescape", "MINERU_PDF_RENDER_TIMEOUT": "100"}, capture_output=True, timeout=100)
            ends.append((done.returncode, b"panicked" in done.stderr))
        places = [os.path.relpath(os.path.join(at, file), os.fsencode(place.path)) for at, _, files in os.walk(os.fsencode(place.path)) for file in files if b"/o\xe9" in os.path.join(at, file)]
        found[side] = ends, sorted(places)
    check(f"names: both write the same files, {len(found['Python'][1])}", found["Python"] == found["port"] and len(found["port"][1]) == 4, found)
    done = subprocess.run([os.fsencode(program), b"models", b"list", b"\xe9"], capture_output=True, timeout=20)
    check("names: other commands refuse them", done.returncode == 2 and b"panicked" not in done.stderr, done)
    # Python's scan ends there and finds none of what comes after.
    home = Home(program, place)
    scan = home.ask("POST", "/api/v1/scans", {"path": str(place.path / "odd")})[1]["id"]
    found = wait(lambda: (lambda now: now if now["status"] in ("done", "failed") else None)(home.ask("GET", f"/api/v1/scans/{scan}")[1]), 20) or {}
    check("names: a scan counts them as errors and goes on", (found.get("status"), found.get("files_new"), found.get("files_error")) == ("done", 1, 1), found)
    home.side.stop()


PARTS = (command, batch, servers, library, parent, folders, noexec, home, contacts, signals, memory, large, answers, quick, names)


def main(program, *names):
    subprocess.run(["ip", "link", "set", "lo", "up"], check=True)
    if has_network():
        raise SystemExit("a remote conversion is asked for, so this only runs without a network: unshare -rn")
    for part in PARTS:
        if not names or part.__name__ in names:
            try:
                part(str(Path(program).absolute()))
            except (Exception, SystemExit) as e:
                check(f"{part.__name__}: runs to its end", False, repr(e))
    print(f"{len(FAILED)} checks failed" if FAILED else "PASS")
    return bool(FAILED)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
