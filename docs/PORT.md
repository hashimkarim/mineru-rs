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

## How it is ported

The reference is about 230,000 lines of Python: DocVortex 0.10.0 (163,000,
where nearly all document analysis lives), MinerU (84,000, a fifth of it PyTorch
model code) and mineru-vl-utils (11,000).

**DocVortex's native core is reused, not ported.** `docvortex/_native.abi3.so`
is built from public Rust source under MIT (tag `v0.10.0`, whose Python files are
the same as the wheel's). It is mandatory since 0.6: there is no Python path to
port instead. Its crates `docvortex-core` and `docvortex-pdfium` do not depend
on Python. Its binding crate does, through PyO3.

**The Python is translated by a program, `tools/pyrs`, and this is not
hand-written Rust.** It writes one Rust module for each Python module, with the
same functions, names and order, against a runtime (`crates/py`) that has
Python's semantics: the difference between `0` and `0.0`, text indexed by code
point, the order of dicts and sets, exceptions, regular expressions. Reasons:

- The code depends on such details everywhere, passes blocks as
  `dict[str, Any]`, and leaves many parameters without a type. Written again by
  hand, 190,000 lines would be partial or wrong in places.
- A rule that is fixed in the translator is fixed in every module.

The price is Rust that reads like the Python it came from, with dynamic values,
and that is slower than native types would be. Where profiles show that this
costs time, modules are replaced by ordinary Rust under the same comparisons;
the status table says which. The runtime, libraries in C (lxml, NumPy, Pillow,
pydantic-core, ...), models and servers are written by hand.

## Licences of the dependencies that do work

| Package | Licence | What it is | Use here |
| --- | --- | --- | --- |
| docvortex 0.10.0 | MIT (parts Apache-2.0, BSD-3-Clause) | Python and Rust source | core reused, Python translated |
| mineru-vl-utils 2.1.2 | Apache-2.0 | Python source | translated |
| mineru-llama-cpp 0.2.4 | MIT | builds of llama.cpp and a PyO3 module | engine used as it is |
| shapely 2.2.0 | BSD-3-Clause, but its wheel has GEOS (LGPL-2.1) | C++ | GEOS is neither read nor used; the few polygon operations are written from their definitions |
| fuzzywuzzy | GPL-2.0 | only in MinerU's tests | not used |

All other packages have MIT, BSD, Apache-2.0, MPL-2.0 or similar licences.

## Known about 4.5.6

- Without `MINERU_MODEL_ONNX_DEVICE=cpu`, runs still choose the GPU by
  themselves, through WebGPU, also in `flash`.
- `-o` with a dot in the last part of a path that does not exist is still taken
  as the name of a file, not of a folder.
- `flash` uses models: layout on pages whose own structure is doubtful, and OCR.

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
| Reference environment, models | done | `parity/requirements.lock`; models by `mineru-kit models download --tier standard` |
| Translator and runtime (`tools/pyrs`, `crates/py`) | works; grows with what the modules need | `tools/pyrs/check.sh`: the output of its programs is the same in CPython and Rust: language (46 lines), values (1,062), regex (34,708) |
| Python's own library (`crates/pystd`) | works; not every module is covered by the check | `tools/pyrs/check.sh library`: same (221 lines) |
| NumPy (`crates/np`), the part that is used | works; no `load`, `random`, arrays of text or products of more than two axes yet | `tools/pyrs/check.sh arrays`: same (6,334 lines), among them rounding of sums, products of matrices, inverses, `exp`, `log`, `sin` |
| pydantic and pydantic-core (`crates/pydantic`), the part that is used | works; no `ValidationInfo`, wrap validators or `model_json_schema` yet: these raise `NotImplementedError` | `tools/pyrs/check.sh models`: same (9,868 lines) |
| DocVortex's native core (`vendor/docvortex`) with a stand-in for PyO3 (`crates/pyo3`) | compiles; not yet run | |
| Everything else | not started | |

## Deliberate differences

- Threads and pools run their work at once, in the order it was submitted, in
  the thread that asked for it. Results come in the same order as Python's
  futures give them; only timing differs.
- `calendar.monthrange` gives the day of the week as a plain number, which
  prints as `3` and not as `calendar.THURSDAY`.
- A pydantic model that contains itself and has `after` validators runs them
  twice in Python when another model refers to it. Here they run once. The
  validators of DocVortex and MinerU give the same result either way.
- pydantic's warnings about serialization, which go to stderr, are not given.
