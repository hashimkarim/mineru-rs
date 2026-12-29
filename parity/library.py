"""parity/library.py <mineru-kit of the port> [<part>…]: does the same with Python's document
library and with the port's, each in a home of its own, and compares what they say.

Runs in a network of its own, so that neither reaches a server:
    unshare -rn python parity/library.py target/release/mineru-kit
Parts: `api` (requests to both servers), `cli` (the commands of both programs), `swap`
(each reads the home that the other left), `managed` (with the parse server that the
library starts). Times, process numbers and the homes themselves are masked."""
import http.client, json, os, re, shutil, signal, socket, subprocess, sys, tempfile, time
from pathlib import Path
from urllib.parse import quote

from meant import Meant, fault

PARTS = ("api", "swap", "cli", "managed")
CORPORA = Path(os.environ["MINERU_RS_CORPORA"])
MODELS = Path(os.environ["MINERU_HOME"], "models")
KEEP = bool(os.environ.get("KEEP"))
TIMES = re.compile(r"(_at|_mtime_ms|mtime|_mtime|_time|_seconds|duration_ms)$")
OWN = {"pid", "server_id", "python_version", "recent_logs", "app_logs", "access_logs", "stdout_logs", "stderr_logs",
       "parse_server_stdout_logs", "parse_server_stderr_logs", "sqlite_size_bytes", "sqlite_wal_size_bytes", "managed_pid",
       "installation_id", "error_msg"}


class Unix(http.client.HTTPConnection):
    def __init__(self, path):
        super().__init__("mineru", timeout=120)
        self.path = path

    def connect(self):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(120)
        self.sock.connect(self.path)


class Side:
    def __init__(self, name, home, words, command):
        self.name, self.home, self.words, self.command = name, home, words, command
        home.mkdir(exist_ok=True)
        if not (home / "models").exists():
            (home / "models").symlink_to(MODELS)
        self.env = {**os.environ, "HOME": str(home.parent), "MINERU_HOME": str(home), "MINERU_MODEL_ONNX_DEVICE": "cpu",
                    "MINERU_TELEMETRY_DISABLED": "1", "LC_ALL": "C.UTF-8", "LANG": "en_US.UTF-8", "COLUMNS": "80",
                    "MINERU_UPDATE_CHECK_ENABLED": "false", "NO_COLOR": "1",
                    # so that both number everything in the same order
                    "MINERU_DOCLIB_INGEST_WORKERS": "1"}
        self.env.pop("MINERU_DATA_DIR", None)
        self.process = None

    def start(self):
        log = open(self.home / "own.log", "ab")
        self.process = subprocess.Popen(self.words, env=self.env, stdout=log, stderr=log, start_new_session=True)
        for _ in range(600):
            if self.process.poll() is not None:
                break
            try:
                if self.ask("GET", "/api/v1/server/status")[0] == 200:
                    return self
            except OSError:
                pass
            time.sleep(0.1)
        raise SystemExit(f"{self.name} does not start; see {log.name}")

    def token(self):
        text = (self.home / "config.yaml").read_text()
        return re.search(r"token: *['\"]?([\w.~+/=-]+)", text)[1]

    def ask(self, method, path, body=None, headers=None):
        connection = Unix(str(self.home / "doclib.sock"))
        headers = {"Authorization": f"Bearer {self.token()}"} if headers is None else headers
        data = None if body is None else body if isinstance(body, bytes) else json.dumps(body).encode()
        if data is not None and "Content-Type" not in headers:
            headers = {**headers, "Content-Type": "application/json"}
        connection.request(method, path, data, headers)
        answer = connection.getresponse()
        text = answer.read()
        connection.close()
        try:
            return answer.status, json.loads(text)
        except ValueError:
            return answer.status, text.decode("utf-8", "replace")

    def stop(self):
        self.process.send_signal(signal.SIGTERM)
        try:
            self.process.wait(30)
        except subprocess.TimeoutExpired:
            print(f"{self.name} does not end")
            os.killpg(self.process.pid, signal.SIGKILL)

    def check_readers(self):
        """None of these files should end the process of the port that reads it."""
        logs = [path for path in self.home.rglob("*") if path.suffix == ".log" and b"ended the process that read it" in path.read_bytes()]
        if logs:
            raise SystemExit(f"a file ended the process that read it: {logs}")

    def masked(self, value, key=""):
        if isinstance(value, dict):
            return {name: "…" if name in OWN else self.masked(item, name) for name, item in value.items()}
        if isinstance(value, list):
            return [self.masked(item, key) for item in value]
        if TIMES.search(key) and isinstance(value, (int, float)):
            return "time"
        if isinstance(value, str):
            return self.text(value)
        return value

    def text(self, value):
        value = value.replace(str(self.home), "<home>")
        value = re.sub(r"(read-assets/\w+)-\d{13}\.", r"\1-TIME.", value)
        return re.sub(r"\b\d+[smhd] ago", "<age>", re.sub(r"\(PID \d+\)|reported PID \d+", "<pid>", value))


