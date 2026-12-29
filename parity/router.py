"""parity/router.py <mineru-kit of the port> [<part>]: sends the same requests to Python's
`mineru-kit router` and to the port's, and compares the answers.

Runs in a network of its own, like `parity/api_server.py`:
    unshare -rn python parity/router.py target/release/mineru-kit
Parts: `usual` (all requests of `parity/api_server.py`, with Python's parse server behind
each router), `own` (parse servers that the routers start, one of which is killed), `keys`
(callers with keys, and those who manage the workers), `faults` (a server that plays those
of `parity/remote.py`)."""
import http.server, json, os, signal, subprocess, sys, threading, time

import file_parse
from api_server import CORPORA, ENV, PAGE, PDF, Server, compare_servers, kits, open_web, scenario, sha, upload
from meant import Meant
from remote import FAULTS

PARTS = ("usual", "own", "keys", "faults")
page = PAGE.encode()


def known(what, status, kept, value):
    """The port's router keeps the results itself. So it says when they expire, needs no
    worker for them any more, and answers wrong ranges like a parse server."""
    if what.endswith((": bytes=99999999-", ": bytes=3-2", ": bytes=x", ": lines=1", ": bytes")):
        return (what,)
    if isinstance(value, list):
        value = [(name, None if name == "expires_at" else [[pair for pair in worker if pair[0] != "retained_routes"] for worker in item] if "workers" in what and name == "data" else item)
                 if isinstance(pair, tuple) else pair for pair in value for name, item in [pair if isinstance(pair, tuple) else (None, None)]]
        value = [pair for pair in value if not (isinstance(pair, tuple) and pair[0] == "retained_routes")]
    return what, status, kept, value


def routers(program, *options, urls=((), ())):
    """Both routers, each with its own servers behind it."""
    found = []
    for at, kit in enumerate(kits(program)):
        more = [word for url in urls[at] for word in ("--upstream-url", url)]
        found.append(Server(kit, 18001 + at, [*more, *options], ENV, "router"))
    return found


def upstreams(program, count, *options):
    """Python's parse servers, `count` for each router."""
    python = kits(program)[0]
    servers = [[Server(python, 18010 + 10 * at + number, ["--log-level", "error", *options], ENV) for number in range(count)] for at in (0, 1)]
    return servers, [[f"http://127.0.0.1:{server.port}" for server in side] for side in servers]


def close(servers):
    for side in servers:
        for server in side:
            server.close()


def convert(say, what, body, files=(), headers=None):
    made = say(what, "POST", "/v1/tasks", body, headers)
    if "task_id" not in made:
        return made
    for entry, data in zip(made["files"], files):
        say(f"{what}: send", "PUT", f"/v1/tasks/{made['task_id']}/uploads/{entry['file_id']}", data, headers, state_varies=True)
    return made


def finish(say, what, made, headers=None):
    for _ in range(600):
        if say("wait", "GET", f"/v1/tasks/{made['task_id']}", None, headers, quiet=True)["status"] in ("completed", "partial", "failed", "canceled"):
            break
        time.sleep(0.1)
    state = say(f"{what}: end", "GET", f"/v1/tasks/{made['task_id']}", None, headers)
    for entry in state["files"]:
        say(f"{what}: file", "GET", f"/v1/files/{entry['file_id']}", None, headers, is_result=True)
        say(f"{what}: result", "GET", f"/v1/files/{entry['file_id']}/content", None, headers, is_binary=True)


def usual(program):
    servers, urls = upstreams(program, 1, "--tier", "flash", "--allow-http-source")
    differ = compare_servers(routers(program, "--local-gpus", "none", urls=urls), lambda say: scenario(say, "flash"), "router-usual", known)
    close(servers)
    return differ


def workers_of(process):
    children = subprocess.run(["ps", "-o", "pid=", "--ppid", str(process.pid)], capture_output=True, text=True).stdout.split()
    return [int(child) for child in children]


