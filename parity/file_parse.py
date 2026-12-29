"""parity/file_parse.py <mineru-kit of the port>: sends the same requests to Python's
`mineru-kit file-parse-server` and to the port's, and compares the answers.

Behind them is a server that plays the faults of `parity/remote.py`, and Python's own parse
server. Also stops the servers in the middle and lets each go on with the other's state."""
import http.server, json, os, re, subprocess, sys, tempfile, threading, time
from pathlib import Path

import remote
from api_server import CORPORA, PAGE, Server, as_json, begin, contents, shape
from meant import Meant, fault as error_of
from remote import FAULTS, Faulty

HEADERS = ("content-type", "content-disposition", "location", "retry-after", "x-request-id", "x-task-id")


class Named(Faulty):
    """The same faults, chosen by the name of the file."""
    def split(self, body):
        if self.path == "/v1/tasks":
            name = json.loads(body)["files"][0]["file_name"]
            if name == "slow.html":
                self.server.is_asked.set()
                time.sleep(20)
            return name.partition(".")[0], "v1/tasks"
        if self.path.startswith("/v1/tasks/t%20"):
            return self.path.rpartition("%20")[2], "v1/tasks/t%201"
        return super().split(body)

    def name(self, key):
        return f"t {key}"


class Gate(Server):
    def __init__(self, command, port, url, folder, *more):
        self.port, self.names, self.others = port, {}, []
        self.log = tempfile.TemporaryFile()
        command = [*command, "file-parse-server", "--port", str(port), "--api-url", url, "--state-dir", str(folder), "--api-key", "secret", *more]
        self.process = begin(command, port, self.log, os.environ | {"MINERU_LOG__LEVEL": "error"})
        for _ in range(600):
            try:
                self.ask("GET", "/nothing")
                return
            except OSError:
                time.sleep(0.1)
        raise SystemExit(f"the server does not start: {self.said()}")

    def shape(self, answer):
        status, headers, body = answer
        status, _, value = shape(self, answer, status == 200 and "attachment" in headers.get("content-disposition", ""))
        kept = {name: self.plain(headers[name]) for name in HEADERS if name in headers}
        text = re.sub(r'\b[0-9a-f]{32}\b', "ID", json.dumps([status, kept, value], ensure_ascii=False))
        return text


def form(*parts, border="xyz", end="--\r\n"):
    out = b""
    for name, value in parts:
        head = f'Content-Disposition: form-data; name="{name}"'
        if isinstance(value, tuple):
            head, value = f'{head}; filename="{value[0]}"\r\nContent-Type: text/html', value[1]
        out += f"--{border}\r\n{head}\r\n\r\n".encode() + (value if isinstance(value, bytes) else value.encode()) + b"\r\n"
    return out + f"--{border}{end}".encode()


KIND = {"Content-Type": "multipart/form-data; boundary=xyz"}