def first_difference(a, b, path=""):
    if isinstance(a, dict) and isinstance(b, dict):
        if list(a) != list(b):
            return f"{path}: names {list(a)} / {list(b)}"
        for key in a:
            if a[key] != b[key]:
                return first_difference(a[key], b[key], f"{path}.{key}")
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for at, (x, y) in enumerate(zip(a, b)):
            if x != y:
                return first_difference(x, y, f"{path}[{at}]")
    return f"{path}: {str(a)[:300]!r} / {str(b)[:300]!r}"


class Compare:
    def __init__(self, sides, part, root):
        self.sides, self.count, self.differ = sides, 0, 0
        self.meant, self.root = Meant(f"library-{part}"), str(root)

    def expect(self, what, error):
        """Notes whether Python's answer is an error, under a name without what is new in each run."""
        what = what.replace(self.root, "ROOT").replace(quoted(self.root), "ROOT")
        # The number of a folder that is followed is made from its path.
        self.meant.note(re.sub(r"\b\d{15,}\b", "NUMBER", what), error)

    def note(self, what, results, shown):
        self.count += 1
        if results[0] != results[1]:
            self.differ += 1
            print(f"DIFFERENT {what}\n    {shown(*results)}"[:900], flush=True)

    def ask(self, method, path, body=None, headers=None, keep=None):
        answers = [side.ask(method, "/api/v1" + path, body, headers) for side in self.sides]
        self.expect(f"{method} {path}{' ' + json.dumps(body, ensure_ascii=False) if body is not None else ''}{' as ' + str(headers) if headers is not None else ''}", fault(*answers[0]))
        results = []
        for side, (status, value) in zip(self.sides, answers):
            value = side.masked(value)
            if status == 422:
                value = sorted((item["loc"][:2] for item in value["detail"]), key=str)
                value = [loc[:1] if loc[0] == "body" else loc for loc in value][:1]
            elif status >= 400 and isinstance(value, dict) and isinstance(value.get("error"), dict):
                value["error"].pop("message")  # texts need not be the same
            if keep and isinstance(value, dict):
                value = keep(value)
            if path.startswith("/parses") and isinstance(value, dict) and "parses" in value and value["total"] <= value["limit"]:
                value["parses"].sort(key=lambda item: item["id"])  # they are sorted by times, which may be the same
            results.append((status, value))
        self.note(f"{method} {path} {str(body)[:120] if body is not None else ''}", results,
                  lambda a, b: f"{a[0]} / {b[0]}  {first_difference(a[1], b[1])}")
        return answers

    def settle(self):
        """Waits until neither has work."""
        for side in self.sides:
            for _ in range(1200):
                status = side.ask("GET", "/api/v1/server/status")[1]
                parsing = side.ask("GET", "/api/v1/parses?status=parsing")[1]["total"]
                if not (status["active_scan_count"] or status["ingest_queue_length"] or status["parse_queue_length"] or parsing):
                    break
                time.sleep(0.1)
            else:
                print(f"{side.name} does not finish its work")

    def run(self, *words, input_=None):
        results = []
        for side in self.sides:
            done = subprocess.run([*side.command, *words], env=side.env, capture_output=True, text=True, timeout=300)
            errors = re.sub(r"\s+", " ", side.text(done.stderr)).strip()
            output = side.text(done.stdout)
            if "--json" in words and output.strip():
                output = side.masked(json.loads(output))
                if isinstance(output, dict) and isinstance(output.get("error"), dict):
                    output["error"].pop("message")
                if words[:2] == ("list", "parses"):
                    output["parses"].sort(key=lambda item: item["id"])  # as in `ask`
                results.append((done.returncode, output, errors))
            else:
                if words in (("list", "files"), ("list", "docs"), ("list", "parses")):
                    output = "\n".join(sorted(output.split("\n")))  # as in `ask`
                results.append((done.returncode, output, errors if done.returncode != 2 else ""))
        self.expect("mineru " + " ".join(words), f"exit code {results[0][0]}" if results[0][0] else "")
        self.note("mineru " + " ".join(words)[:200], results, lambda a, b: f"{a[0]} / {b[0]}  {first_difference(list(a[1:]), list(b[1:]))}")
        return results


