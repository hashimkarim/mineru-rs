"""parity/api_server.py <mineru-kit of the port> [<tier>]: sends the same requests to
Python's `mineru-kit api-server` and to the port's, and compares the answers.

Runs in a network of its own, where a public address is on this computer:
    unshare -rn python parity/api_server.py target/release/mineru-kit
Texts of errors, times and random names are left out of the comparison."""
import atexit, hashlib, http.client, http.server, io, json, os, re, subprocess, sys, tempfile, threading, time, zipfile
from pathlib import Path

from PIL import Image

from meant import Meant, fault

PUBLIC = "93.184.216.34"
CORPORA = Path(os.environ["MINERU_RS_CORPORA"])
PDF = (CORPORA / "sub10/2503.04226_pg3.pdf").read_bytes()
PAGE = "<html><head><title>t</title></head><body><h1>Ä heading</h1><p>text <a href='b.html'>link</a></p></body></html>"
MAIL = ("MIME-Version: 1.0\r\nContent-Type: multipart/related; boundary=x\r\n\r\n--x\r\nContent-Type: text/html; charset=utf-8\r\n"
        "Content-Location: https://a.b/c.html\r\n\r\n" + PAGE + "\r\n--x--\r\n").encode()
sha = lambda data: hashlib.sha256(data).hexdigest()


class Files(http.server.BaseHTTPRequestHandler):
    """What tasks download."""
    def do_GET(self):
        files = {"/a.html": ("text/html; charset=latin-1", PAGE.encode("latin-1")), "/page": ("text/html", PAGE.encode()),
                 "/plain": ("text/plain", PAGE.encode()), "/a.pdf": ("application/pdf", PDF), "/empty.pdf": ("application/pdf", b"")}
        if self.path == "/moved.pdf":
            self.send_response(302)
            self.send_header("Location", "/a.pdf")
            self.end_headers()
            return
        kind, data = files.get(self.path, ("text/plain", None))
        self.send_response(404 if data is None else 200)
        self.send_header("Content-Type", kind)
        self.end_headers()
        self.wfile.write(data or b"")

    def log_message(self, *_):
        pass


def begin(command, port, log, env):
    """Starts a server that ends with this script, on a port that nobody has."""
    try:
        http.client.HTTPConnection("127.0.0.1", port, timeout=5).connect()
    except OSError:
        pass
    else:
        raise SystemExit(f"port {port} belongs to another program")
    process = subprocess.Popen(command, stdout=log, stderr=log, env=env)
    atexit.register(process.kill)
    return process


class Server:
    def __init__(self, command, port, options, env, name="api-server"):
        self.port, self.names, self.others = port, {}, []
        self.log = tempfile.TemporaryFile()
        command = [*command, name, "--port", str(port), *options]
        self.process = begin(command, port, self.log, os.environ | env)
        for _ in range(600):
            try:
                self.ask("GET", "/v1/health")
                return
            except OSError:
                time.sleep(0.1)
        raise SystemExit(f"the server does not start: {self.said()}")

    def has_read_twice(self):
        """Whether a file ended the process of the port that read it. None that is sent here should."""
        self.log.seek(0)
        return b"ended the process that read it" in self.log.read()

    def said(self):
        self.log.seek(0)
        return self.log.read().decode(errors="replace")[-3000:]

    def ask(self, method, path, body=None, headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=300)
        if isinstance(body, (dict, list)):
            body, headers = json.dumps(body), {"Content-Type": "application/json"} | (headers or {})
        connection.request(method, path, body, headers or {})
        answer = connection.getresponse()
        return answer.status, dict((name.lower(), value) for name, value in answer.getheaders()), answer.read()

    def close(self):
        self.process.terminate()
        return self.process.wait(60)

    def name(self, match):
        return self.names.setdefault(match[0], f"{match[0].split('_')[0].split('-')[0]}#{len(self.names)}")

    def plain(self, text):
        text = re.sub(r"(job_|file-)[0-9a-f]{24}", self.name, text)
        for number, other in enumerate(self.others):
            text = text.replace(other, f"OTHER{number}")
        return text.replace(f":{self.port}", ":PORT")


