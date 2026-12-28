"""One of the port's programs with a fault, for parity/selftest.sh.

    broken.py <program> [argument ...]

Runs the real program from $REAL and then does to its output, its files or its
answers what $FAULT names. It notes in $APPLIED that it did; a fault that was
never applied proves nothing.
"""

import ctypes
import json
import math
import os
import signal
import socket
import subprocess
import sys
import threading
from pathlib import Path

FAULT, REAL, APPLIED = os.environ["FAULT"], Path(os.environ["REAL"]), Path(os.environ["APPLIED"])
SERVERS = ("api-server", "router", "file-parse-server")


def done():
    APPLIED.touch()


def crash():
    done()
    signal.signal(signal.SIGABRT, signal.SIG_DFL)
    os.kill(os.getpid(), signal.SIGABRT)


def alter(value):
    """The value with the fault at the first place that has one, else None."""
    if isinstance(value, float):
        if FAULT == "bit":
            return math.nextafter(value, math.inf)
        if FAULT == "kind" and value.is_integer():
            return int(value)
    elif isinstance(value, int) and not isinstance(value, bool):
        if FAULT == "kind":
            return float(value)
        if FAULT == "number":
            return value + 1
    elif isinstance(value, str) and FAULT == "text":
        return value + " "
    elif isinstance(value, dict) and FAULT == "order" and len(value) > 1:
        return dict(reversed(value.items()))
    elif isinstance(value, (dict, list)):
        for key, part in value.items() if isinstance(value, dict) else enumerate(value):
            if key == "file":  # which one it is, not a result
                continue
            if (new := alter(part)) is not None:
                value[key] = new
                return value
    return None


def alter_lines(lines):
    """Lines of JSON, or of words."""
    if FAULT == "extra":
        done()
        return lines + lines[-1:]
    if FAULT == "missing" and lines:
        done()
        return lines[:-1]
    for number, line in enumerate(lines):
        try:
            value = json.loads(line)
        except ValueError:
            value = None
        if value is not None and (new := alter(value)) is not None:
            lines[number] = json.dumps(new, ensure_ascii=False)
        elif value is None and FAULT == "text" and line.strip():
            lines[number] = line + "x"
        else:
            continue
        done()
        break
    return lines


def alter_files(target):
    files = sorted(path for path in target.rglob("*") if path.suffix in (".json", ".md")) if target.is_dir() else [target]
    if FAULT == "extra":
        (files[0].parent / "extra.md").write_text("x")
        return done()
    if FAULT == "missing":
        files[0].unlink()
        return done()
    for path in files:
        text = path.read_text()
        if path.suffix == ".json" and (new := alter(json.loads(text))) is not None:
            path.write_text(json.dumps(new, ensure_ascii=False))
            return done()
        if path.suffix != ".json" and FAULT == "text":
            path.write_text(text + "x")
            return done()


def pass_on(real):
    """What is asked of this program is asked of the real one."""
    for number in (signal.SIGTERM, signal.SIGINT):
        signal.signal(number, lambda number, _: real.send_signal(number))


def serve(program, args):
    """The server behind a port that alters one letter in one answer."""
    at = args.index("--port") + 1
    port = int(args[at])
    args[at] = str(port + 2000)
    real = start(program, args)
    pass_on(real)
    listener = socket.create_server(("127.0.0.1", port))

    def pump(source, target, alters):
        try:
            while data := source.recv(65536):
                if alters and not APPLIED.exists():
                    for old in (b'"object":"', b'"object": "', b'"code":"', b'"code": "'):
                        start, new = data.find(old), old + b"X"
                        if start >= 0:
                            data = data[:start] + new + data[start + len(new):]
                            done()
                            break
                target.sendall(data)
            target.shutdown(socket.SHUT_WR)
        except OSError:
            source.close()
            target.close()

    def accept():
        while True:
            caller, _ = listener.accept()
            try:
                server = socket.create_connection(("127.0.0.1", port + 2000))
            except OSError:
                caller.close()
                continue
            threading.Thread(target=pump, args=(caller, server, False), daemon=True).start()
            threading.Thread(target=pump, args=(server, caller, FAULT == "text"), daemon=True).start()

    threading.Thread(target=accept, daemon=True).start()
    code = real.wait()
    # a stream may still have an end to pass on
    os._exit(code if code >= 0 else 128 - code)


def start(program, args, **more):
    """The real program, by the name of this one: `mineru` is a link."""
    real = REAL / ("parity" if program == "parity" else "mineru-kit")
    # It ends with this program, also when that is killed.
    follow = lambda: ctypes.CDLL(None).prctl(1, signal.SIGKILL)
    return subprocess.Popen([program, *args], executable=real, preexec_fn=follow, **more)


def main():
    program, *args = sys.argv[1:]
    if FAULT == "crash":
        crash()
    if FAULT == "silent":  # stops at once and says that all is well
        return done()
    if args and args[0] in SERVERS and "--port" in args and args[args.index("--port") + 1].isdigit():
        return serve(program, args)
    target = next((Path(args[i + 1]) for i, word in enumerate(args[:-1]) if word in ("-o", "--output")), None)
    real = start(program, args, stdout=subprocess.PIPE)
    pass_on(real)
    out = real.communicate()[0]
    code = real.returncode
    if FAULT == "late":  # after its output is complete
        sys.stdout.buffer.write(out)
        sys.stdout.flush()
        crash()
    # the first run only, so that a check of many runs has to notice one
    if code == 0 and FAULT != "none" and not (APPLIED.exists() and FAULT not in ("extra", "missing")):
        if target and target.exists():
            alter_files(target)
        elif out:
            out = "".join(line + "\n" for line in alter_lines(out.decode().splitlines())).encode()
    sys.stdout.buffer.write(out)
    sys.stdout.flush()
    sys.exit(code)


main()
