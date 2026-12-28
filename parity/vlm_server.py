"""parity/vlm_server.py <mineru-kit of the port>: the options that
`vlm-server` gives to llama.cpp's server, from Python and from the port."""
import itertools, os, stat, subprocess, sys, tempfile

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
             {"LLAMA_ARG_KV_UNIFIED": "1", "LLAMA_ARG_CACHE_RAM": "1", "LLAMA_ARG_ALIAS": "a"}]


def main(program):
    base = dict(os.environ) | {"MINERU_MODEL_ONNX_DEVICE": "cpu"}
    base.pop("MINERU_LLAMA_CPP_BACKEND", None)
    found = []
    reference._exec_server = lambda args, selection=None: found.append((list(args), " ".join(reference._redact_secrets(args))))
    equal = failed = errors = 0
    with tempfile.TemporaryDirectory() as folder:
        fake = os.path.join(folder, "llama-server")
        with open(fake, "w") as file:
            file.write('#!/bin/sh\nprintf "%s\\0" "$@"\n')
        os.chmod(fake, stat.S_IRWXU)
        for args, variables in itertools.product(ARGS, VARIABLES):
            os.environ.clear()
            os.environ.update(base | variables)
            found.clear()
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
            errors += expected is None
            equal += own == expected
            if own != expected:
                failed += 1
                if failed < 12:
                    print("DIFFERS", args, variables, "\n  ", expected and expected[1], "\n  ", own and own[1], answer.stderr[-200:])
    print(f"{equal} of {equal + failed} equal, {errors} of them errors")
    print("FAIL" if failed else "PASS")
    return failed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