def contents(data):
    """The files in an archive, or the data."""
    if data[:4] == b"\x89PNG":
        # as `parity/compare.py` does: the pixels count, not how they are packed
        try:
            with Image.open(io.BytesIO(data)) as image:
                return image.mode, image.size, sha(image.tobytes())
        except OSError:
            return sha(data)
    if data[:2] != b"PK":
        return sha(data)
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        return [(name, contents(archive.read(name))) for name in archive.namelist()]


def shape(server, answer, is_binary):
    status, headers, body = answer
    kept = {name: headers.get(name) for name in ("content-type", "content-disposition", "content-range", "accept-ranges", "content-encoding", "location")}
    if is_binary and status < 400:
        return status, kept, contents(body)
    try:
        value = json.loads(body)
    except ValueError:
        return status, kept, body.decode(errors="replace")[:300]

    def clean(value, name=""):
        if isinstance(value, dict):
            return [(key, clean(item, key)) for key, item in value.items()]
        if isinstance(value, list):
            return [clean(item) for item in value]
        if value is not None and name in ("message", "created_at", "started_at", "finished_at", "expires_at", "duration_ms", "created", "start"):
            return type(value).__name__
        return server.plain(value) if isinstance(value, str) else value
    return status, kept, clean(value)


def as_json(body):
    try:
        return json.loads(body)
    except ValueError:
        return None


def upload(body, name="a.pdf", **more):
    return {"file_name": name, "bytes": len(body)} | more