def drawing(width, height):
    """A PDF of one small page: words, and a field of a form that is filled in."""
    shown = b"BT /F 9 Tf 5 5 Td (Words) Tj ET"
    field = b"0.8 0.9 1 rg 0 0 60 14 re f 0 g BT /F 9 Tf 2 4 Td (filled in) Tj ET"
    font = b"<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>"
    objects = [b"<</Type/Catalog/Pages 2 0 R/AcroForm<</Fields[5 0 R]/DA(/F 9 Tf)/DR %b>>>>" % font, b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 %g %g]/Contents 4 0 R/Annots[5 0 R]/Resources %b>>" % (width, height, font),
               b"<</Length %d>>stream\n%b\nendstream" % (len(shown), shown),
               b"<</Type/Annot/Subtype/Widget/FT/Tx/T(name)/V(filled in)/F 4/P 3 0 R/Rect[%g %g %g %g]/AP<</N 6 0 R>>>>" % (width / 8, height / 2, width / 8 + 60, height / 2 + 14),
               b"<</Type/XObject/Subtype/Form/BBox[0 0 60 14]/Resources %b/Length %d>>stream\n%b\nendstream" % (font, len(field), field)]
    data, places = b"%PDF-1.7\n", []
    for number, item in enumerate(objects, 1):
        places.append(len(data))
        data += b"%d 0 obj\n%b\nendobj\n" % (number, item)
    table = b"".join(b"%010d 00000 n \n" % place for place in places)
    return data + b"xref\n0 7\n0000000000 65535 f \n%btrailer<</Size 7/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % (table, len(data))


def files(folder):
    """A folder with one file of many kinds."""
    kinds = {}
    for name in ("sub10", "docs-small", "office-sample", "html-sample", "images"):
        for path in sorted((CORPORA / name).rglob("*")):
            kind = path.suffix.lower()
            if path.is_file() and path.stat().st_size < 3_000_000 and len(kinds.setdefault((name, kind), [])) < 2:
                kinds[name, kind].append(path)
    (folder / "below").mkdir(parents=True)
    for (name, kind), paths in kinds.items():
        for path in paths:
            shutil.copy(path, folder / ("below" if name == "images" else ".") / path.name.replace(" ", "_"))
    (folder / "notes.txt").write_text("Plain words about databases and 数据库 systems.\nSecond line\n" * 20)
    (folder / "readme.md").write_text("# Title of notes\n\nSome *text* about tables.\n")
    (folder / "same.txt").write_text("Plain words about databases and 数据库 systems.\nSecond line\n" * 20)
    (folder / "empty.txt").write_text("")
    for name, size in {"y-form.pdf": (300, 200), "y-tiny.pdf": (40, 25), "y-uneven.pdf": (333.3, 177.7)}.items():
        (folder / name).write_bytes(drawing(*size))
    (folder / "broken.pdf").write_text("not a PDF")
    (folder / "unknown.xyz").write_text("nothing")
    return folder


def quoted(text):
    return quote(str(text), safe="")


