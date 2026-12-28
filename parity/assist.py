"""parity/assist.py [<mineru-kit of the port> [<case>…]]

Converts files with `mineru-kit parse` of Python and of the port while a
language model helps with titles and with tables that go on over a page. The
model is a server on this machine that makes up its answers from the question,
and faults too: it is busy, breaks off, refuses, or answers what does not fit.
Compared are the questions (all of them, as often as they were asked), the
middle JSON and the Markdown. No real model is asked.
"""

import http.server
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import zlib
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from options import differences

DATA = Path(os.environ["MINERU_RS_DATA"])
CORPORA = Path(os.environ["MINERU_RS_CORPORA"])
ROOT = DATA / "tmp/assist"
PYTHON = DATA / "envs/mineru/bin/mineru-kit"
DOCS = sorted((CORPORA / "docs").glob("*.pdf"))
PAPER = [CORPORA / "docs-small/resnet-1512.03385v1.pdf"]
TITLES, CELLS = "title_leveling: true", "cross_page_table_cell_merge: true"

# name, files, options, features, other settings, which faults the server makes, 0 for none
CASES = [
    ("titles", DOCS, [], [TITLES], "", 0),
    ("cells", DOCS, [], [CELLS], "", 0),
    ("titles and cells, as Markdown", DOCS, [], [TITLES, CELLS], "", 0),
    ("faults", DOCS, [], [TITLES, CELLS], "enable_thinking: false", 1),
    ("other faults", DOCS, [], [TITLES, CELLS], "", 6),
    ("one at a time", DOCS[:1], [], [TITLES, CELLS], "enable_thinking: true, max_concurrency: 1", 3),
    ("some pages", PAPER, ["-p", "2-5"], [TITLES, CELLS], "", 0),
    ("some pages, allowed", PAPER, ["-p", "2-5"], [TITLES, CELLS], "allow_partial_title_leveling: true", 0),
]
FAULTS = ["none", "busy", "broken off", "refused", "thinks", "empty", "no JSON", "too few", "never fits", "always busy", "odd JSON", "fenced"]


def answer(prompt):
    """An answer that fits, made from the question."""
    seed = zlib.crc32(prompt.encode())
    if count := re.search(r"只返回长度为 (\d+) 的", prompt):
        return [seed >> i & 1 for i in range(int(count[1]))]
    titles = json.loads(prompt.split("输入标题（JSON）：\n")[1].split("\n\n输出示例")[0])
    return {key: 2 + (seed >> i % 24) % 5 for i, key in enumerate(titles)}


class Server(http.server.ThreadingHTTPServer):
    def handle_error(self, *_):
        """The programs may drop connections as they like."""


class Model(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def reply(self, status, value, headers=()):
        body = json.dumps(value).encode()
        self.send_response(status)
        for name, text in [("Content-Type", "application/json"), ("Content-Length", str(len(body))), *headers]:
            self.send_header(name, text)
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        asked = json.dumps([self.path, self.headers["Authorization"], body], sort_keys=True, ensure_ascii=False)
        with self.server.lock:
            number = self.server.asked[asked]
            self.server.asked[asked] += 1
        prompt = body["messages"][0]["content"]
        fault = FAULTS[(zlib.crc32(prompt.encode()) % 9973 + self.server.has_faults) % len(FAULTS)] if self.server.has_faults else "none"
        with self.server.lock:
            self.server.faults[fault] += 1
        value = answer(prompt)
        text = json.dumps(value)
        if fault == "always busy" or fault == "busy" and number < 2:
            return self.reply(429 if number % 2 else 503, {"error": {"message": "busy"}}, [("Retry-After", "0.01")])
        if fault == "broken off" and number < 1:
            self.close_connection = True
            return self.connection.close()
        if fault == "refused":
            return self.reply(400, {"error": {"message": "no"}})
        if fault == "thinks":
            text = f"<think>[1, 2] or {{}}\n</think>\n\n{text}"
        if fault == "empty" and number < 1:
            text = " "
        if fault == "no JSON" and number < 2:
            text = "I cannot tell."
        if fault == "too few" and number < 1 or fault == "never fits":
            value.pop() if isinstance(value, list) else value.popitem()
            text = json.dumps(value)
        if fault == "odd JSON":
            text = text.replace("]", ",]").replace('": ', '" : ').replace("}", ",")
        if fault == "fenced":
            text = f"Here it is:\n```json\n{text}\n```"
        self.reply(200, {"id": "a", "object": "chat.completion", "created": 1, "model": "m",
                         "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": text}}]})