def scenario(say, tier):
    """Sends requests with `say(what, method, path, body, headers)`."""
    for path in ("/v1/health", "/v1/models", "/v1/models/mineru-4.5.6", "/v1/models/x", "/v1/tiers", "/v1/usage", "/v1/files/x", "/v1/files/x/content",
                 "/v1/tasks/x", "/v1/tasks", "/", "/v1", "/v1/nothing", "/v1/health/x", "/v2/health"):
        say(path, "GET", path)
    say("post health", "POST", "/v1/health")
    say("delete task", "DELETE", "/v1/tasks/x")
    say("no task to cancel", "POST", "/v1/tasks/x/cancel")
    say("no task to send to", "PUT", "/v1/tasks/x/uploads/y", b"abc")

    one = [upload(b"abc")]
    bad = [None, [], {}, {"files": []}, {"files": None}, {"files": [1]}, {"files": {}}, {"files": one * 101}, {"files": one, "x": 1}, {"files": one, "tier": "x"},
           {"files": one, "tier": 1}, {"files": one, "ocr_mode": None}, {"files": one, "ocr_mode": "x"}, {"files": one, "page_range": None},
           {"files": one, "page_range": "3-1"}, {"files": one, "page_range": "0"}, {"files": one, "output_formats": []}, {"files": one, "output_formats": "default"},
           {"files": one, "output_formats": ["html", "pdf"]}, {"files": one, "output_formats": None}, {"files": [{"bytes": 1}]}, {"files": [{"file_name": "a.pdf"}]},
           {"files": one + [{"file_name": "a/b.pdf", "bytes": 1}]}, {"files": [{"file_name": "..", "bytes": 1}]}, {"files": [{"file_name": "", "bytes": 1}]},
           {"files": [{"file_name": "a\tb", "bytes": 1}]}, {"files": [{"file_name": "a" * 1025, "bytes": 1}]}, {"files": [{"file_name": "a.pdf", "bytes": 0}]},
           {"files": [{"file_name": "a.pdf", "bytes": 1.0}]}, {"files": [{"file_name": "a.pdf", "bytes": "1"}]}, {"files": [{"file_name": "a.pdf", "bytes": True}]},
           {"files": [upload(b"a", sha256sum="x")]}, {"files": [upload(b"a", sha256sum="A" * 64)]}, {"files": [upload(b"a", page_range="1~2")]},
           {"files": [upload(b"a", y=1, page_range=3)]}, {"files": [upload(b"a", y=1)], "z": 2}, {"files": [{"file_name": "a", "url": "x"}]},
           {"files": [{"file_name": "a", "url": "ftp://a/b"}]}, {"files": [{"file_name": "a", "url": "https://"}]}, {"files": [{"file_name": "a", "url": 1}]},
           {"files": one, "tier": "advanced"}]
    for body in bad:
        say(f"bad {json.dumps(body)[:90]}", "POST", "/v1/tasks", body if body is not None else b"null", {"Content-Type": "application/json"})
    say("no JSON", "POST", "/v1/tasks", b"{", {"Content-Type": "application/json"})
    say("no UTF-8", "POST", "/v1/tasks", b"\"\xff\"", {"Content-Type": "application/json"})
    say("a form", "POST", "/v1/tasks", b"a=1", {"Content-Type": "application/x-www-form-urlencoded"})
    say("a query", "POST", "/v1/tasks?tier=flash", {"files": one})
    for lease in ("-1", "3601", "x", "1.5"):
        say(f"lease {lease}", "POST", "/v1/tasks", {"files": one}, {"x-mineru-task-lease-seconds": lease})

    def task(what, body, files=(), headers=None, ranges=()):
        """Makes a task, sends its files, waits for its end and gets the results."""
        made = say(what, "POST", "/v1/tasks", body, headers)
        if "task_id" not in made:
            return made
        for entry, data in zip(made["files"], files):
            if data is not None:
                say(f"{what}: send", "PUT", f"/v1/tasks/{made['task_id']}/uploads/{entry['file_id']}", data, state_varies=True)
        for _ in range(1200):
            state = say(f"{what}: wait", "GET", f"/v1/tasks/{made['task_id']}", quiet=True)
            if state["status"] in ("completed", "partial", "failed", "canceled"):
                break
            time.sleep(0.05)
        state = say(f"{what}: end", "GET", f"/v1/tasks/{made['task_id']}")
        for entry in state["files"]:
            say(f"{what}: file", "GET", f"/v1/files/{entry['file_id']}", is_result=True)
            say(f"{what}: result", "GET", f"/v1/files/{entry['file_id']}/content", is_binary=True)
            for asked in ranges:
                say(f"{what}: {asked}", "GET", f"/v1/files/{entry['file_id']}/content", None, {"Range": asked}, is_part=True)
        say(f"{what}: cancel", "POST", f"/v1/tasks/{made['task_id']}/cancel")
        say(f"{what}: once more", "PUT", f"/v1/tasks/{made['task_id']}/uploads/{state['files'][0]['file_id']}", files[0] if files else b"a")
        return state

    every = ["bytes=0-9", "bytes=5-", "bytes=-7", "bytes=0-1,4-5", "bytes=0-1,1-5", "bytes=99999999-", "bytes=3-2", "bytes=x", "lines=1", "bytes"]
    page = PAGE.encode()
    task("a page", {"files": [upload(page, "Ä page.html")], "output_formats": ["html"]}, [page], ranges=every)
    task("formats", {"files": [upload(page, "a.htm")], "output_formats": ["html", "latex", "docx", "default", "html"]}, [page])
    task("Word", {"files": [upload(page, "a.shtml")], "output_formats": ["docx"]}, [page])
    task("known", {"files": [upload(page, "b.html", sha256sum=sha(page))]})
    task("known, wrong size", {"files": [upload(page + b"x", "b.html", sha256sum=sha(page))]})
    task("some fail", {"files": [upload(page, "a.html"), upload(b"xyz", "a.xyz"), upload(b"abc", "a.docx"), upload(b"abc", "docx"), upload(MAIL, "a.mhtml")]},
         [page, b"xyz", b"abc", b"abc", MAIL])
    task("flash", {"files": [upload(PDF)], "tier": "flash"}, [PDF])
    task("pages", {"files": [upload(PDF), upload(PDF, page_range="7")], "tier": "flash", "page_range": "1,1-3"}, [PDF, PDF])
    task("pages of a page", {"files": [upload(page, "a.html", page_range="all")]}, [page])
    if tier != "flash":
        task("usual tier", {"files": [upload(PDF), upload(page, "a.html")]}, [PDF, page])
        task("OCR", {"files": [upload(PDF)], "ocr_mode": "ocr", "tier": "basic", "output_formats": ["latex"]}, [PDF])
    web = f"http://{PUBLIC}"
    for name, url, more in [("a.html", "/a.html", {}), ("page", "/page", {}), ("plain", "/plain", {}), ("a.pdf", "/a.pdf", {"bytes": len(PDF), "sha256sum": sha(PDF)}),
                            ("a.pdf", "/a.pdf", {"bytes": 5}), ("a.pdf", "/a.pdf", {"sha256sum": "0" * 64}), ("a.pdf", "/empty.pdf", {}), ("a.pdf", "/moved.pdf", {}),
                            ("a.pdf", "/gone.pdf", {})]:
        task(f"web {url} {more}", {"files": [{"file_name": name, "url": web + url} | more], "tier": "flash"})
    for url in ("http://127.0.0.1:9/a.pdf", "http://localhost/a.pdf", "http://[::1]/a.pdf", "http://10.0.0.1/a.pdf", "http://no.such.host.invalid/a.pdf", "http://93.184.216.34:9/a.pdf"):
        task(f"web {url}", {"files": [{"file_name": "a.pdf", "url": url}], "tier": "flash"})

    made = say("wrong uploads", "POST", "/v1/tasks", {"files": [upload(b"abc", sha256sum="0" * 64), upload(b"abc", "b.pdf"), {"file_name": "c.html", "url": web + "/a.html"}]},
               {"x-mineru-task-lease-seconds": "60"})
    place = f"/v1/tasks/{made['task_id']}/uploads/"
    first, second, third = (entry["file_id"] for entry in made["files"])
    say("wrong hash", "PUT", place + first, b"abc")
    say("wrong size", "PUT", place + second, b"abcd")
    say("empty", "PUT", place + second, b"")
    say("unknown file", "PUT", place + "file-x", b"abc")
    say("to a web file", "PUT", place + third, b"abc")
    say("post an upload", "POST", place + first, b"abc")
    say("wrong lease", "PUT", place + first, b"abc", {"x-mineru-task-lease-seconds": "x"})
    for _ in range(100):
        if say("wait", "GET", f"/v1/tasks/{made['task_id']}", quiet=True)["files"][2]["status"] == "completed":
            break
        time.sleep(0.05)
    say("still waiting", "GET", f"/v1/tasks/{made['task_id']}")
    say("cancel", "POST", f"/v1/tasks/{made['task_id']}/cancel")
    say("after that", "GET", f"/v1/tasks/{made['task_id']}")
    say("too late", "PUT", place + first, b"abc")
    say("cancel again", "POST", f"/v1/tasks/{made['task_id']}/cancel")
    say("the result stays", "GET", f"/v1/files/{third}/content", is_binary=True)
    say("compressed", "GET", f"/v1/tasks/{made['task_id']}", None, {"Accept-Encoding": "gzip"}, is_packed=True)
    say("usage", "GET", "/v1/usage")
    say("openapi", "GET", "/openapi.json")