def own(program):
    both = routers(program, "--worker-tier", "flash", "--worker-concurrency", "2")
    turn = iter(both)

    def run(say):
        server = next(turn)
        for path in ("/v1/health", "/v1/tiers", "/v1/models", "/v1/usage", "/v1/router/workers"):
            say(path, "GET", path)
        finish(say, "page", convert(say, "page", {"files": [upload(page, "a.html"), upload(PDF)], "output_formats": ["html", "latex"]}, [page, PDF]))
        convert(say, "http", {"files": [{"file_name": "a.pdf", "url": "http://a.b/c"}]})
        convert(say, "tier", {"files": [upload(PDF)], "tier": "basic"})
        # so many that the worker still has some of them when it ends
        long = b"<html><body>" + b"".join(b"<table><tr><td>%d</td><td>b</td></tr></table><p>text</p>" % n for n in range(20000)) + b"</body></html>"
        made = convert(say, "lost", {"files": [upload(long, "a.html", sha256sum=sha(long)), upload(long, "b.html", sha256sum=sha(long))]}, [long, long])
        for _ in range(100):
            if say("wait", "GET", f"/v1/tasks/{made['task_id']}", quiet=True)["status"] == "running":
                break
            time.sleep(0.05)
        workers = workers_of(server.process)
        for worker in workers:
            os.kill(worker, signal.SIGKILL)
        finish(say, "lost", made)
        for _ in range(300):
            if "features" in say("wait", "GET", "/v1/health", quiet=True):
                break
            time.sleep(0.1)
        say("another worker", "GET", "/v1/health")
        finish(say, "after that", convert(say, "after that", {"files": [upload(page, "b.html", sha256sum=sha(page))]}))
        say("usage", "GET", "/v1/usage")
        server.left = workers_of(server.process)
    differ = compare_servers(both, run, "router-own", known)
    left = [[pid for pid in server.left if os.path.exists(f"/proc/{pid}")] for server in both]
    if any(left):
        print("DIFFERS: workers that did not end", left)
    return differ + any(left)


def keys(program):
    servers, urls = upstreams(program, 3, "--tier", "flash", "--api-key", "secret")
    both = routers(program, "--local-gpus", "none", "--admin-api-key", "manager", urls=[side[:1] for side in urls])
    turn = iter(urls)
    for router, side in zip(both, urls):
        router.others = side

    def run(say):
        others = next(turn)[1:]
        login = lambda key: {"Authorization": f"Bearer {key}"}
        for path in ("/v1/health", "/v1/tiers", "/v1/models", "/v1/models/mineru-4.5.6", "/v1/models/x", "/v1/usage", "/openapi.json", "/v1/files/x", "/v1/tasks/x"):
            say(path, "GET", path)
        convert(say, "no key", {"files": [upload(page, "a.html")]})
        convert(say, "wrong key", {"files": [upload(page, "a.html")]}, headers=login("x"))
        made = convert(say, "key", {"files": [upload(page, "a.html")]}, [page], login("secret"))
        finish(say, "key", made, login("secret"))
        for who in (None, login("x")):
            say("of another", "GET", f"/v1/tasks/{made['task_id']}", None, who)
            say("file of another", "GET", f"/v1/files/{made['files'][0]['file_id']}/content", None, who)
            say("cancel of another", "POST", f"/v1/tasks/{made['task_id']}/cancel", None, who)
        say("usage of all", "GET", "/v1/usage")
        say("usage", "GET", "/v1/usage", None, login("secret"))
        place = "/v1/router/workers"
        for who in (None, login("secret"), {"Authorization": "manager"}, {"Authorization": "bearer manager"}, login("manager")):
            say(f"workers for {who}", "GET", place, None, who)
        manager = login("manager")
        for number, body in enumerate(({}, [], {"url": 1}, {"url": "x"}, {"url": "ftp://a"}, {"url": "http://a:b@c"}, {"url": others[0], "x": 1}, {"url": "http://a?b"})):
            say(f"add {number}", "POST", place, body, manager)
        say("add no JSON", "POST", place, b"{", manager | {"Content-Type": "application/json"})
        say("add without a key", "POST", place, {"url": others[0]})
        for url in (others[0], others[1] + "/", others[0], "http://127.0.0.1:9"):
            say(f"add {url}"[:20], "POST", place, {"url": url}, manager)
        say("four workers", "GET", place, None, manager)
        say("usage with four", "GET", "/v1/usage")
        say("put", "PUT", place, {}, manager)
        say("get one", "GET", place + "/remote-1", None, manager)
        for name in ("remote-3", "remote-4", "remote-4", "x", "local-cpu-1"):
            say(f"remove {name}", "DELETE", f"{place}/{name}", None, manager)
        say("two workers", "GET", place, None, manager)
        for number in range(3):
            finish(say, f"file {number}", convert(say, f"file {number}", {"files": [upload(page, "a.html")]}, [page], login("secret")), login("secret"))
    differ = compare_servers(both, run, "router-keys", known)
    close(servers)
    return differ