def main(program):
    # In a network of its own, this is not on yet: `unshare -rn`, so that nothing gets out.
    subprocess.run(["ip", "link", "set", "lo", "up"], stderr=subprocess.DEVNULL)
    kits = [[str(Path(sys.executable).parent / "mineru-kit")], [program]]
    differ = total = 0
    meant = Meant("file_parse")
    page = lambda name="0.html", data=PAGE: ("file", (name, data))

    def compare(what, gates, method, path, body=None, headers=None):
        nonlocal differ, total
        answers, errors = [None, None], [None]

        def ask(at):
            answer = gates[at].ask(method, path, body, headers)
            answers[at] = gates[at].shape(answer)
            if at == 0:
                errors[0] = error_of(answer[0], as_json(answer[2]))
        threads = [threading.Thread(target=ask, args=(at,)) for at in (0, 1)]
        [thread.start() for thread in threads]
        [thread.join() for thread in threads]
        total += 1
        meant.note(what, errors[0])
        if answers[0] is None or answers[0] != answers[1]:
            differ += 1
            print("DIFFERS", what, *(f"\n   {side}: {str(answer)[:900]}" for side, answer in zip(("Python", "port  "), answers)))
        return answers

    def pair(folder, urls, *more, swap=False):
        gates, threads = [None, None], []
        for at in (0, 1):
            def start(at=at):
                gates[at] = Gate(kits[at], 18011 + at, urls[at], Path(folder) / str(at ^ swap), *more)
            threads.append(threading.Thread(target=start))
        [thread.start() for thread in threads]
        [thread.join() for thread in threads]
        return gates

    def post(what, gates, *parts, headers=KIND, path="/v1/file_parse"):
        return compare(what, gates, "POST", path, form(*parts), headers)

    faulty = []
    for _ in kits:
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), type("Own", (Named,), {"state": {}}))
        server.is_asked = threading.Event()
        threading.Thread(target=server.serve_forever, daemon=True).start()
        faulty.append(server)
    urls = [f"http://127.0.0.1:{server.server_port}" for server in faulty]
    with tempfile.TemporaryDirectory() as folder:
        gates = pair(folder, urls)
        for method, path in (("GET", "/"), ("GET", "/v1/file_parse"), ("DELETE", "/v1/file_parse/x"), ("GET", "/v1/file_parse/x"), ("GET", "/v1/file_parse/x/result"),
                             ("GET", "/v1/file_parse/x/y"), ("POST", "/v1/file_parse/x"), ("GET", "/openapi.json")):
            compare(f"{method} {path}", gates, method, path)
        post("query", gates, page(), path="/v1/file_parse?tier=flash")
        for kind in ("application/json", "", "multipart/form-data", "Multipart/Form-Data; boundary=\"xyz\"", "multipart/form-data; boundary=other"):
            post(f"type {kind}", gates, page(), ("request_id", "types"), ("wait_timeout", "0"), headers={"Content-Type": kind})
        compare("no body", gates, "POST", "/v1/file_parse", b"", KIND)
        compare("cut off", gates, "POST", "/v1/file_parse", form(page())[:60], KIND)
        compare("no end", gates, "POST", "/v1/file_parse", form(page(), end=""), KIND)
        for name in ("", ".", "..", "a/b/", "a:b", "a\tb", "x" * 1025, "/", "\\"):
            post(f"name {name[:20]!r}", gates, page(name))
        for name, value in (("request_id", "a b"), ("request_id", ""), ("request_id", "x" * 65), ("wait_timeout", "-1"), ("wait_timeout", "3601"), ("wait_timeout", "x"),
                            ("wait_timeout", "1.0"), ("wait_timeout", ""), ("tier", ""), ("tier", "null"), ("tier", "x"), ("tier", "Flash"), ("ocr_mode", ""), ("ocr_mode", "x"),
                            ("output_formats", ""), ("output_formats", "pdf"), ("output_formats", "html,docx"), ("x", "y"), ("page_range", "1" * 70000), ("file", "text")):
            post(f"{name} {value[:20]!r}", gates, page(), (name, value))
        post("two files", gates, page(), page())
        post("another file", gates, page(), ("tier", ("a", "flash")))
        post("no file", gates, ("tier", "flash"))
        post("file as text", gates, ("file", "abc"))
        post("empty file", gates, page(data=""))
        post("twice", gates, page(), ("tier", "flash"), ("tier", "flash"))
        post("many", gates, page(), *[("output_formats", "html")] * 33)

        def fault(at, name):
            post(name, gates, page(f"{at}.html"), ("request_id", f"fault-{at}"), ("tier", "basic"), ("page_range", " ALL "))
            compare(f"{name}, state", gates, "GET", f"/v1/file_parse/fault-{at}")
            compare(f"{name}, result", gates, "GET", f"/v1/file_parse/fault-{at}/result")
            post(f"{name}, again", gates, page(f"dir/{at}.html"), ("tier", "basic"), ("request_id", f"fault-{at}"), ("page_range", ""), ("wait_timeout", "1"))
        # Python stops with an unexpected error at damaged data (docs/PORT.md)
        chosen = [(at, name) for at, name in enumerate(FAULTS) if name not in ("broken archive",)]
        for start in range(0, len(chosen), 14):
            threads = [threading.Thread(target=fault, args=one) for one in chosen[start:start + 14]]
            [thread.start() for thread in threads]
            [thread.join() for thread in threads]
        post("other request", gates, page("0.html", "other"), ("request_id", "fault-0"), ("tier", "basic"))
        post("other options", gates, page("0.html"), ("request_id", "fault-0"))
        orders = [{key: state.get("order") for key, state in server.RequestHandlerClass.state.items()} for server in faulty]
        total += 1
        if orders[0] != orders[1]:
            differ += 1
            print("DIFFERS: the orders", orders)
        # stopped while a task runs, and while one is made
        waiting = FAULTS.index("waits")
        for server in faulty:
            server.RequestHandlerClass.state.pop(str(waiting))
        post("waits", gates, page(f"{waiting}.html"), ("request_id", "waits"), ("wait_timeout", "0"))
        for gate in gates:
            def leave(gate=gate):
                try:
                    gate.ask("POST", "/v1/file_parse", form(page("slow.html"), ("request_id", "slow")), KIND)
                except Exception:
                    pass
            threading.Thread(target=leave, daemon=True).start()
        [server.is_asked.wait(20) for server in faulty]
        [gate.process.kill() for gate in gates]
        [gate.process.wait() for gate in gates]
        # each goes on with what the other one left, and with the server that it used: the
        # state of another server is never read
        gates = pair(folder, urls[::-1], swap=True)
        compare("unknown", gates, "GET", "/v1/file_parse/slow")
        post("unknown, again", gates, page("slow.html"), ("request_id", "slow"))
        post("waited", gates, page(f"{waiting}.html"), ("request_id", "waits"))
        for at in (0, 4, 15, 17):
            compare(f"{FAULTS[at]} after a new start", gates, "GET", f"/v1/file_parse/fault-{at}")
        [gate.close() for gate in gates]
        gates = pair(folder, urls, "--retention-seconds", "1")
        time.sleep(8)
        for name in ("fault-0", "waits", "slow"):
            compare(f"{name}, expired", gates, "GET", f"/v1/file_parse/{name}")
        [gate.close() for gate in gates]
        left = [sorted(path.name.partition("-")[0] for path in (Path(folder) / str(at)).rglob("*") if path.is_file() and "sqlite" not in path.name) for at in (0, 1)]
        total += 1
        if left[0] != left[1]:
            differ += 1
            print("DIFFERS: files left", left)
    server = Server(kits[0], 18010, ["--tier", "flash", "--log-level", "error", "--api-key", "secret"], {"MINERU_MODEL_ONNX_DEVICE": "cpu"})
    with tempfile.TemporaryDirectory() as folder:
        gates = pair(folder, ["http://127.0.0.1:18010/"] * 2)
        pdf = (CORPORA / "sub10/2503.04226_pg3.pdf").read_bytes()
        for what, parts in {"page": [page("Ä page.html")], "PDF": [page("a.b.pdf", pdf), ("output_formats", "html")], "Word": [page("a.pdf", pdf), ("output_formats", "docx")],
                            "formats": [page("a.pdf", pdf), ("output_formats", "html"), ("output_formats", "docx"), ("output_formats", "html"), ("page_range", "1")],
                            "wrong pages": [page("a.pdf", pdf), ("page_range", "7")], "wrong range": [page("a.pdf", pdf), ("page_range", "x")],
                            "wrong tier": [page("a.pdf", pdf), ("tier", "advanced")], "unknown kind": [page("a.xyz", b"\0\1\2")]}.items():
            post(what, gates, *parts)
        [gate.close() for gate in gates]
    server.close()
    print(f"{total - differ} of {total} equal")
    differ += meant.finish()
    print("FAIL" if differ else "PASS")
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
