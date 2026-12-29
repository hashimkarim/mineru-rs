"""parity/remote.py <mineru-kit of the port>: `mineru-kit parse --remote-url` of Python and of
the port with the same servers: Python's own, the port's, and one that makes faults.

Archives are compared file by file, pictures by their pixels."""
import hashlib, http.server, json, os, subprocess, sys, tempfile, threading, time, zlib
from pathlib import Path

from api_server import CORPORA, PAGE, Server, contents
from meant import Meant

FAULTS = ["none", "busy", "busy long", "create refused", "create lost", "login", "waits", "upload busy", "upload refused", "upload lost", "upload lost but there", "no link",
          "other task", "other size", "other formats", "failed", "failed with code", "canceled", "redirect", "redirects", "redirect away", "download cut", "download busy",
          "download gone", "broken archive", "wrong sum", "no archive", "no JSON", "wrong JSON", "old name", "no picture", "wrong picture", "missing picture", "two files", "result missing",
          "empty answer", "half answer", "link away", "key away", "odd plan"]


def archive(fault):
    import io, zipfile
    png = b"\x89PNG\r\n\x1a\n" + b"\0" * 40 if fault == "wrong picture" else PNG
    image = {"type": "image", "index": 0, "content": [{"type": "image_body", "index": 0, "content": "a cat", "image_path": "images/a.png"}]}
    table = {"type": "table", "index": 1, "content": [{"type": "table_body", "index": 1, "content": "<table><tr><td><img src='images/a.png'>x</td></tr></table>"}]}
    text = {"type": "text", "index": 2, "content": [{"type": "text", "content": "Hello"}]}
    middle = {"schema": "docvortex.middle", "schema_version": "2.1", "metadata": {"file_suffix": "docx", "producer": {"name": "mineru", "version": "4.5.6"}, "document": {"page_count": 1, "page_count_kind": "logical"}},
              "extensions": {"mineru": {"tier": "flash", "parse_mode": "txt"}}, "pages": [{"page_idx": 0, "blocks": [image, table, text]}], "is_full_document": True}
    files = {"middle_json.json": json.dumps(middle), "images/a.png": png}
    if fault == "no JSON":
        del files["middle_json.json"]
    if fault == "old name":
        files["layout.json"] = files.pop("middle_json.json")
    if fault == "wrong JSON":
        files["middle_json.json"] = '{"pages": 1}'
    if fault == "missing picture":
        del files["images/a.png"]
    if fault == "odd plan":
        files["pagination/plan.json"] = "{}"
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as file:
        for name, data in files.items():
            file.writestr(name, data)
    data = out.getvalue()
    if fault == "broken archive":
        data = data[:60] + b"\0\1\2\3" + data[64:]
    if fault == "wrong sum":
        data = data.replace(zlib.crc32(png).to_bytes(4, "little"), b"\0\1\2\3")
    return b"abc" if fault == "no archive" else data


def picture():
    import io
    from PIL import Image
    out = io.BytesIO()
    Image.new("RGB", (4, 4), "red").save(out, "PNG")
    return out.getvalue()


PNG = picture()


