"""parity/robust.py <mineru-kit of the port> [<part>…]: files that crash PDFium, keep it busy
for ever or make it take all memory must fail alone, and what else is promised about the
port as a program. Python is only asked where it does the same.

Runs in a network of its own, as `contacts` has a document converted by the remote server,
which must never be reached:
    unshare -rn python parity/robust.py target/release/mineru-kit
Parts: `command`, `batch`, `servers`, `library` (the files in each of them), `parent` (no
process outlives the one that started it), `folders` (who can look into temporary ones),
`noexec`, `home` (rights of ~/.mineru, as in Python), `contacts` (which servers are asked),
`signals` (a second one ends a server at once)."""
import atexit, json, os, re, shutil, signal, socket, stat, subprocess, sys, tempfile, threading, time, zlib
from pathlib import Path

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
        found = wait(state, 90)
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
    def __init__(self, program, place, **more):
        from library import Side
        self.folder = place.path / "home"
        self.folder.mkdir()
        self.side = Side("port", self.folder / ".mineru", [program, "library-server"], None)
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


PARTS = (command, batch, servers, library, parent, folders, noexec, home, contacts, signals)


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
