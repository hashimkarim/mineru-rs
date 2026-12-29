"""parity/vlm_server.py <mineru-kit of the port>: the options that
`vlm-server` gives to llama.cpp's server, from Python and from the port."""
import itertools, multiprocessing, os, stat, subprocess, sys, tempfile

from meant import Meant
from mineru.kit.vlm_server import llama_cpp_server as reference

MODEL = os.path.join(os.environ["MINERU_HOME"], "models/MinerU2.5-Pro-2605-1.2B-GGUF/MinerU2.5-Pro-2605-1.2B-Q8_0.gguf")
ARGS = [[], ["--port", "1"], ["--port=2"], ["-m", MODEL], [f"--model={MODEL}"], ["-m", "/nowhere"], ["-hf", "a/b"], ["--models-dir", "x"],
        ["--mmproj", "x"], ["-m", "a", "--mmproj", "b"], ["--no-mmproj"], ["-ngl", "0"], ["-ngl", "7"], ["--gpu-layers=all"], ["-dev", "none"],
        ["--device", "Vulkan0", "-dev", "Vulkan1"], ["-mmdev", "Vulkan0"], ["-mmdev", "none"], ["--mmproj-offload"], ["--no-mmproj-offload"],
        ["--mmproj-offload", "-ngl", "0"], ["-c", "4096"], ["-np", "2"], ["--parallel=1", "--ctx-size", "9"], ["-kvu"], ["-cram", "5"], ["-sp"],
        ["-j", "{}"], ["--grammar="], ["-t", "3"], ["-a", "x"], ["--offline"], ["--version"], ["--api-key", "k", "--hf-token=t"], ["-m"], ["-m", ""]]
VARIABLES = [{}, {"LLAMA_ARG_PORT": "5"}, {"LLAMA_ARG_MODEL": "m"}, {"LLAMA_ARG_MODEL": ""}, {"LLAMA_ARG_MMPROJ": "m"}, {"LLAMA_ARG_N_GPU_LAYERS": "0"},
             {"LLAMA_ARG_N_GPU_LAYERS": "9"}, {"LLAMA_ARG_DEVICE": "none"}, {"MTMD_BACKEND_DEVICE": "Vulkan0"}, {"LLAMA_ARG_MMPROJ_OFFLOAD": "on"},
             {"LLAMA_ARG_MMPROJ_OFFLOAD": "0"}, {"LLAMA_ARG_CTX_SIZE": "7"}, {"LLAMA_ARG_N_PARALLEL": "3"}, {"LLAMA_ARG_THREADS": "2"},
             {"MINERU_LLAMA_CPP_BACKEND": "cpu"}, {"MINERU_LLAMA_CPP_BACKEND": "vulkan"}, {"MINERU_LLAMA_CPP_BACKEND": "x"}, {"LLAMA_ARG_OFFLINE": "1"},
             {"LLAMA_ARG_KV_UNIFIED": "1", "LLAMA_ARG_CACHE_RAM": "1", "LLAMA_ARG_ALIAS": "a"},
             {"MINERU_MODEL_ONNX_DEVICE": "gpu"}, {"MINERU_MODEL_ONNX_DEVICE": "gpu", "MINERU_LLAMA_CPP_BACKEND": "cpu"}]


def compare(case):
    """What Python and the port give to the server, as (shown, options). Runs in
    a process of its own, as Python decides once per process about the card."""
    program, fake, args, variables = case
    base = dict(os.environ) | {"MINERU_MODEL_ONNX_DEVICE": "cpu"}
    base.pop("MINERU_LLAMA_CPP_BACKEND", None)
    os.environ.clear()
    os.environ.update(base | variables)
    found = []
    reference._exec_server = lambda args, selection=None: found.append((list(args), " ".join(reference._redact_secrets(args))))
    sys.argv = ["x", *args]
    try:
        reference.main()
        expected = found[0]
    except (Exception, SystemExit):
        expected = None
    answer = subprocess.run([program, "vlm-server", *args], env=os.environ | {"MINERU_LLAMA_SERVER": fake}, capture_output=True, text=True)
    own = None
    if answer.returncode == 0:
        shown, _, rest = answer.stdout.partition("\n")
        own = rest.split("\0")[:-1], shown.partition(fake + " ")[2]
    return args, variables, expected, own, answer.stderr[-200:]


def main(program):
    equal = failed = errors = on_card = 0
    meant = Meant("vlm_server")
    with tempfile.TemporaryDirectory() as folder, multiprocessing.get_context("fork").Pool(5, maxtasksperchild=1) as pool:
        fake = os.path.join(folder, "llama-server")
        with open(fake, "w") as file:
            file.write('#!/bin/sh\nprintf "%s\\0" "$@"\n')
        os.chmod(fake, stat.S_IRWXU)
        cases = [(program, fake, *case) for case in itertools.product(ARGS, VARIABLES)]
        for args, variables, expected, own, stderr in pool.imap(compare, cases, chunksize=1):
            errors += expected is None
            meant.note(f"{' '.join(args)} with {variables}".replace(folder, "FOLDER"), "error" if expected is None else "")
            on_card += expected is not None and "MINERU_MODEL_ONNX_DEVICE" in variables and "99" in expected[0]
            equal += own == expected
            if own != expected:
                failed += 1
                if failed < 12:
                    print("DIFFERS", args, variables, "\n  ", expected and expected[1], "\n  ", own and own[1], stderr)
    print(f"{equal} of {equal + failed} equal, {errors} of them errors, {on_card} on the card as the other models are")
    failed += meant.finish()
    print("FAIL" if failed or not on_card else "PASS")
    return failed > 0 or not on_card


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
