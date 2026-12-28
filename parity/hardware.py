"""parity/hardware.py <mineru-kit of the port>

Compares `hardware detect` and `hardware info` of Python and the port, as this
computer is and with a Vulkan library that says something else about its
graphics card (fake_vulkan.c), each with an own home. Also compares what both
note in the settings. Times, and what only Python has, are left out.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

DATA = Path(os.environ["MINERU_RS_DATA"])
ROOT = DATA / "tmp/hardware"
PYTHON = DATA / "envs/mineru/bin/mineru-kit"
FAKE = {"LD_LIBRARY_PATH": str(ROOT / "fake"), "REAL_VULKAN": "/usr/lib64/libvulkan.so.1"}
GB = 1 << 30
CASES = {
    "as it is": {},
    "processor by variable": {"MINERU_MODEL_ONNX_DEVICE": "cpu"},
    "card by variable": {"MINERU_MODEL_ONNX_DEVICE": "gpu"},
    "auto by variable": {"MINERU_MODEL_ONNX_DEVICE": "auto"},
    "processor by file": {"config": "model:\n  onnx_device: cpu\n"},
    "server for the large model": {"MINERU_MODEL_VLM_SERVER_URL": "http://127.0.0.1:9/v1"},
    "no driver": {"VK_DRIVER_FILES": "/nonexistent"},
    "three processors": {"cores": "0-2"},
    "integrated": FAKE | {"FAKE_KIND": "1"},
    "virtual": FAKE | {"FAKE_KIND": "3"},
    "integrated by variable": FAKE | {"FAKE_KIND": "1", "MINERU_MODEL_ONNX_DEVICE": "auto"},
    "small": FAKE | {"FAKE_MEMORY": str(5 * GB)},
    "just large enough": FAKE | {"FAKE_MEMORY": str(5 * GB + GB // 2)},
    "no memory": FAKE | {"FAKE_MEMORY": "0"},
}
TIMES = {"cpu_elapsed", "gpu_elapsed", "ratio", "model_sha256", "current_mhz", "available_bytes"}
# of Python itself, or of its way to look
OWN = {"python", "packages", "module_path", "process_runtime", "luid", "memory_error", "available_memory_bytes"}


def cleaned(value, home):
    if isinstance(value, dict):
        kept = {k: v for k, v in value.items() if k not in OWN}
        return {k: "a number" if k in TIMES and v is not None else cleaned(v, home) for k, v in kept.items()}
    if isinstance(value, list):
        return [cleaned(v, home) for v in value]
    return value.replace(str(home), "HOME") if isinstance(value, str) else value


def differences(a, b, path=""):
    if isinstance(a, dict) and isinstance(b, dict):
        for key in dict.fromkeys([*a, *b]):
            yield from differences(a.get(key, "(absent)"), b.get(key, "(absent)"), f"{path}.{key}")
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from differences(x, y, f"{path}[{i}]")
    elif a != b:
        yield f"    {path}: {str(a)[:300]!r} / {str(b)[:300]!r}"


def run(program, name, words, case):
    home = ROOT / name
    case = dict(case)
    config, cores = case.pop("config", None), case.pop("cores", None)
    home.mkdir(exist_ok=True)
    if not (home / "models").exists():
        (home / "models").symlink_to(Path(os.environ["MINERU_HOME"], "models"))
        if config:
            (home / "config.yaml").write_text(config)
    env = {k: v for k, v in os.environ.items() if k != "MINERU_MODEL_ONNX_DEVICE"}
    env |= case | {"MINERU_HOME": str(home)}
    prefix = ["taskset", "-c", cores] if cores else []
    done = subprocess.run([*prefix, program, "hardware", *words], env=env, capture_output=True, text=True)
    return home, done


def answer(program, name, words, case):
    home, done = run(program, name, [*words, "--json"], case)
    value = json.loads(done.stdout) if done.returncode == 0 else {"status": done.returncode}
    if words == ["info"] and done.returncode == 0:
        # Python cannot load the llama.cpp that it comes with here
        value["runtimes"] = [r for r in value["runtimes"] if r["name"] not in ("torch", "llama-cpp")]
        value["warnings"] = [w for w in value["warnings"] if not w.startswith("llama-cpp")]
        # the class of an error is Python's
        value = json.loads(json.dumps(value).replace("RuntimeError: ", ""))
    return cleaned(value, home)


def main():
    port = Path(sys.argv[1]).resolve()
    shutil.rmtree(ROOT, ignore_errors=True)
    (ROOT / "fake").mkdir(parents=True)
    source = Path(__file__).with_name("fake_vulkan.c")
    # it has to stay, or the real one that it loads would be found by its name
    named = "-Wl,-soname,libvulkan.so.1,-z,nodelete"
    subprocess.run(["cc", "-shared", "-fPIC", named, "-o", ROOT / "fake/libvulkan.so.1", source, "-ldl"], check=True)
    count = equal = 0

    def compare(what, a, b):
        nonlocal count, equal
        count += 1
        equal += a == b
        if a != b:
            print(f"DIFFERENT {what}", *differences(a, b), sep="\n")

    for name, case in CASES.items():
        for side in ("python", "port"):
            shutil.rmtree(ROOT / side, ignore_errors=True)
        both = {"python": PYTHON, "port": port}
        # `info` sees what `detect` has noted, too
        for words in (["info"], ["detect"], ["info"], ["detect"]):
            a, b = (answer(program, side, words, case) for side, program in both.items())
            compare(f"{name}: {words[0]}", a, b)
        texts = []
        for side, program in both.items():
            home, done = run(program, side, ["detect"], case)
            texts.append(re.sub(r"\d+\.\d+", "0", done.stdout))
        compare(f"{name}: text", *texts)
        files = []
        for side in both:
            config = ROOT / side / "config.yaml"
            record = ROOT / side / "config.yaml.onnx-calibration.json"
            kept = json.loads(record.read_text()) if record.exists() else None
            files.append((config.read_text() if config.exists() else None, cleaned(kept, ROOT / side)))
        compare(f"{name}: files", *files)
        print(f"{name}: {files[1][0]!r}, record {files[1][1] is not None}", flush=True)
    print(f"{equal} of {count} equal")
    print("PASS" if equal == count else "FAIL")
    sys.exit(equal != count)


main()
