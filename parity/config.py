"""parity/config.py <parity program>: MinerU's settings from many files and
variables, as Python and as the port read them."""
import json, os, subprocess, sys, tempfile

from mineru import config

VALUES = ["true", "Yes", "off", "0", "1", "2", " 7 ", "-3", "+4", "5.0", "1e3", "0.5", "", "auto", "cpu", "AUTO", "debug", " Info ", "x y",
          "http://h:80/a/v1/", "https://h", "http://h:99999", "http://u@h", "http://h/?q", "HTTP://H/b", "http://[::1]:5/v1", "null", "[1]", "0600", "0x1f", "1_0", "+.5", "~", "{}"]
PATHS = ["log.level", "update_check.enabled", "update_check.source", "flash.layout_confidence_threshold", "doclib.uds.enabled",
         "doclib.uds.permission", "doclib.tcp.port_probe_count", "doclib.tcp.strict_port", "doclib.log.level", "doclib.log.app_path",
         "doclib.sqlite.cache_size", "doclib.sqlite.busy_timeout_ms", "doclib.managed_parse_server.port", "doclib.parse_server_probe_timeout_sec",
         "render.latex_delimiters.inline.left", "llm_aided.enable_thinking", "llm_aided.max_concurrency", "llm_aided.features.title_leveling",
         "llm_aided.model", "model.base_dir", "model.source", "model.small_backend", "model.onnx_device", "model.page_rectification",
         "model.vlm.engine", "model.vlm.server_url", "model.vlm.api_key", "model.vlm.model", "model.vlm.http_timeout"]


def cases():
    for path in PATHS:
        *outer, last = path.split(".")
        for value in VALUES:
            yield "", {"MINERU_" + path.replace(".", "_").upper(): value}
            for text in (value, json.dumps(value)):
                line = f"{last}: {text}"
                for depth, name in reversed(list(enumerate(outer))):
                    line = f"{name}:\n" + "\n".join("  " + part for part in line.split("\n"))
                yield line, {}
    yield "model: {source: '${A:-b}', base_dir: \"${A-'c'}/${B}\", vlm: {model: '${C}'}}", {"A": "", "B": "${D}", "C": "z", "D": "e"}
    yield "model: {source: '${A}'}", {}
    yield "model: {source: '${A}'}", {"A": "${A}x"}
    yield "llm_aided: {api_key: k, features: {title_leveling: true}}", {}
    yield "llm_aided: {api_key: k, features: {title_leveling: true}}", {"MINERU_LLM_AIDED_MODEL": " "}
    yield "- 1", {}
    yield "a: b: c", {}
    yield "model: {onnx_device: tpu}", {"MINERU_MODEL_ONNX_DEVICE": "cpu"}
    yield "model: {onnx_device: cpu}\nother: {x: 1}", {"MINERU_MODEL_VLM_ENGINE": "mlx", "MINERU_MODEL_VLM": "x"}
    yield "model: {onnx_device: cpu}", {"MINERU_MODEL_VLM": "x", "MINERU_MODEL_VLM_ENGINE": "mlx"}


def python():
    try:
        out = config.load_config().config.model_dump(mode="json")
        out["doclib"]["auth"]["token"] = None
        return out
    except Exception:
        return "error"


def main(program):
    base = {k: v for k, v in os.environ.items() if not k.startswith("MINERU_")} | {"MINERU_HOME": "/nowhere"}
    equal = failed = errors = 0
    with tempfile.TemporaryDirectory() as folder:
        file = os.path.join(folder, "config.yaml")
        for content, variables in cases():
            with open(file, "w", encoding="utf-8") as out:
                out.write(content)
            os.environ.clear()
            os.environ.update(base | variables | {"MINERU_CONFIG": file})
            expected = python()
            answer = subprocess.run([program, "config", "-"], capture_output=True, text=True)
            if answer.returncode:
                sys.exit(f"the port ended with {answer.returncode}: {answer.stderr[-2000:]}")
            found = json.loads(answer.stdout)
            errors += expected == "error"
            if found == expected:
                equal += 1
                continue
            failed += 1
            if failed <= 25:
                differs = [(k, expected[k], found[k]) for k in expected if expected[k] != found[k]] if isinstance(expected, dict) and isinstance(found, dict) else [str(expected)[:60], str(found)[:60]]
                print("DIFFERS", repr(content), variables, str(differs)[:300])
    print(f"{equal} of {equal + failed} equal, {errors} of them errors")
    print("FAIL" if failed else "PASS")
    return failed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