def requests(compare, folder):
    ask = compare.ask
    pdfs = sorted(folder.glob("*.pdf"))
    good = [path for path in pdfs if path.name != "broken.pdf"]
    # Who may ask, and what there is
    for headers in ({}, {"Authorization": "Bearer x"}, {"Authorization": "Basic x"}):
        ask("GET", "/server/status", headers=headers)
        ask("GET", "/nothing", headers=headers)
    for method, path in (("GET", "/nothing"), ("PUT", "/parses"), ("DELETE", "/docs/x"), ("POST", "/docs"), ("GET", "/invalidate"), ("GET", "/forget")):
        ask(method, path)
    # Rules before anything is there
    for body in ({"pattern": "*.xyz"}, {"pattern": "**/below/*.jpg", "priority": 3, "name": "pictures"}, {"pattern": "*.xyz"}, {}, {"pattern": ""}, {"pattern": 3}):
        ask("POST", "/exclude-rules", body)
    ask("GET", "/exclude-rules")
    for body in ({"pattern": "*.pdf", "tier": "flash", "page_range": "1-3", "name": "x"}, {"pattern": "*.docx", "remote": True}, {"pattern": "*.pdf", "tier": "best"},
                 {"pattern": "a", "page_range": "x"}, {"pattern": "a/*", "tier": "basic", "priority": -1}, {"pattern": "~/b/*"}):
        ask("POST", "/parsing-rules", body)
    ask("GET", "/parsing-rules")
    for number in (3, 77, "x"):
        ask("DELETE", f"/parsing-rules/{number}")
        ask("DELETE", f"/exclude-rules/{number}")
    for number in (1, 2, 4):
        ask("DELETE", f"/parsing-rules/{number}")
    # Files that are not known yet
    for path in (folder / "notes.txt", good[0], folder / "missing.pdf", folder, "", "relative.pdf"):
        ask("GET", f"/files/by-path?path={quoted(path)}")
        ask("GET", f"/docs/by-path?path={quoted(path)}")
    ask("GET", "/files/by-path")
    # Scans
    for body in ({"path": str(folder / "missing")}, {"path": ""}, {}, {"path": str(folder), "kind": "x"}, {"path": str(folder / "notes.txt")}, {"path": str(folder)},
                 {"path": str(folder / "unknown.xyz")}):
        ask("POST", "/scans", body)
        compare.settle()
    for query in ("", "?limit=1", "?limit=0", "?limit=-3", "?limit=1000&offset=1", "?status=done", "?status=x", "?kind=manual", "?watch_id=1", "?limit=x"):
        ask("GET", "/scans" + query)
    for number in (1, 2, 99, "x"):
        ask("GET", f"/scans/{number}")
    by_path = lambda value: {**value, "files": sorted(value["files"], key=lambda item: item["path"])}
    ask("GET", "/files?limit=200", keep=lambda value: {**value, "files": sorted(({**item, "id": 0} for item in value["files"]), key=lambda item: item["path"])})
    for query in ("?ext=pdf", "?ext=.PDF", "?status=deleted", "?status=x", "?watch_id=4"):
        ask("GET", "/files" + query, keep=lambda value: {**value, "files": sorted(({**item, "id": 0} for item in value["files"]), key=lambda item: item["path"])})
    ask("GET", "/docs?limit=200", keep=lambda value: {**value, "docs": sorted(value["docs"], key=lambda item: item["sha256"])})
    for query in ("?file_type=pdf", "?file_type=text", "?file_type=x"):
        ask("GET", "/docs" + query, keep=lambda value: {**value, "docs": sorted(value["docs"], key=lambda item: item["sha256"])})
    known = compare.sides[0].ask("GET", "/api/v1/docs?limit=200")[1]["docs"]
    for doc in known[:6]:
        ask("GET", f"/docs/{doc['short_id']}")
        ask("GET", f"/docs/{doc['sha256']}?expand_files=true")
    ask("GET", "/docs/nothing")
    everything = sorted(path for path in folder.rglob("*") if path.is_file())
    for path in everything:
        ask("GET", f"/files/by-path?path={quoted(path)}", keep=lambda value: {**value, "file": {**(value.get("file") or {}), "id": 0}})
    # Reading with flash, which needs no server
    first = []
    for path in everything:
        for body in ({"path": str(path), "tier": "flash"},):
            answers = ask("POST", "/parses", body, keep=lambda value: {**value, **{name: len(value.get(name) or []) for name in ("wait_parse_ids", "created_parse_ids", "reused_parse_ids")}})
        compare.settle()
        answers = ask("POST", "/parses", {"path": str(path), "tier": "flash"}, keep=lambda value: {**value, **{name: len(value.get(name) or []) for name in ("wait_parse_ids", "created_parse_ids", "reused_parse_ids")}})
        if answers[0][0] == 200:
            first.append((path, answers[0][1]))
    for path, receipt in first:
        name = receipt["sha256"]
        ask("GET", f"/parses?doc_ref={name}")
        for query in ("tier=flash", "tier=flash&limit=200", "tier=flash&no_marker=true", "tier=flash&page_range=1", "tier=flash&page_range=2-r1&limit=1500", "tier=flash&page_range=99",
                      "tier=basic", "tier=x", "", "tier=flash&format=html", "tier=flash&after=zz", "tier=flash&limit=0", "tier=flash&limit=-1"):
            answers = ask("GET", f"/docs/{name}/content?{query}")
            for _ in range(4):  # as the answer says to go on
                following = answers[0][1].get("next_request") if isinstance(answers[0][1], dict) else None
                if not following or "limit" not in query:
                    break
                more = "".join(f"&{key}={quoted(following[key])}" for key in ("page_range", "after") if following.get(key))
                answers = ask("GET", f"/docs/{name}/content?tier=flash&limit=1500{more}")
        for place in ("", "/tier:flash", "/tier:flash/page:1", "/tier:flash/page:1/block:1", "/tier:flash/page:1/block:2", "/page:1", "/page:1/block:2",
                      # these are none, or there is nothing at them
                      "/tier:flash/page:1-2", "/tier:flash/page:all", "/tier:flash/page:r1", "/tier:flash/page:1,2", "/tier:flash/page:1/block:999", "/tier:flash/page:999",
                      "/tier:basic/page:1", "/x", "/tier:flash/page:1/block:1/c", "/flash/p1", "/flash/p1/b1"):
            for more in ("", "&context=1", "&limit=300&no_marker=true"):
                ask("GET", f"/content?locator={quoted('doc:' + receipt['short_id'] + place)}{more}")
    for place in ("", "x", "doc:", "doc:zzz/tier:flash/page:1", "file:/a"):
        ask("GET", f"/content?locator={quoted(place)}")
    # Orders
    pdf = str(good[0])
    for body in ({"path": pdf, "tier": "flash", "page_range": "1"}, {"path": pdf, "tier": "flash", "page_range": "all"}, {"path": pdf, "tier": "flash", "page_range": "r1"},
                 {"path": pdf, "tier": "flash", "page_range": "0"}, {"path": pdf, "tier": "flash", "page_range": "x"}, {"path": pdf, "tier": "flash", "page_range": "500"},
                 {"path": pdf, "tier": "flash", "force": True}, {"path": pdf}, {"path": pdf, "tier": "basic"}, {"path": pdf, "tier": "advanced"}, {"path": pdf, "tier": "x"},
                 {"path": pdf, "remote": True}, {"path": pdf, "tier": "flash", "remote": True}, {"path": pdf, "tier": "flash", "coordinate_page_count": 3},
                 {"path": pdf, "tier": "flash", "coordinate_page_count": 0}, {"path": str(folder)}, {"path": str(folder / "missing.pdf")}, {"path": ""}, {}):
        ask("POST", "/parses", body)
        compare.settle()
    for query in ("", "?limit=2", "?status=done", "?status=failed", "?status=x", "?tier=flash&limit=3", "?include_superseded=true", f"?doc_ref={first[0][1]['sha256']}&page_range=1",
                  "?doc_ref=zzz", "?page_range=1", "?offset=5&limit=5"):
        ask("GET", "/parses" + query)
    ask("GET", "/parses", [1, 2, 3])
    ask("GET", "/parses", ["x"])
    for number in (1, 2, 5, 999, "x"):
        ask("GET", f"/parses/{number}")
    # Pictures of places
    for path, receipt in first:
        if path.suffix in (".pdf", ".jpg", ".png", ".gif", ".webp", ".bmp", ".docx"):
            for place in ("/tier:flash/page:1", "/tier:flash/page:1/block:1", "/tier:flash/page:1/block:2", "/tier:flash/page:1/block:999"):
                for kind in ("jpeg", "png"):
                    answers = ask("GET", f"/content?locator={quoted('doc:' + receipt['short_id'] + place)}&format=image&image_format={kind}",
                                  # the two pack PNG files with other libraries
                                  keep=lambda value: {**value, "asset": {**value["asset"], "size_bytes": ""}} if kind == "png" and value.get("asset") else value)
                    assets = [answer[1].get("asset") for answer in answers if answer[0] == 200]
                    if len(assets) == 2 and all(assets):
                        data = [Path(asset["path"]).read_bytes() for asset in assets]
                        sizes = [asset["size_bytes"] == len(item) for asset, item in zip(assets, data)]
                        compare.note(f"size of the picture {path.name} {place} {kind}", [(True, True), tuple(sizes)], lambda a, b: f"as the file's: {b}")
                        if kind == "png":
                            data = [pixels(item) for item in data]
                        compare.note(f"picture {path.name} {place} {kind}", data, lambda a, b: f"{len(a)} / {len(b)} bytes")
    # Search
    words = ("the", "database", "数据库", "数据", "tables", '"plain words"', "and", "a", "", "x*", "NOT", "title of", "Second line", "systems databases", "zzzz", "e-mail", "1", "表格")
    for word in words:
        for more in ("", "&limit=3", "&tier=flash", "&min_tier=basic", "&file_type=pdf", "&offset=2", "&limit=0"):
            ask("GET", f"/search?query={quoted(word)}{more}")
    for word in ("pdf", "notes", "below", "%", "_", "", "READ", "no"):
        for more in ("", "&ext=pdf", "&limit=2&offset=1"):
            ask("GET", f"/find?query={quoted(word)}{more}")
    ask("GET", "/search")
    # Export
    for path, receipt in first[:4]:
        for number, more in enumerate(({}, {"page_range": "1"}, {"no_marker": True}, {"format": "html"}, {"tier": "basic"}, {"page_range": "x"})):
            outputs = []
            for side in compare.sides:
                output = side.home / f"out{number}.md"
                status, value = side.ask("POST", f"/api/v1/docs/{receipt['sha256']}/exports", {"tier": "flash", "output": str(output), **more})
                if side is compare.sides[0]:
                    compare.expect(f"export {path.name} {more}", fault(status, value))
                if isinstance(value, dict) and "error" in value:
                    value["error"].pop("message")
                outputs.append((status, side.masked(value), output.read_text() if output.exists() else None))
                output.unlink(missing_ok=True)
            compare.note(f"export {path.name} {more}", outputs, lambda a, b: first_difference(list(a), list(b)))
    # Settings
    for key in ("parse_server.local.mode", "parse_server.local.managed_tier", "parse_server.remote.api_key", "parse_server.remote.url", "parse_server.local.self_hosted_url", "x"):
        ask("GET", f"/configs/{key}")
    for key, value in (("parse_server.local.mode", "x"), ("parse_server.local.managed_tier", "flash"), ("parse_server.local.managed_tier", "basic"), ("parse_server.remote.api_key", "secret-key-123"),
                       ("parse_server.remote.url", "ftp://x"), ("parse_server.remote.url", "http://127.0.0.1:9/api"), ("x", "1"), ("parse_server.local.self_hosted_url", "http://127.0.0.1:9")):
        ask("PUT", f"/configs/{key}", {"value": value})
    ask("PUT", "/configs/parse_server.remote.url", {})
    ask("GET", "/configs")
    ask("GET", "/remote-usage")
    ask("PUT", "/configs/parse_server.local.mode", {"value": "self_hosted"})
    ask("POST", "/parses", {"path": pdf, "tier": "basic"})
    compare.settle()
    ask("POST", "/parses", {"path": pdf})
    compare.settle()
    for key in ("parse_server.local.mode", "parse_server.local.managed_tier", "parse_server.remote.api_key", "parse_server.remote.url", "parse_server.local.self_hosted_url", "x"):
        ask("DELETE", f"/configs/{key}")
    ask("DELETE", "/configs/parse_server.local.mode")
    # Results that are given up
    for body in ({"path": pdf}, {"path": pdf, "tier": "flash"}, {"doc_ref": first[1][1]["sha256"], "tier": "flash"}, {"doc_ref": "zz"}, {}, {"path": str(folder / "notes.txt")},
                 {"path": str(folder / "missing.pdf")}, {"target": "x", "path": pdf}, {"path": pdf, "tier": "x"}):
        ask("POST", "/invalidate", body)
    # Folders that are followed
    for body in ({"path": str(folder / "below"), "label": "pictures"}, {"path": str(folder / "below")}, {"path": str(folder), "removable": True}, {"path": str(folder / "missing")},
                 {"path": str(folder / "notes.txt")}, {"path": ""}, {}):
        ask("POST", "/watches", body)
        compare.settle()
    watch = ask("GET", "/watches")[0][1]["watches"][0]["id"]
    time.sleep(2)
    (folder / "below" / "new.txt").write_text("A new file about whales.")
    (folder / "readme.md").write_text("# Other title\n\nNow about birds.\n")
    (folder / "same.txt").unlink()
    time.sleep(6)
    compare.settle()
    for name in ("below/new.txt", "readme.md", "same.txt"):
        ask("GET", f"/files/by-path?path={quoted(folder / name)}", keep=lambda value: {**value, "file": {**(value.get("file") or {}), "id": 0}})
    for word in ("whales", "birds", "tables", "database"):
        ask("GET", f"/search?query={word}")
    for query in (f"/scans?watch_id={watch}", f"/files?watch_id={watch}"):
        ask("GET", query, keep=lambda value: {"total": value["total"]} if "scans" in value else {**value, "files": sorted(({**item, "id": 0} for item in value["files"]), key=lambda item: item["path"])})
    for number in (watch, watch, 1, "x"):
        ask("DELETE", f"/watches/{number}")
    ask("GET", "/watches")
    # The last one stays, for `swap`.
    ask("POST", "/watches", {"path": str(folder), "removable": True, "label": "all"})
    compare.settle()
    ask("GET", "/watches")
    ask("GET", "/server/status", keep=lambda value: {name: item for name, item in value.items() if name not in ("recent_scans", "watch_stats", "parse_server", "watches")})
    ask("GET", "/server/status", keep=lambda value: {"local": value["parse_server"]["local"], "remote": {**value["parse_server"]["remote"], "error_msg": ""}})
    # What is cleaned up
    ask("GET", "/telemetry/status", keep=lambda value: {"names": list(value)})
    ask("POST", "/telemetry/actions/x", {})
    ask("POST", "/observations", {"observations": []})
    for body in ({"dry_run": True}, {"dry_run": False}, {}):
        ask("POST", "/cleanup/deleted-files", body)
        ask("POST", "/cleanup/orphan-docs", body)
    ask("POST", "/cleanup/temp", {})
    ask("POST", "/cleanup/temp", {"older_than_days": 0}, keep=lambda value: {})
    ask("POST", "/cleanup/temp", {"older_than_days": "x"})
    for body in ({"path": str(folder / "notes.txt")}, {"path": str(folder / "notes.txt"), "dry_run": False}, {"path": str(folder / "below")}, {"path": str(folder / "zz")}, {"path": ""}, {}):
        ask("POST", "/forget", body)
    return first


