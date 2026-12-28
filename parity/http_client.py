"""parity/http_client.py <mineru-kit of the port> <file>...: both programs use
a large model behind a server. The server here plays the answers of
`parity/answers.py`, notes what it is asked, and sometimes fails. Compares the
questions and the results."""
import base64, hashlib, io, json, os, subprocess, sys, tempfile, threading
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from PIL import Image

ANSWERS = os.path.join(os.environ["MINERU_RS_DATA"], "answers")


def key(prompt, image):
    pixels = hashlib.sha256(b"%dx%d\n" % image.size + image.tobytes()).hexdigest()
    return hashlib.sha256(f"{prompt}\n{pixels}".encode()).hexdigest()


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def reply(self, status, body):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def note(self, what):
        with self.server.lock:
            self.server.asked[json.dumps([self.path, self.headers.get("Authorization"), what], sort_keys=True)] += 1
            self.server.count += 1
            return self.server.count

    def do_GET(self):
        self.note(None)
        self.reply(200, {"object": "list", "data": [{"id": name} for name in self.server.case["models"]]})

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        picture, text = body["messages"][1]["content"]
        kind, data = picture["image_url"]["url"].split(",", 1)
        image = Image.open(io.BytesIO(base64.b64decode(data)))
        name = key(text["text"], image)
        try:
            with open(os.path.join(ANSWERS, name[:2], name + ".json"), encoding="utf-8") as file:
                answer = json.load(file).get("answer") or ""
        except FileNotFoundError:
            answer, name = "none", "%dx%d" % image.size
        picture["image_url"]["url"] = [kind, image.mode, name]
        count = self.note(body)
        case = self.server.case
        if case.get("fails") and count in (3, 4):
            return self.reply(case["fails"], b"busy")
        if case.get("breaks") and "Text" in text["text"]:
            return self.reply(200, {"choices": [{"finish_reason": "length", "message": {"content": answer}}]})
        self.reply(200, {"object": "chat.completion", "choices": [{"finish_reason": "stop", "message": {"content": answer + case.get("end", "")}}]})


CASES = [
    {"models": ["m"]},
    {"models": ["m"], "end": "<|im_end|>", "path": "/proxy/v1", "key": "k"},
    {"models": ["gpt-x", "b"], "model": "gpt-x"},
    {"models": ["a", "b"]},
    {"models": ["a", "b"], "model": "c"},
    {"models": ["m"], "fails": 503},
    {"models": ["m"], "fails": 400},
    {"models": ["m"], "breaks": True},
    {"models": ["m"], "tier": "advanced"},
    {"models": ["m"], "tier": "advanced", "more": ["--disable-image-analysis"]},
]


def run(program, case, file, out):
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.lock, server.asked, server.count, server.case = threading.Lock(), Counter(), 0, case
    threading.Thread(target=server.serve_forever, daemon=True).start()
    env = os.environ | {
        "MINERU_MODEL_VLM_SERVER_URL": f"http://127.0.0.1:{server.server_port}{case.get('path', '')}",
        "MINERU_MODEL_VLM_MODEL": case.get("model", ""), "MINERU_MODEL_VLM_API_KEY": case.get("key", ""),
        "MINERU_MODEL_ONNX_DEVICE": "cpu"}
    command = [program, "parse", file, "--tier", case.get("tier", "standard"), "-f", "middle_json", "-o", out, *case.get("more", [])]
    code = subprocess.run(command, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    server.shutdown()
    result = open(out, encoding="utf-8").read() if os.path.exists(out) else None
    return code.returncode != 0, server.asked, result, code.stderr


def main(program, files):
    python = os.path.join(os.path.dirname(sys.executable), "mineru-kit")
    failed = 0
    for case in CASES:
        for file in files:
            with tempfile.TemporaryDirectory() as folder:
                expected = run(python, case, file, f"{folder}/a.json")
                found = run(program, case, file, f"{folder}/b.json")
            # which questions are still asked after one failed is chance
            same_questions = expected[1] == found[1] or expected[0] and found[0] or case.get("fails")
            is_equal = expected[0] == found[0] and expected[2] == found[2] and same_questions
            failed += not is_equal
            print("equal  " if is_equal else "DIFFERS", os.path.basename(file)[:20], case, f"{expected[1].total()} questions", "error" if expected[0] else "")
            if not is_equal:
                print("  ", expected[0], found[0], expected[2] == found[2], found[3][-300:], expected[3][-300:] if expected[0] != found[0] else "")
                for line in list((expected[1] - found[1]).elements())[:2] + ["--"] + list((found[1] - expected[1]).elements())[:2]:
                    print("    ", line[:600])
    print("FAIL" if failed else "PASS")
    return failed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2:]))
