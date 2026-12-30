<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-dark.svg">
    <img src="assets/readme/header-light.svg" width="100%" alt="mineru-rs: documents to Markdown, without Python">
  </picture>
</p>

<p>
  <a href="LICENSE.md"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/license-dark.svg"><img alt="license: MinerU, from Apache-2.0" src="assets/readme/license-light.svg"></picture></a>
  <a href="https://github.com/opendatalab/MinerU"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/port-dark.svg"><img alt="port of: MinerU 4.5.6" src="assets/readme/port-light.svg"></picture></a>
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/python-dark.svg"><img alt="python needed: none" src="assets/readme/python-light.svg"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/platform-dark.svg"><img alt="tested on: Linux, macOS, Windows" src="assets/readme/platform-light.svg"></picture>
</p>

mineru-rs turns PDFs, scans, Office files, web pages and EPUB books into Markdown
and structured JSON. It is a Rust port of
[MinerU](https://github.com/opendatalab/MinerU) that is as accurate, and takes
less time and memory.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/times-dark.svg">
  <img src="assets/readme/times-light.svg" width="100%" alt="Seconds to convert five sets of pages on four processor cores without a graphics card. Tier flash: mineru-rs 1.1 to 22.1, MinerU in Python 7.0 to 110.9. Tier basic: mineru-rs 19.8 to 143.7, Python 28.1 to 214.2">
</picture>

<sub>On a Ryzen 7 3700X with at most 8 GB of memory. More settings and how it was measured are under [Cost](docs/PORT.md#cost).</sub>

## Start

Download the file for your system from the
[releases](https://github.com/hashimkarim/mineru-rs/releases), and unpack it in a
terminal:

| System | Commands |
| --- | --- |
| Linux x86-64 | `tar xzf mineru-rs-linux-x64-cpu.tar.gz` |
| the same, with a graphics card | `tar xzf mineru-rs-linux-x64.tar.gz` |
| macOS 14 or newer, Apple silicon | `tar xzf mineru-rs-macos-arm64.tar.gz` |
| Windows x64 | `tar -xf mineru-rs-windows-x64.zip` |

Then convert a file (on Windows, `mineru-rs\mineru-kit`):

```sh
mineru-rs/mineru-kit parse paper.pdf --tier basic -o paper.md
```

Models that are missing are downloaded to `.mineru` in your home folder the first
time. Linux needs glibc 2.28 or newer (Ubuntu 20.04, Debian 10).

To build it yourself, with a current Rust (and Git Bash on Windows):
`tools/package.sh <folder>`.

## Choose a tier

| `--tier` | Use it for | Needs | Score | Models |
| --- | --- | --- | --- | --- |
| `flash` | PDFs that have good text, quickly | any processor | 44.5 | 0.4 GB |
| `basic` | most files: scans, tables, formulas | any processor, 8 GB of memory | 73.3 | 0.4 GB |
| `standard` | the best result | a graphics card, in practice | 80.0 | 1.6 GB |
| `advanced` | a second look by the large model | a graphics card, in practice | 79.0 | 1.6 GB |
| `paddleocr-vl` | an alternative to `standard`, as `markdown` or `zip` | a graphics card, in practice | 81.9 | 2.2 GB |

The score is out of 100, on 210 pages of the
[olmOCR-Bench](https://huggingface.co/datasets/allenai/olmOCR-bench). MinerU in
Python gets the same in every tier. On four cores `basic` needed 2.7 to 4.5 GB of
memory, where Python needs 4.3 to 6.6.

`paddleocr-vl` is not part of MinerU. It follows the pipeline
[PaddleOCR-VL 1.8](https://github.com/PaddlePaddle/PaddleOCR), which gets 82.2 in
Python; differences of about 2 are within the error of this sample. Only
`mineru-kit parse` has it, and only if you name it. What it leaves out is in
[docs/PORT.md](docs/PORT.md#an-addition-the-tier-paddleocr-vl).

## More than one file

| Command | For |
| --- | --- |
| `mineru-kit parse papers/ -o out` | a folder of files |
| `mineru-kit api-server` | other programs, over HTTP |
| `mineru-kit router` | one address for several servers |
| `mineru` | a library of documents that you can search |

The commands, options and settings are those of MinerU. A file that crashes the
reader, never ends or wants all memory only fails itself, also in a server.

## How close it is to MinerU

Files of every kind were converted with both programs, and the results compared
letter by letter. Two reviews by others than its author have compared the code
with MinerU's. [docs/PORT.md](docs/PORT.md) has every comparison with the command
that makes it, and every known difference.

## What differs on macOS and Windows

The packages are tested on GitHub's machines with macOS 26 and Windows Server 2025.
In the files compared there, all text is the same as on Linux. Figures can look
slightly different if a PDF does not contain its fonts, as each system has others.

- Only Linux uses a graphics card. On macOS and Windows everything runs on the
  processor, so `standard` and `advanced` are slow there.
- macOS cannot limit the memory of a process. A file that wants all of it is
  ended a moment after it goes over its share, not before.
- The programs are not signed by a developer that Apple or Microsoft knows. That
  does not matter if you unpack them in a terminal, as above. Finder and Explorer
  mark what they unpack as downloaded, and the system may then refuse to run it.
  On macOS this takes the marks away: `xattr -dr com.apple.quarantine mineru-rs`

## What is contacted

Documents are converted on this computer. The programs send no usage data, do
not look for new versions, and turn off ONNX Runtime's own reports to Microsoft.
They only contact:

- `huggingface.co` or `www.modelscope.cn`, to download models that are missing:
  by `models download`, or when the first file needs them. If neither is set in
  the settings, both are tried to find the nearer one. No later run asks again.
- The remote server, `mineru.net` if no other is set, when you ask for it with
  `--remote` or `--remote-url`; that sends the document there. Once you give the
  library (`mineru server`) an address, a key or a rule for remote conversion,
  it also asks that server every 30 seconds what it can do. MinerU itself does
  that without being asked.
- Servers that you name: one that runs the large model, a language model for
  titles and tables, parse servers behind the router, and addresses of files
  that a task of the parse server gives.

## Not affiliated with the MinerU team

This is an unofficial port. As a derivative of MinerU it is under the
[MinerU Open Source License](LICENSE.md): Apache-2.0 with additional terms on
large commercial use and on attribution in online services. The models are
downloaded separately and have their own licences.
[THIRD_PARTY.md](THIRD_PARTY.md) lists the work of others in here.