def pixels(data):
    import io
    from PIL import Image
    image = Image.open(io.BytesIO(data))
    return str(image.size).encode() + image.convert("RGBA").tobytes()


def swap(compare, first):
    """Both read what they find in the home that they were given."""
    ask = compare.ask
    compare.settle()  # the folders are looked at after a start
    for path, receipt in first:
        name = receipt["sha256"]
        ask("GET", f"/docs/{name}/content?tier=flash")
        ask("GET", f"/docs/{name}/content?tier=flash&page_range=2-r1&limit=1500")
        ask("GET", f"/content?locator={quoted('doc:' + receipt['short_id'] + '/tier:flash/page:1/block:1')}")
    for word in ("the", "database", "whales", "birds"):
        ask("GET", f"/search?query={word}")
    ask("GET", "/files?limit=200", keep=lambda value: {**value, "files": sorted(({**item, "id": 0} for item in value["files"]), key=lambda item: item["path"])})
    ask("GET", "/configs")
    ask("GET", "/watches")


def commands(compare, folder):
    run = compare.run
    pdfs = [path for path in sorted(folder.glob("*.pdf")) if path.name != "broken.pdf"]
    pdf, office = str(pdfs[0]), str(sorted(folder.glob("*.docx"))[0])
    run("server", "status", "--json")
    for words in (["server", "start"], ["server", "start"], ["server", "status", "--json"]):
        if words[-1] != "--json":
            run(*words)
    run("scan", str(folder))
    run("scan", str(folder), "--json")
    run("scan", str(folder / "missing"))
    compare.settle()
    for name in ("files", "docs", "scans", "parses"):
        run("list", name)
        run("list", name, "--json") if name not in ("files", "docs") else None
    for path in (pdf, office, str(folder / "notes.txt"), str(folder / "broken.pdf"), str(folder / "missing.pdf")):
        for more in ([], ["--json"], ["--limit", "500"], ["-p", "1"], ["--no-marker"], ["-p", "x"], ["-p", "77"], ["-o", str(folder / "out" / "x.md")], ["-f", "html"], ["--remote", "--no-wait"]):
            run("parse", path, "--tier", "flash", *more)
    run("parse", pdf)
    run("parse", pdf, "--tier", "basic", "--json")
    for path in (pdf, office, str(folder / "notes.txt"), str(folder / "missing.pdf")):
        run("show", "file", path)
        run("show", "file", path, "--json")
        run("invalidate", path, "--tier", "flash")
        run("invalidate", path)
    docs = [side.ask("GET", "/api/v1/docs?limit=200")[1]["docs"] for side in compare.sides][0]
    for doc in docs[:4]:
        run("show", "doc", doc["short_id"])
        for place in ("/tier:flash/page:1", "/tier:flash/page:1/block:1", "", "/tier:flash/page:99"):
            run("read", f"doc:{doc['short_id']}{place}")
            run("read", f"doc:{doc['short_id']}{place}", "--json", "--limit", "300")
            run("read", f"doc:{doc['short_id']}{place}", "--limit", "300")
        run("read", f"doc:{doc['short_id']}/tier:flash/page:1", "-f", "image", "-o", str(folder / "x.gif"))
        run("read", f"doc:{doc['short_id']}/tier:flash/page:1", "-f", "image", "-o", str(folder / "x.png"))
        run("read", f"doc:{doc['short_id']}/tier:flash/page:1", "-o", str(folder / "x.md"))
    for number in ("1", "2", "99"):
        run("show", "parse", number)
        run("show", "scan", number)
    for word in ("the", "数据库", "zzzz", "database"):
        run("search", word)
        run("search", word, "--json", "-n", "2")
        run("find", word)
    run("find", "pdf")
    for words in (["config", "show"], ["config", "get", "parse_server.local.mode"], ["config", "get", "x"], ["config", "set", "parse_server.remote.url", "http://127.0.0.1:9/api"], ["config", "set", "x", "1"],
                  ["config", "show"], ["config", "unset", "parse_server.remote.url"], ["config", "unset", "parse_server.remote.url"], ["config", "exclude-rules", "list"],
                  ["config", "exclude-rules", "add", "*.tmp", "--priority", "4"], ["config", "exclude-rules", "list"], ["config", "exclude-rules", "remove", "1"], ["config", "exclude-rules", "remove", "1"],
                  ["config", "parsing-rules", "list"], ["config", "parsing-rules", "add", "*.pdf", "--tier", "flash", "--pages", "1-2", "--name", "n"], ["config", "parsing-rules", "list"],
                  ["config", "parsing-rules", "add", "*.pdf", "--pages", "x"], ["config", "parsing-rules", "remove", "1"], ["watch", "list"], ["watch", "add", str(folder / "below"), "--label", "x"],
                  ["watch", "list"], ["watch", "list", "--json"], ["watch", "rescan", str(folder / "below")], ["watch", "rescan", "WATCH"], ["watch", "rescan", "1"], ["watch", "rescan", str(folder)], ["watch", "remove", "9"], ["watch", "remove", str(folder / "below")],
                  ["cleanup", "deleted-files"], ["cleanup", "deleted-files", "--no-dry-run"], ["cleanup", "orphan-docs"], ["cleanup", "orphan-docs", "--no-dry-run", "--json"], ["cleanup", "temp"],
                  ["forget", str(folder / "notes.txt")], ["forget", str(folder / "notes.txt"), "--no-dry-run"], ["forget", str(folder / "zz")],
                  # Wrong words
                  [], ["x"], ["parse"], ["parse", pdf, "--tier", "x"], ["parse", pdf, "--no"], ["list"], ["list", "files", "-n", "x"], ["show", "parse", "x"], ["--no"], ["config", "set", "x"]):
        if "WATCH" in words:  # its number
            words = [str(compare.sides[0].ask("GET", "/api/v1/watches")[1]["watches"][0]["id"]) if word == "WATCH" else word for word in words]
        shown = run(*words) if words and len(words) > 1 and words[-1] not in ("x", "--no") or words[:1] == ["config"] and words[-1] == "x" and words[1] == "get" else None
        if shown is None:
            codes = [subprocess.run([*side.command, *words], env=side.env, capture_output=True, timeout=60).returncode for side in compare.sides]
            compare.expect("mineru " + " ".join(words), f"exit code {codes[0]}" if codes[0] else "")
            compare.note(f"code of mineru {' '.join(words)}", codes, lambda a, b: f"{a} / {b}")
    for side in compare.sides:
        side.env["MINERU_LANG"] = "zh"
    run("find", "zzzz")
    run("scan", str(folder / "notes.txt"))
    run("list", "scans")
    for side in compare.sides:
        side.env.pop("MINERU_LANG")
    run("server", "restart")
    run("server", "stop")
    run("server", "stop")
    run("server", "status")
    run("list", "files")


