"""parity/api_times.py <mineru-kit of the port> [timeout|expiry|preload]: what the
parse servers of both programs do when a task takes too long, when results have
expired, and with models that are loaded in advance, or cannot be.

Runs in a network of its own: unshare -rn python parity/api_times.py ..."""
import json, os, subprocess, sys, tempfile, time
from pathlib import Path

import api_server
from api_server import CORPORA, ENV, PAGE, PDF, Server, compare_servers, kits, upload

LONG = (CORPORA / "docs/nist-sp-800-37r2.pdf").read_bytes()


def task(say, what, files, **options):
    """Makes a task, waits for its end and asks for its results."""
    made = say(what, "POST", "/v1/tasks", {"files": [upload(data, name) for name, data in files]} | options)
    if "task_id" not in made:
        return made
    for entry, (_, data) in zip(made["files"], files):
        say(f"{what}: send", "PUT", f"/v1/tasks/{made['task_id']}/uploads/{entry['file_id']}", data, state_varies=True)
    for _ in range(3000):
        state = say("wait", "GET", f"/v1/tasks/{made['task_id']}", quiet=True)
        if state["status"] in ("completed", "partial", "failed", "canceled"):
            break
        time.sleep(0.1)
    results(say, what, state)
    return state


def results(say, what, state):
    say(f"{what}: end", "GET", f"/v1/tasks/{state['task_id']}")
    for entry in state["files"]:
        say(f"{what}: result", "GET", f"/v1/files/{entry['file_id']}/content", is_binary=True)


def timeout(say):
    task(say, "too long", [("long.pdf", LONG), ("a.html", PAGE.encode())])
    say("health", "GET", "/v1/health")
    task(say, "the next one", [("a.pdf", PDF)], tier="flash")
    say("usage", "GET", "/v1/usage")


def expiry(say):
    state = task(say, "a page", [("a.html", PAGE.encode())])
    waiting = say("never sent", "POST", "/v1/tasks", {"files": [upload(b"abc")]})
    time.sleep(3)
    results(say, "just expired", state)
    # Expired results are looked for every five minutes.
    time.sleep(305)
    results(say, "expired", state)
    say("never sent: later", "GET", f"/v1/tasks/{waiting['task_id']}")
    say("usage", "GET", "/v1/usage")


def preload(say):
    say("health", "GET", "/v1/health")
    say("tiers", "GET", "/v1/tiers")
    task(say, "a task", [("a.pdf", PDF)])


def broken(say):
    for path in ("/v1/health", "/v1/tiers", "/v1/models", "/v1/usage", "/v1/tasks/x", "/v1/files/x"):
        say(path, "GET", path)
    task(say, "a page", [("a.html", PAGE.encode())])
    task(say, "flash", [("a.pdf", PDF)], tier="flash")


class Patient(Server):
    def close(self):
        """Python's server goes on with a file whose time is over, and ends after it."""
        self.process.terminate()
        try:
            return self.process.wait(20)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
            return "not within 20 s"


def servers(program, options, env=ENV):
    return [Patient(kit, 18011 + at, ["--log-level", "error", *options], env) for at, kit in enumerate(kits(program))]


def main(program, only=""):
    subprocess.run(["ip", "link", "set", "lo", "up"], check=True)
    differ = 0
    if only in ("", "timeout"):
        differ += compare_servers(servers(program, ["--tier", "basic", "--task-timeout", "12"]), timeout, "api_times-timeout")
    if only in ("", "expiry"):
        differ += compare_servers(servers(program, ["--tier", "flash", "--retention-seconds", "2"]), expiry, "api_times-expiry")
    if only in ("", "preload"):
        differ += compare_servers(servers(program, ["--tier", "basic", "--preload-models"]), preload, "api_times-preload")
        with tempfile.TemporaryDirectory() as home:
            # Models that are neither there nor can be loaded.
            env = ENV | {"MINERU_HOME": home, "HF_HUB_OFFLINE": "1", "MINERU_MODEL_SOURCE": "local"}
            differ += compare_servers(servers(program, ["--tier", "basic", "--preload-models"], env), broken, "api_times-broken")
    print("FAIL" if differ else "PASS")
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
