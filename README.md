# mineru-rs

A Rust port of [MinerU](https://github.com/opendatalab/MinerU) 4.5.6, which
converts PDFs, images, office documents, web pages and books to Markdown,
structured JSON and other formats.

Status: all parts are ported and compared with Python, tier by tier; an
independent review is still to come. [docs/PORT.md](docs/PORT.md) has the
comparisons, the cost, and every known difference. On four cores without a
graphics card it takes between a sixth and nine tenths of Python's time, and
`basic` needs 2.4 to 3.1 GB of memory instead of 4.2 to 4.7.

```sh
source env.sh
cargo build --release
"$CARGO_TARGET_DIR"/release/mineru-kit models download --tier basic
"$CARGO_TARGET_DIR"/release/mineru-kit parse paper.pdf --tier basic -o paper.md
```

The commands, options, settings and servers are those of MinerU: `mineru-kit`
with `parse`, `api-server`, `router`, `file-parse-server`, `vlm-server`, `models`
and `hardware`, and `mineru` for the document library. The tiers `flash` and
`basic` need no graphics card; `standard` and `advanced` also run a large model
with llama.cpp.

`tools/package.sh <folder>` makes a folder that runs without this setup: the
programs with PDFium, ONNX Runtime and llama.cpp next to them, and the licences.
With `--cpu` it leaves out the libraries for graphics cards. It is for Linux
with glibc. The programs send no usage data; ONNX Runtime's own reports to
Microsoft are turned off.

This is an unofficial port and is not affiliated with the MinerU team. As a
derivative of MinerU it is under the
[MinerU Open Source License](LICENSE.md): Apache-2.0 with additional terms on
large commercial use and on attribution in online services. The model weights
are downloaded separately and have their own licences.
[THIRD_PARTY.md](THIRD_PARTY.md) lists all work of others in here.