class Worker(file_parse.Named):
    """A parse server that works but for the fault that the name of a file asks for."""
    def split(self, body):
        parts = self.path.split("/")[2:]
        if parts[0] == "files":
            return parts[1][1:], "result" if parts[2:] == ["content"] else "file"
        if parts[2:] == ["cancel"]:
            return parts[1][4:], "cancel"
        return (parts[1][4:], "upload") if parts[2:3] == ["uploads"] else super().split(body)

    def file(self, key):
        return f"f{key}", f"/v1/tasks/t%20{key}/uploads/f{key}", f"/v1/files/f{key}/content"

    def answer(self):
        if self.path.startswith("/v1/files/") and not self.path.endswith("/content"):
            return self.reply(200, {"id": self.path[10:], "purpose": "parse_output", "file_name": self.path[11:] + ".zip"})
        if self.path == "/v1/health":
            return self.reply(200, {"status": "ok", "features": {"sources": ["upload"], "task_output_formats": ["default", "html"]}})
        if self.path == "/v1/tiers":
            return self.reply(200, {"data": [{"id": "basic", "description": "x"}]})
        if self.path == "/v1/models":
            return self.reply(200, {"data": [{"id": "m"}]})
        if self.path == "/v1/usage":
            return self.reply(200, {})
        return super().answer()

    do_GET = do_POST = do_PUT = answer


# What the port does otherwise, as docs/PORT.md says: it tries again what may work then, and
# looks at the results.
OTHERWISE = {name: "completed, 200" for name in ("busy", "upload busy", "upload lost", "upload lost but there", "redirect", "redirect away", "download busy")}
OTHERWISE |= {name: "invalid_upstream_response" for name in ("other size", "other formats", "redirects", "broken archive", "wrong sum", "no archive", "empty answer")}
OTHERWISE |= {"download gone": "upstream_task_lost", "login": "invalid_api_key"}


def faults(program):
    servers = []
    for _ in kits(program):
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), type("Own", (Worker,), {"state": {}}))
        server.is_asked = threading.Event()
        threading.Thread(target=server.serve_forever, daemon=True).start()
        servers.append(server)
    both = routers(program, "--local-gpus", "none", urls=[[f"http://127.0.0.1:{server.server_port}"] for server in servers])

    def run(say):
        for path in ("/v1/health", "/v1/tiers", "/v1/models"):
            say(path, "GET", path)
        convert(say, "tier", {"files": [upload(PDF)], "tier": "flash"})
        convert(say, "format", {"files": [upload(PDF)], "output_formats": ["docx"]})
        convert(say, "web", {"files": [{"file_name": "a.pdf", "url": "https://a.b/c"}]})
        made = [(name, convert(say, name, {"files": [upload(page, f"{at}.html")]}, [page])) for at, name in enumerate(FAULTS)]
        for name, task in made:
            for _ in range(80):
                state = say("wait", "GET", f"/v1/tasks/{task['task_id']}", quiet=True)
                if state["status"] in ("completed", "failed"):
                    break
                time.sleep(0.1)
            status, _, _ = say.server.ask("GET", f"/v1/files/{task['files'][0]['file_id']}/content")
            outcomes[say.server.port].append((state["files"][0].get("error") or {}).get("code") or f"{state['status']}, {status}")
    outcomes = {server.port: [] for server in both}
    differ = compare_servers(both, run, "router-faults", known)
    meant = Meant("router-outcomes")
    for name, *found in zip(FAULTS, *outcomes.values()):
        meant.note(name, "" if found[0] == "completed, 200" else found[0])
        expected = OTHERWISE.get(name, found[0])
        if found[1] != expected:
            differ += 1
            print(f"DIFFERS {name}: {found[0]} in Python, {found[1]} in the port")
        elif name in OTHERWISE:
            print(f"as in docs/PORT.md, {name}: {found[0]} in Python, {found[1]} in the port")
    return differ + meant.finish()


def main(program, *parts):
    open_web()
    differ = sum(globals()[part](program) for part in parts or PARTS)
    print("FAIL" if differ else "PASS")
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