def local_server(value):
    """The state of the parse server, without the number of its port, which
    cannot be the same for two at once."""
    local = value["parse_server"]["local"]
    return local | {"url": local["url"].replace(f":{local['port']}", ":PORT"), "port": "PORT"}


def managed(compare, folder):
    ask = compare.ask
    # One after the other: both look for a free port from the same number on.
    for side in compare.sides:
        status, value = side.ask("PUT", "/api/v1/configs/parse_server.local.managed_tier", {"value": "basic"})
        status, value = side.ask("PUT", "/api/v1/configs/parse_server.local.mode", {"value": "managed"})
        assert status == 200, value
        for _ in range(900):
            local = side.ask("GET", "/api/v1/server/status")[1]["parse_server"]["local"]
            if local["healthy"]:
                break
            time.sleep(0.2)
        else:
            print(f"{side.name}: the parse server is not healthy: {local}")
    ask("GET", "/server/status", keep=local_server)
    pdfs = [path for path in sorted(folder.glob("*.pdf")) if path.name != "broken.pdf"][:2]
    others = [folder / "readme.md", *sorted(folder.glob("*.docx"))[1:2], *sorted(folder.glob("below/*.png"))[:1]]
    for path in [*pdfs, *others]:
        for body in ({"path": str(path), "page_range": "1-2"} if path.suffix == ".pdf" else {"path": str(path)}, {"path": str(path)}):
            ask("POST", "/parses", body)
            compare.settle()
            answers = ask("POST", "/parses", body)
            if answers[0][0] == 200:
                receipt = answers[0][1]
                ask("GET", f"/docs/{receipt['sha256']}/content?tier={receipt['tier']}")
                ask("GET", f"/parses?doc_ref={receipt['sha256']}")
                ask("GET", f"/content?locator={quoted('doc:' + receipt['short_id'] + '/tier:' + receipt['tier'] + '/page:1/block:1')}")
    ask("GET", "/search?query=the&tier=basic")
    ask("GET", "/search?query=the")
    for side in compare.sides:
        side.ask("DELETE", "/api/v1/configs/parse_server.local.mode")