def convert(program, side, one):
    name, files, args, features, more, has_faults = one
    form = "markdown" if "Markdown" in name else "middle_json"
    root = ROOT / name.replace(" ", "-").replace(",", "") / side
    shutil.rmtree(root, ignore_errors=True)
    (root / "home").mkdir(parents=True)
    (root / "home/models").symlink_to(Path(os.environ["MINERU_HOME"], "models"))
    server = Server(("127.0.0.1", 0), Model)
    server.lock, server.asked, server.faults, server.has_faults = threading.Lock(), Counter(), Counter(), has_faults
    threading.Thread(target=server.serve_forever, daemon=True).start()
    if features:
        settings = [f"base_url: 'http://127.0.0.1:{server.server_port}/v1/'", "api_key: k", "model: m", *filter(None, [more])]
        (root / "home/config.yaml").write_text(f"llm_aided: {{{', '.join(settings)}, features: {{{', '.join(features)}}}}}\n")
    (root / "in").mkdir()
    for path in files:
        (root / "in" / path.name).symlink_to(path)
    env = os.environ | {"MINERU_HOME": str(root / "home"), "MINERU_MODEL_ONNX_DEVICE": "cpu", "NO_PROXY": "127.0.0.1"}
    out = {}
    done = subprocess.run(["nice", program, "parse", root / "in", *args, "--tier", "flash", "-f", form, "-o", root / "out"], env=env, capture_output=True, text=True)
    server.shutdown()
    for path in sorted((root / "out").rglob("*")):
        if path.is_file():
            data = path.read_bytes()
            out[str(path.relative_to(root / "out"))] = json.loads(data) if path.suffix == ".json" else data
    return done.returncode, out, server.asked, server.faults, done.stderr


def helped(value):
    """How many tables say which cells go on."""
    if isinstance(value, dict):
        return (value.get("cell_merge") is not None) + sum(map(helped, value.values()))
    return sum(map(helped, value)) if isinstance(value, list) else 0


def main():
    port = Path(sys.argv[1] if len(sys.argv) > 1 else DATA / "target/release/mineru-kit").resolve()
    if not sys.argv[2:]:
        shutil.rmtree(ROOT, ignore_errors=True)
    failed = 0
    with ThreadPoolExecutor(3) as pool:
        runs = [(one, pool.submit(convert, PYTHON, "python", one), pool.submit(convert, port, "port", one)) for one in CASES if one[0] in (sys.argv[2:] or [case[0] for case in CASES])]
        for one, python, rust in runs:
            (code, out, asked, faults, says), (code2, out2, asked2, faults2, says2) = python.result(), rust.result()
            found = list(differences(out, out2))
            is_equal = code == code2 == 0 and out and not found and asked == asked2
            failed += not is_equal
            print("equal " if is_equal else "DIFFER", one[0], f"files {len(out)}, questions {len(asked)}, asked {asked.total()}/{asked2.total()},",
                  f"tables {helped(list(out.values()))}, {dict(faults) if one[5] else ''}", flush=True)
            if not is_equal:
                print("  status", code, code2, "files", sorted(out) == sorted(out2), faults2)
                print(*(f"  {at}: {str(a)[:150]!r} / {str(b)[:150]!r}" for at, a, b in found[:5]), sep="\n")
                print("  python only:", [q[-700:] for q in list(asked - asked2)[:2]], "\n  port only:", [q[-700:] for q in list(asked2 - asked)[:2]])
                print("  ", says[-600:], "\n  ", says2[-600:])
    print("FAIL" if failed else "PASS")
    return bool(failed)


if __name__ == "__main__":
    sys.exit(main())