ENV = {"MINERU_MODEL_ONNX_DEVICE": "cpu", "MINERU_LOG__LEVEL": "error"}


def kits(program):
    return [str(Path(sys.executable).parent / "mineru-kit")], [program]


def compare(program, tier, options, run, meant):
    """Runs the requests that `run` sends against both parse servers."""
    return compare_servers([Server(kit, 18001 + at, ["--tier", tier, "--log-level", "error", *options], ENV) for at, kit in enumerate(kits(program))], run, meant)


def compare_servers(servers, run, meant, known=lambda what, status, kept, value: (what, status, kept, value)):
    """`meant` names the list of those that have to be errors. `known` takes away what is
    under "Deliberate differences" in docs/PORT.md."""
    sides, meant, broken = [], Meant(meant), 0
    for server in servers:
        found = []

        def say(what, method, path, body=None, headers=None, quiet=False, is_binary=False, is_result=False, is_part=False, is_packed=False, state_varies=False):
            # `x` in place of what the server named
            answer = server.ask(method, path, body, headers)
            if quiet:
                return json.loads(answer[2])
            if server is servers[0]:
                meant.note(server.plain(f"{what}: {method} {path}"), fault(answer[0], as_json(answer[2])))
            status, kept, value = shape(server, answer, is_binary or is_part or is_packed)
            if is_part and status == 206:
                # archives have the time in them; parts of a page are equal
                kept["content-type"] = kept["content-type"].partition("boundary")[0]
                value = len(answer[2])
            if is_packed:
                value = len(answer[2]) > 0
            if is_result and status == 200:
                size = ("bytes", "sha256sum")
                value = [(name, item if name not in size or not str(dict(value)["file_name"]).endswith((".zip", ".docx")) else "") for name, item in value]
            if state_varies and status == 200:
                value = [item for item in value if item[0] != "status"]
            found.append(known(what, status, kept, value))
            try:
                return json.loads(answer[2])
            except ValueError:
                return {}
        say.server = server
        try:
            run(say)
        except Exception as e:
            broken += 1
            print(f"DIFFERS the requests end with {type(e).__name__}: {e}\n{server.said()}")
        sides.append(found)
    ends = [server.close() for server in servers]
    differ = 0
    for one, two in zip(*sides):
        if one != two:
            differ += 1
            if differ < 25:
                if one[1:3] == two[1:3] and isinstance(one[3], list) and isinstance(two[3], list):
                    # only what differs
                    one, two = ((one[0], [item for item in a[3] if item not in b[3]]) for a, b in ((one, two), (two, one)))
                print("DIFFERS", one[0], *(f"\n   {side}: {str(answer[1:])[:900]}" for side, answer in (("Python", one), ("port  ", two))))
    differ += abs(len(sides[0]) - len(sides[1])) + broken
    if any(server.has_read_twice() for server in servers):
        print("DIFFERS a file ended the process that read it")
        differ += 1
    print(f"{len(sides[0]) - differ} of {len(sides[0])} answers equal; the servers ended with {ends}")
    return differ + meant.finish()