def main():
    program = Path(sys.argv[1]).resolve()
    subprocess.run(["ip", "link", "set", "lo", "up"], check=True)
    parts = sys.argv[2:] or list(PARTS)
    root = Path(tempfile.mkdtemp(prefix="library-", dir=os.environ["TMPDIR"]))
    # The port's program goes by its name.
    own = root / "bin" / "mineru"
    own.parent.mkdir()
    own.symlink_to(program)
    bin_ = Path(sys.executable).parent
    failed = 0

    def pair(name):
        (root / name).mkdir()
        return [Side("Python", root / name / "python", [sys.executable, "-m", "mineru.doclib.app"], [str(bin_ / "mineru")]),
                Side("port", root / name / "port", [str(program), "library-server"], [str(own)])]

    def told(part, compare):
        nonlocal failed
        failed += compare.differ + compare.meant.finish()
        print(f"{part}: {compare.count - compare.differ} of {compare.count} equal", flush=True)

    if "api" in parts or "swap" in parts:
        folder = files(root / "files")
        sides = [side.start() for side in pair("api")]
        compare = Compare(sides, "api", root)
        try:
            first = requests(compare, folder)
        finally:
            for side in sides:
                side.stop()
                side.check_readers()
        told("api", compare)
        for side in sides:
            left = [name for name in ("doclib.sock", "doclib.endpoint.json") if (side.home / name).exists()]
            if left:
                print(f"{side.name} left {left}")
        if "swap" in parts:
            a, b = sides
            a.home, b.home = b.home, a.home
            for side in sides:
                side.env["MINERU_HOME"] = str(side.home)
                side.start()
            compare = Compare(sides, "swap", root)
            try:
                swap(compare, first)
            finally:
                for side in sides:
                    side.stop()
                    side.check_readers()
            told("swap", compare)
    if "cli" in parts:
        folder = files(root / "commands")
        compare = Compare(pair("cli"), "cli", root)
        try:
            commands(compare, folder)
        finally:
            for side in compare.sides:
                subprocess.run([*side.command, "server", "stop"], env=side.env, capture_output=True)
        told("cli", compare)
    if "managed" in parts:
        folder = files(root / "managed-files")
        compare = Compare([side.start() for side in pair("managed")], "managed", root)
        try:
            managed(compare, folder)
        finally:
            for side in compare.sides:
                side.stop()
                side.check_readers()
        told("managed", compare)
    if KEEP or failed:
        print(f"kept {root}")
    else:
        shutil.rmtree(root)
    print("PASS" if not failed else f"FAIL: {failed} different")
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
