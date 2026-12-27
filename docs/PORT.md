# Port contract

## Reference

mineru 4.5.6, and exactly the versions it resolves to of docvortex,
mineru-vl-utils, mineru-llama-cpp and its other dependencies. Pin the model
revisions too. MinerU releases often: do not follow upstream until the port is
complete.

## Scope

Everything the `mineru` package does for a user:

- **Tiers:** `flash`, `basic`, `standard` and `advanced`, on CPU first and then
  on the GPU backends the reference supports.
- **Input:** PDF, images, and every office, web and book format it accepts.
- **Output:** Markdown, middle JSON, content list and every other format,
  images, tables, formulas.
- **Models:** the ONNX models run on ONNX Runtime. The large vision model stays
  in a native engine (llama.cpp or a vLLM server), as in Python; port the
  client, prompts, server management and parsers. PyTorch-only paths may be out
  of scope where an ONNX path gives the same result; list each one.
- **Interface:** `mineru-kit`, the `mineru` command, the parse server and
  router, the document library with its search, and configuration files.

Out of scope: the separate `mineru-webui` package. Telemetry is not ported: the
port must never send usage data. List that as a deliberate difference.

Work in this order, finishing each with its comparison before the next:

1. Comparison harness and its self-test.
2. PDF text and page analysis, `flash`.
3. `basic` on CPU: layout, OCR, formulas, tables, post-processing, rendering.
4. `standard` and `advanced`.
5. Office, web and book formats.
6. Command lines, parse server and router, document library.
7. GPU backends.
8. Cost: profile, then optimise without changing output.

## The goal behind it

Good conversion on ordinary laptops: 4 cores, 8 GB of RAM, no NVIDIA GPU. In
earlier runs of 4.4.6, `basic` needed 6.8 GB on five long documents. Reducing
peak memory matters as much as speed.

## Definition of done

- Every module and option of the reference is listed in the status table as
  done, or as out of scope with a reason.
- **Parity:** intermediate results and final outputs equal Python's on the
  corpora, exactly for text and structure and within a stated tolerance for
  floats, or each difference is explained below. Where a model samples,
  compare with Python's own run-to-run variation.
- **Unseen files:** the same comparison on varied files not used while porting,
  including damaged, encrypted, rotated, very long and non-Latin ones.
- **Accuracy:** the olmOCR-Bench sample score is no lower than Python's, per
  tier, on the same machine.
- **Cost:** wall time, CPU time and peak memory against Python in alternating
  runs, with all cores and with 4 cores under an 8 GB limit; install size.
- **Robustness:** one bad or hostile file never takes down the process, a batch
  or the server. Sizes read from a file are checked before allocating, and
  unpacked bytes are limited as they are unpacked.
- **The harness is itself tested:** every parity script deletes old output,
  fails on a crash and on missing or extra files, compares exactly, and is run
  against a crashing program and a small deliberate fault.
- `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` pass.
- An independent review has compared the port with the Python source.

## Status

| Component | State | Proof |
| --- | --- | --- |
| Everything | not started | |

## Deliberate differences

None yet.