def open_web():
    """Files at an address that counts as public."""
    subprocess.run(["ip", "link", "set", "lo", "up"], check=True)
    subprocess.run(["ip", "addr", "add", f"{PUBLIC}/32", "dev", "lo"], check=True)
    web = http.server.ThreadingHTTPServer((PUBLIC, 80), Files)
    threading.Thread(target=web.serve_forever, daemon=True).start()


def main(program, tier="flash"):
    """`tier` is the best one that the servers offer."""
    open_web()
    differ = compare(program, tier, ["--allow-http-source"], lambda say: scenario(say, tier), f"api_server-{tier}")

    def locked(say):
        for path in ("/v1/health", "/v1/models", "/v1/models/x", "/v1/tiers", "/v1/usage", "/v1/files/x", "/v1/tasks/x", "/nothing", "/openapi.json"):
            say(path, "GET", path)
        for key in ("secret", "Secret", "secret "):
            say(f"key {key!r}", "GET", "/v1/usage", None, {"Authorization": f"Bearer {key}"})
        say("key alone", "GET", "/v1/usage", None, {"Authorization": "secret"})
        say("no HTTP", "POST", "/v1/tasks", {"files": [{"file_name": "a.pdf", "url": "http://a.b/c"}]}, {"Authorization": "Bearer secret"})
        say("behind another", "POST", "/v1/tasks", {"files": [upload(b"abc")]}, {"Authorization": "Bearer secret", "Host": "a.b", "X-Forwarded-Proto": "https"})
    differ += compare(program, "flash", ["--api-key", "secret", "--retention-seconds", "0"], locked, "api_server-locked")
    print("FAIL" if differ else "PASS")
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
