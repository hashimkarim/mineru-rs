# Work of others in this repository

mineru-rs is a derivative of MinerU and under its licence ([LICENSE.md](LICENSE.md)).

| Package | Version | Licence | Where |
| --- | --- | --- | --- |
| MinerU | 4.5.6 | MinerU Open Source License (Apache-2.0 with additional terms) | the whole repository; `crates/vision/data/calibration` as published |
| DocVortex | 0.10.0 | MIT, parts Apache-2.0 and BSD-3-Clause ([licence](vendor/docvortex/LICENSE.md)) | `vendor/docvortex`: two of its Rust crates as published; its Python parts are ported in `crates` |
| marker-rs | 2.2.1 | Apache-2.0 | crates copied from it: `cores`, `ftfy`, `imgops`, `pdfium`, `pictures`, `pyext`, `soup`, `xml`; the sessions in `vision` |
| mineru-vl-utils | 2.1.2 | Apache-2.0 | `crates/vlm` |
| Aileron, as in Pillow's `ImageFont` | 1.102 | CC0-1.0 | `crates/vlm/assets/aileron.ttf`, `crates/glyphs/src/aileron.ttf`, part of the program |
| CPython | 3.12 | PSF-2.0 | `crates/pyext`, `crates/soup`; the order of `random.shuffle` in `crates/paddle/src/figures.rs`; the tables of encodings in `crates/codec`; the rules of `email` in `crates/markup/src/mime.rs` |
| json_repair | 0.64.11 | MIT ([text](licenses/json_repair-0.64.11.txt)) | `crates/assist/src/answer.rs`: what damaged JSON means |
| openai (Python package) | 2.54.0 | Apache-2.0 | `crates/assist/src/ask.rs`: when a request is sent again |
| ftfy | 6.3.1 | Apache-2.0 | `crates/ftfy` |
| Beautiful Soup | 4.15 | MIT | `crates/soup` |
| NumPy | 2.5.5 | BSD-3-Clause | `crates/pyext` |
| x86-simd-sort (Intel, as in NumPy) | fa944ef | BSD-3-Clause | `crates/pyext`: the order of `argsort` |
| pypdf | 7.2.0 | BSD-3-Clause ([text](licenses/pypdf-7.2.0.txt)) | `crates/pdfobj`: how damaged files are read, which streams can be unpacked and what is in a page |
| pypdfium2 | 5.16.1 | Apache-2.0 or BSD-3-Clause | `crates/pdfium` |
| PDFium, as built for pypdfium2 5.16.1 | 8216 | BSD-3-Clause and Apache-2.0; its parts in the [texts](licenses/pdfium-8216.txt) | loaded by `crates/pdfium` when it runs; packages bring it unchanged |
| OpenCV | 5.1.0.95 (Python package) | Apache-2.0 | `crates/imgops` |
| OpenCV | 4.10.0 | Apache-2.0 (the same [text](licenses/opencv_python_headless-5.1.0.95.txt)) | `crates/paddle/src/polygon.rs`, `resize_cubic` in `crates/imgops`: what PaddleOCR gets from it |
| PaddleX and PaddleOCR | 3.8.0 | Apache-2.0 ([text](licenses/paddlex-3.8.0.txt)) | `crates/paddle`, `crates/vision/src/layout/paddle.rs`: the tier `paddleocr-vl` |
| Pillow, with libjpeg-turbo, libtiff, libavif and libyuv | 13.0.0 | MIT-CMU; IJG, BSD-3-Clause, libtiff, BSD-2-Clause | `crates/imgops`, `crates/pictures` |
| ONNX Runtime, through the crate `ort` 2.0.0-rc.15 (MIT or Apache-2.0) | 1.32.0 | MIT | loaded by `crates/vision` when it runs |
| WebGPU part of ONNX Runtime (`onnxruntime-ep-webgpu`), with Dawn | 0.6.0 | MIT; Dawn BSD-3-Clause; more in its notices ([texts](licenses/onnxruntime_ep_webgpu-0.6.0.txt)) | loaded by `crates/vision` when it runs on a graphics card |
| llama.cpp with ggml, as built for mineru-llama-cpp 0.2.4 | b12503 | MIT; its parts MIT, BSD and public domain; libgomp from GCC, GPL-3.0 with the GCC Runtime Library Exception ([texts](licenses/llama.cpp-b12503.txt)) | a program that is started by `crates/vlm`; packages bring it unchanged |
| Microsoft Visual C++ runtime (`msvcp140.dll`, `msvcp140_1.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`) | that of the Visual Studio that made the package | Microsoft's licence for Visual Studio, which allows passing these files on with a program ("Distributable Code") | only in the package for Windows, unchanged: ONNX Runtime and llama.cpp need it |
| PaddleOCR, PP-OCRv6 | | Apache-2.0 | the list of characters in `crates/vision/data`; `crates/vision/src/bent.rs` |
| LynxTSR, as changed by MinerU | 6f18fee | Apache-2.0, copyright 2026 B. Sibisrinivas; its model has parts of SLANet+ (PaddleOCR, Baidu, Apache-2.0) | `crates/tables/src/lynx` |
| RapidDoc (RapidAI), as changed by MinerU | 0.9.13 | Apache-2.0 | `crates/tables` |
| Clipper, as in pyclipper 1.4.0 (MIT) | 6.4.2 | BSL-1.0 ([licence](vendor/clipper/LICENSE.txt)) | `vendor/clipper` as published, with an own `offset.cpp`; `crates/clipper` |
| Magika, as `mineru-magika` | 1.0.3 | Apache-2.0 | `crates/vision`: the model and its labels in `data`, part of the program |
| olefile | 0.47 | BSD-2-Clause, with PIL's licence for older parts | `crates/pack`: which streams and properties are found |
| CPython's `zipfile` and `csv` | 3.12 | PSF-2.0 | `crates/pack`, `crates/xml`, `crates/office` |
| libxml2, as in lxml | 2.14.6 | MIT | `crates/markup/src/html.rs`: how wrong HTML is read; `crates/xml`: how much entities may add |
| lxml | 6.2.1 | BSD-3-Clause | `crates/markup`: behaviour of its trees |
| dwml, as changed by DocVortex | | Apache-2.0 | `crates/equations/src/omml.rs` and tables in `data.rs` |
| pylatexenc | 2.11 | MIT | `crates/equations/src/data.rs`: which characters are which commands |
| latex2mathml | 3.81.1 | MIT | `crates/texmath`: LaTeX as MathML |
| unimathsymbols.txt (Günter Milde), as in latex2mathml | 2011 | LPPL-1.3+ | `crates/texmath/src/data/symbols.txt`: a table made from it, changed as its first lines say |
| mathml2omml | 0.0.2 | MIT | `crates/texmath`: MathML as Office Math, with its table of operators |
| pylatexenc | 2.11 | MIT | `crates/texmath/src/data/arguments.txt`: which arguments commands have |
| mammoth | 1.13.1 | BSD-2-Clause | `crates/mammoth` (from marker-rs): tables of Word files as HTML |
| python-docx | 1.2.0 | MIT | `crates/office/src/word`: which parts, styles and properties are found; `default-styles.xml` as published; `crates/render/src/docx`: how a document is written, and `empty.docx`, made from its template by `tools/gen_docx_template.py` |
| pypptx-with-oxml | 1.0.3 | MIT | `crates/office/src/slides`: which parts, shapes and places are found |
| openpyxl | 3.1.5 | MIT | `crates/office/src/sheet`: the values of a workbook, dates and number formats |
| FreeType | 2.14.3 | FTL ([text](vendor/freetype/FTL.TXT)): portions of this software are copyright © 2026 The FreeType Project (www.freetype.org) | `vendor/freetype` as published, only what is built; `crates/glyphs` |
| Raqm, as in Pillow | 0.11.0 | MIT | `crates/glyphs/src/layout.rs`: which parts of a text are shaped together |
| HarfBuzz, through the crate `rustybuzz` 0.20 (MIT) | | MIT | linked by `crates/glyphs` |
| metafile-render | 0.4.2 | MIT | `crates/metafile`, `crates/glyphs/src/find.rs`: drawings in WMF and EMF |
| resvg, with usvg and tiny-skia | 0.48.1 | Apache-2.0 or MIT; BSD-3-Clause | linked by `crates/media` |
| resvg_py | 0.5.0 | MIT | `crates/media`: which options it draws with |
| fontTools | 4.69.1 | MIT | `crates/ofd/src/font`: which fonts are refused, characters and boxes of glyphs; `crates/mathdraw`: how paths are read |
| Adobe Glyph List, through fontTools 4 | | BSD-3-Clause (Adobe) | `crates/pdfdoc/data/agl.txt` |
| Unicode Character Database, `EquivalentUnifiedIdeograph` | 17.0.0 | Unicode License v3 | `crates/pdfdoc/data/radicals.txt` |
| Starlette | 1.11.2 | BSD-3-Clause | `crates/server/src/http.rs`: which parts of a file a `Range` header asks for |
| Swagger UI, as in fastapi-offline 1.7.7 (MIT) | 5.32.6 | Apache-2.0 | `crates/server/assets`, part of the program |
| ReDoc, as in fastapi-offline 1.7.7 (MIT) | 2 | MIT | `crates/server/assets`, part of the program, without the address of its logo |
| SQLite, through the crates `rusqlite` 0.37 and `libsqlite3-sys` 0.35 (MIT) | 3.50.2 | public domain | the database of `crates/library`, part of the program |
| jieba | 0.42.1 | MIT | `crates/library/src/words.rs`: how Chinese text is divided into words; its dictionary and tables in `crates/library/assets/words.zz` |
| watchfiles | 1.3.0 | MIT | `crates/library/src/watch.rs`: which changes of a folder are left out, and how they are put together; the changes come from the crate `notify` 8 (CC0-1.0) |
| Rich | 15.0.0 | MIT | `crates/cli/src/library/show.rs`: how tables and boxes are set |
| ReportLab | 5.2.0 | BSD-3-Clause | `crates/typeset`: how paragraphs, tables and pages are laid out and how a PDF file is written; the widths and encodings of the standard fonts and the names of colours in its `src/data` |
| ziamath | 0.13 | MIT | `crates/mathdraw`: how formulas are laid out; the properties of operators in its `src/data` |
| ziafont | 0.11 | MIT | `crates/mathdraw`: the outlines and places of glyphs |
| STIX Two Math | 2.11 | OFL-1.1 ([text](licenses/stix-two-math-2.11.txt)) | `crates/mathdraw/src/data`, part of the program |
| DejaVu Sans | 2.37 | Bitstream Vera and Arev licences ([text](licenses/dejavu-fonts-2.37.txt)) | `crates/typeset/src/data`, part of the program |
| Droid Sans Fallback Full | | Apache-2.0 ([notice](crates/pdfdoc/data/DroidSansFallbackFull.NOTICE)) | `crates/pdfdoc/data`, part of the program |

The licence texts are in [licenses](licenses), those of the crates from crates.io in
[licenses/rust-crates.txt](licenses/rust-crates.txt). `tools/gen_licenses.py` collects them.