class Faulty(http.server.BaseHTTPRequestHandler):
    """A server with one task, whose fault is the first part of the path."""
    protocol_version = "HTTP/1.1"
    state = {}

    def log_message(self, *_):
        pass

    def reply(self, status, value=None, headers=(), length=None):
        body = value if isinstance(value, bytes) else json.dumps(value).encode()
        self.send_response(status)
        for name, text in headers:
            self.send_header(name, text)
        self.send_header("Content-Length", str(length or len(body)))
        self.end_headers()
        self.wfile.write(body)
        if length:
            self.close_connection = True

    def split(self, body):
        """The number of the fault, and the path below that."""
        key, _, rest = self.path[1:].partition("/")
        return key, rest

    def name(self, key):
        return "t 1"

    def file(self, key):
        """The name of the file, where it is sent, and where its result is."""
        return "f1", f"/{key}/upload", f"/{key}/result"

    def answer(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        key, rest = self.split(body)
        fault, state = FAULTS[int(key)], self.state.setdefault(key, {"asked": 0, "sent": 0, "got": 0, "there": False})
        state.setdefault("requests", []).append((self.command, rest, self.headers.get("Authorization")))
        base = f"http://127.0.0.1:{self.server.server_port}/{key}"
        away = f"http://localhost:{self.server.server_port}/{key}"
        error = lambda code, **more: {"error": {"code": code, "message": f"it is {code}"} | more}
        if self.command == "POST" and rest == "v1/tasks":
            if fault == "create refused":
                return self.reply(400, error("quality_tier_unavailable", param="tier"))
            if fault == "create lost":
                self.close_connection = True
                return
            if fault == "login":
                return self.reply(200, {"msgCode": "A0202", "msg": "user authenticate failed"})
            state["order"] = json.loads(body)
            return self.reply(202, self.task(fault, state, base, away, True))
        if self.command == "GET" and rest == "v1/tasks/t%201":
            state["asked"] += 1
            if fault == "busy" and state["asked"] < 3:
                return self.reply(503, error("busy"), [("Retry-After", "0")])
            if fault == "busy long":
                return self.reply(503, error("busy"), [("Retry-After", "61")])
            if fault == "empty answer":
                return self.reply(200, {})
            if fault == "half answer":
                return self.reply(200, b'{"task_id"', length=100)
            return self.reply(200, self.task(fault, state, base, away))
        if self.command == "PUT":
            state["sent"] += 1
            if fault in ("upload busy", "upload lost", "upload lost but there") and state["sent"] == 1:
                state["there"] = fault == "upload lost but there"
                if fault == "upload busy":
                    return self.reply(503, error("busy"))
                self.close_connection = True
                return
            if fault == "upload refused":
                return self.reply(400, error("file_hash_mismatch"))
            state["there"] = body == PAGE.encode()
            return self.reply(200, {"task_id": self.name(key), "file_id": self.file(key)[0], "status": "pending"})
        if rest == "result":
            state["got"] += 1
            data = archive(fault)
            if fault == "redirect" and state["got"] == 1:
                return self.reply(302, b"", [("Location", "result")])
            if fault == "redirect away" and state["got"] == 1:
                return self.reply(302, b"", [("Location", away + "/result")])
            if fault == "redirects":
                return self.reply(302, b"", [("Location", "/" + key + "/result")])
            if fault == "download cut" and state["got"] < 3:
                return self.reply(200, data[:50], length=len(data))
            if fault == "download busy" and state["got"] < 3:
                return self.reply(503, error("busy"))
            if fault == "download gone":
                return self.reply(404, error("file_not_found"))
            return self.reply(200, data)
        self.reply(404, error("not_found"))

    do_GET = do_POST = do_PUT = answer

    def task(self, fault, state, base, away, is_new=False):
        entry = state["order"]["files"][0]
        there = state["there"]
        status = "completed" if there and (fault != "waits" or state["asked"] > 3) else "running" if there else "waiting-file"
        if there and fault.startswith("failed"):
            status = "failed"
        if there and fault == "canceled":
            status = "canceled"
        key = base.rpartition("/")[2]
        name, upload, result = self.file(key)
        host = lambda base: base.rpartition("/")[0]
        file = {"file_id": name, "file_name": entry["file_name"], "status": status}
        if status == "waiting-file" and fault != "no link" or fault == "no link" and state["asked"] in (2, 3):
            file["status"] = "waiting-file"
            headers = {"Content-Type": "application/octet-stream"}
            if fault == "key away":
                headers["Authorization"] = "Bearer secret"
            file["upload"] = {"url": host(away if fault in ("link away", "key away") else base) + upload, "headers": headers, "expires_at": int(time.time()) + 3600}
        if fault == "failed with code":
            file["error"] = {"code": "file_corrupted", "message": "it is damaged"}
        task = {"task_id": self.name(key), "status": file["status"], "files": [file]}
        if is_new:
            return task
        file["bytes"] = entry["bytes"] + (fault == "other size")
        if status == "completed" and fault != "result missing":
            file["result_url"] = result
        task |= {"created_at": "2026-01-01T00:00:00Z", "output_formats": ["html"] if fault == "other formats" else ["default"], "progress": {}}
        if fault == "other task":
            task["task_id"] = "t2"
        if fault == "two files":
            task["files"].append(file)
        return task


def run(command, url, path, folder, *more):
    target = Path(folder) / ("out" + {"zip": ".zip", "markdown": ".md", "middle_json": ".json"}[more[more.index("-f") + 1]])
    target.unlink(missing_ok=True)
    env = os.environ | {"MINERU_MODEL_ONNX_DEVICE": "cpu", "MINERU_LOG__LEVEL": "error"}
    answer = subprocess.run([*command, "parse", str(path), "-o", str(target), "--remote-url", url, "--api-key", "secret", *more], capture_output=True, text=True, env=env, timeout=100)
    others = sorted(path.name for path in Path(folder).iterdir() if path != target)
    return answer.returncode, (others, contents(target.read_bytes()) if target.exists() else None), (answer.stdout + answer.stderr)[-600:]


def main(program):
    # In a network of its own, this is not on yet: `unshare -rn`, so that nothing gets out.
    subprocess.run(["ip", "link", "set", "lo", "up"], stderr=subprocess.DEVNULL)
    kits = [[str(Path(sys.executable).parent / "mineru-kit")], [program]]
    differ = total = 0
    meant = Meant("remote")
    with tempfile.TemporaryDirectory() as folder:
        (Path(folder) / "a page.html").write_text(PAGE)

        def compare(what, urls, path, *more):
            nonlocal differ, total
            total += 1
            results = [None, None]
            work = lambda at: results.__setitem__(at, run(kits[at], urls[at], path, tempfile.mkdtemp(dir=folder), *more))
            threads = [threading.Thread(target=work, args=(at,)) for at in (0, 1)]
            [thread.start() for thread in threads]
            [thread.join() for thread in threads]
            meant.note(what, f"exit code {results[0][0]}" if results[0] and results[0][0] else "" if results[0] and results[0][1][1] else "no file")
            if results[0] is None or results[0][:2] != results[1][:2]:
                differ += 1
                print("DIFFERS", what, *(f"\n   {side}: {result}" for side, result in zip(("Python", "port  "), results)))

        for name, kit, port in (("Python", kits[0], 18003), ("port", kits[1], 18004)):
            server = Server(kit, port, ["--tier", "flash", "--log-level", "error", "--api-key", "secret"], {"MINERU_MODEL_ONNX_DEVICE": "cpu"})
            url = f"http://127.0.0.1:{port}"
            for format in ("zip", "markdown", "middle_json"):
                compare(f"{name}, page, {format}", [url] * 2, Path(folder) / "a page.html", "-f", format)
                compare(f"{name}, PDF, {format}", [url] * 2, CORPORA / "sub10/2503.04226_pg3.pdf", "-f", format, "--pages", "1")
            compare(f"{name}, wrong pages", [url] * 2, CORPORA / "sub10/2503.04226_pg3.pdf", "-f", "zip", "--pages", "7")
            compare(f"{name}, wrong tier", [url] * 2, CORPORA / "sub10/2503.04226_pg3.pdf", "-f", "zip", "--tier", "advanced")
            server.close()
        faulty = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), type("Own", (Faulty,), {"state": {}})) for _ in kits]
        for server in faulty:
            threading.Thread(target=server.serve_forever, daemon=True).start()
        threads = [threading.Thread(target=compare, args=(fault, [f"http://127.0.0.1:{server.server_port}/{at}/" for server in faulty], Path(folder) / "a page.html", "-f", "zip"))
                   for at, fault in enumerate(FAULTS)]
        for start in range(0, len(threads), 4):
            [thread.start() for thread in threads[start:start + 4]]
            [thread.join() for thread in threads[start:start + 4]]
        for at, fault in enumerate(FAULTS):
            total += 1
            asked = [server.RequestHandlerClass.state.get(str(at), {}).get("requests") for server in faulty]
            if fault == "broken archive":
                # Python has an unexpected error here and does not try again (docs/PORT.md)
                asked = [asked[0][:5], asked[1][:5]]
            if asked[0] != asked[1]:
                differ += 1
                print("DIFFERS: requests for", fault, *(f"\n   {side}: {what}" for side, what in zip(("Python", "port  "), asked)))
    print(f"{total - differ} of {total} equal")
    differ += meant.finish()
    print("FAIL" if differ else "PASS")
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
