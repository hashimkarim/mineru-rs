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

**By hand, in ordinary Rust.** No translated or generated program code, and no
emulation of Python's runtime, object model, standard library or C interface.
Blocks, spans, pages and documents are typed structs and enums. Work on pages
runs in parallel with bounded memory. Data tables may be generated.

An earlier attempt translated the Python with a program. It would have kept
Python's costs in time and memory and could not be maintained. It is in the
history before the commit "Start again by hand" and is no evidence of parity.

**Parity is judged at stage boundaries and in final outputs.** A detail of
Python (rounding, sort order, indexing by code point, how numbers are written)
is matched where it changes an output, in small tested helpers. Texts of errors
and internal types need not match.

**DocVortex's native core is used as it is.** It is public Rust under MIT (tag
`v0.10.0`). Its crates `docvortex-core` and `docvortex-pdfium` do not depend on
Python and are ordinary libraries here (`vendor/docvortex`). Its PyO3 binding is
not used; logic in it that MinerU reaches becomes ordinary Rust.

**The Python parts are ported as far as MinerU reaches them.** What runs is
traced on the corpora and through every option, so behaviour is ported and not
whole packages. pypdf, Pillow and pydantic are not ported as packages.

## An addition: the tier `paddleocr-vl`

MinerU has no such tier. Its specification is not MinerU but PaddleOCR's
pipeline PaddleOCR-VL 1.8 (class `PaddleOCRVL`, `pipeline_version="v1.8"`), as it
runs with its default options: PP-DocLayoutV4 finds the regions of a page, a
model with 0.9 billion parameters reads each region by itself, and the answers
become Markdown. All else in this document is about MinerU.

It is only used if it is named (`mineru-kit parse --tier paddleocr-vl`,
`mineru-kit models download --tier paddleocr-vl`). It is not in `Tier::ALL`, so the parse server,
router and library neither offer nor choose it, and what they answer stays that
of MinerU.

It writes Markdown, or with `--format zip` an archive with the files that the
tier `standard` has in it. `markdown.md` is PaddleOCR's Markdown there too, only
that it names the pictures, which are files in `images/`. `structured_content.json`
and `middle_json.json` are written as for the other tiers, from the regions that
PaddleOCR keeps, in the order of the Markdown. Every page of the document is in
them. `--format middle_json` is refused.

| Region of PaddleOCR | Kind in the archive | In the Markdown |
| --- | --- | --- |
| `text`, `vertical_text`, `abstract` | `text` | yes |
| `figure_title`, `vision_footnote` | `text`, as `standard` has captions and notes that belong to no figure. PaddleOCR does not say to which one they belong | yes |
| `doc_title` | `doc_title`, level 1 | yes |
| `paragraph_title` | `paragraph_title`, with the level of the Markdown, at most 6 | yes |
| `reference_content` | `ref_text` | yes |
| `content` | `index`, with an entry for each line | yes |
| `algorithm` | `code` | yes |
| `table` | `table`, as HTML. `standard` writes simple tables in the way of Markdown | yes |
| `display_formula`, `inline_formula` | `equation`, as LaTeX | yes |
| `image`, `chart`, `seal` | `image`, `chart`, `image` with the `sub_type` `seal` | yes |
| `header`, `header_image` | `header` | no |
| `footer`, `footer_image` | `footer` | no |
| `number` | `page_number` | no |
| `aside_text` | `aside_text` | no |
| `footnote` | `page_footnote` | no |
| `formula_number` | none. `standard` has no block for it either | no |

- A text that PaddleOCR reads together with others is in the block of the first.
  The others are there with their places, without text and with `continues_prev`.
- `header_image` and `footer_image` have no text and no picture, as they are not read.
- A picture in a table is in the HTML of the table, not in a block of its own.

**Pinned:**

| What | Version |
| --- | --- |
| paddleocr, paddlex | 3.8.0, 3.8.0 (Apache-2.0) |
| what they run on | paddlepaddle 3.3.1, opencv-contrib-python 4.10.0.84, numpy 2.3.5, Pillow 13.0.0, shapely 2.2.0, Python 3.13 |
| pictures of pages | pypdfium2 5.16.1 at 200 dpi, without the changes of size that MinerU makes |
| PP-DocLayoutV4 | `PaddlePaddle/PP-DocLayoutV4`, revision `d77d29861881a39d6ca2585a586c34d8e0caffb1` |
| the reading model | `PaddlePaddle/PaddleOCR-VL-1.8-GGUF`, revision `160d75aebaf1c56c6bd3b8b195e14d2a2b9b52a2` (Apache-2.0) |
| what runs it in the reference | llama.cpp b13721 (`llama-server -c 32768 -np 4 --temp 0`); here the build that is in use for the other tiers, b12503 |

**The layout model is the one that is there.** MinerU's ONNX file has the same
weights: the same three pages gave the same labels, corners within 0.003
pixels, scores within 0.000003 and the same queries, and between the queries that
count, all relations within 0.0005. PaddlePaddle and ONNX Runtime round
differently in the last digits. What comes before and after the model is
another matter: PaddleOCR shrinks pages in another way, uses one threshold (0.3)
and has rules of its own for regions that overlap. These are ported and are
apart from MinerU's.

**Taken over** is what the default options reach. **Left out:** straightening of
regions (`use_layout_deform`), the direction of pages and unwarping
(`use_doc_preprocessor`), reading of charts and seals and of text in pictures,
text with places (`spotting`), a whole page without layout
(`use_layout_detection=False`, `prompt_label`), division of formulas
(`layout_split_formula`), other thresholds, shapes and merge modes, joining of
tables and levels of titles across pages (`restructure_pages`,
`use_doc_postprocess`), numbers of formulas in Markdown, Markdown that is not
`pretty`, results as JSON, HTML, Word, Excel or pictures, and all other servers
and engines.

**Compared** by `parity/stage.sh paddleocr_vl` with PaddleOCR's own results
after each step, on the numbers that its layout model gave and with the answers
that its reading model gave, which `parity/paddleocr_vl_reference.py` keeps.

| Comparison | Result |
| --- | --- |
| `parity/stage.sh paddleocr_vl olmocr` | 208 of 210 pages equal in every step, letter by letter and pixel by pixel. The other two name fonts that they do not contain, see "Deliberate differences"; the command fails for these |
| `parity/stage.sh paddleocr_vl docs-small` (two documents, 24 pages) | equal in every step. With both real models, one of them is the same and the other differs in one formula |
| `KNOWN=2 parity/paddleocr_vl_zip.sh olmocr` and `parity/paddleocr_vl_zip.sh docs-small`: archives, from the same recorded results | 210 files (232 pages) good, the two that name fonts have no answers. The Markdown is PaddleOCR's and the plain one but for the addresses of pictures, all pictures are there, and the blocks have the kinds, order, places and texts of PaddleOCR's regions |
| `KNOWN=2 parity/paddleocr_vl_layout.sh`: the port's own layout model instead of kept numbers | the same regions in the same order on 208 of 210 pages, on 201 with the same pixels in every block. Corners differ by at most 0.771 pixels and scores by 0.036 |
| `parity/paddleocr_vl_real.sh`: both real models, on a graphics card | the same Markdown as PaddleOCR on 196 of 210 pages. 13 differ in a few characters, and one has a wrong table |
| `parity/score.sh port paddleocr_vl_real` | 81.9, where PaddleOCR has 82.2; the error of the sample is about 2.0 |
| Once, without a script here: 10 made pages with 35 pictures in tables, which the 210 lack; both programs with the same `llama-server` | the same Markdown, each picture in its cell |

| Tests | PaddleOCR | Port |
| --- | --- | --- |
| arxiv_math | 81.8 | 81.8 |
| baseline | 99.5 | 99.5 |
| headers_footers | 93.2 | 93.2 |
| long_tiny_text | 91.6 | 91.6 |
| multi_column | 76.5 | 76.5 |
| old_scans | 47.1 | 47.1 |
| old_scans_math | 80.3 | 80.3 |
| table_tests | 87.8 | 85.4 |

**Cost** on a Ryzen 7 3700X with a GeForce RTX 2080: a page takes 3.3 seconds
in the median, 4.0 on average and 16.2 at most (203 pages, without loading).
The peak on the 210 pages was 3.7 GB of memory and 3.1 GB on the card. On the
processor alone, 5 pages took 288 seconds with loading, 64 in the median, and
4.4 GB of memory.

## Licences of the dependencies that do work

| Package | Licence | What it is | Use here |
| --- | --- | --- | --- |
| docvortex 0.10.0 | MIT (parts Apache-2.0, BSD-3-Clause) | Python and Rust source | core reused, Python ported where MinerU reaches it |
| mineru-vl-utils 2.1.2 | Apache-2.0 | Python source | ported |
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
- **Installed:** `tools/package.sh` makes a folder with the programs, the
  libraries they load and all licences, `parity/package.sh` checks it. It runs with `env -i` and an empty HOME,
  without `env.sh`, and leaves no `Microsoft` folder there. The install size is
  that of this folder. It is 177 MB with the libraries for graphics cards, and
  121 MB without them (`--cpu`); models are downloaded separately.
- **Robustness:** one bad or hostile file never takes down the process, a batch
  or the server. Sizes read from a file are checked before allocating, and
  unpacked bytes are limited as they are unpacked. `parity/robust.py` checks it
  with files that crash PDFium, keep it busy for ever and take all memory.
- **The harness is itself tested:** every parity script deletes old output,
  fails on a crash and on missing or extra files, compares exactly, and is run
  against a crashing program and a small deliberate fault.
- `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` pass.
- An independent review has compared the port with the Python source.

## Status

| Component | State | Proof |
| --- | --- | --- |
| Reference environment, models | done | `parity/requirements.lock`; models by `mineru-kit models download --tier standard` |
| DocVortex's native core (`vendor/docvortex`) | in use by `pdfdoc` | with the rows below |
| `pdfobj`: objects, streams, pages and operators of a PDF, in place of pypdf | done for reading, with pypdf's repairs of damaged files | `parity/stage.sh objects`, per page its box, content, operators and fonts, or that pypdf cannot read them: 517 of 517 pages equal (sub10, docs, olmocr, hostile), and 5,485 of 5,485 of files damaged on purpose by `make_damaged.py` (400 in `damaged`, 3,000 in `damaged-small`) |
| `pdfdoc`: characters, lines, paths, images, forms, links and signatures of a page (`document/pdf`), with the fallback font | page reading, the choice between text and OCR, pictures of pages, properties and marked content done | `parity/stage.sh page`: 517 of 517 pages equal, floats bit by bit. `classify` (verdict and counts per sampled page) and `render` (scale, pixels, a WebP of a part): equal on sub10, docs, olmocr, hostile and DocVortex's 1,621 test PDFs. Files whose letters PDFium measures by what it measured before (its own fonts for any weight, in place of missing ones) are read in page order, by `Document::each`: `parity/stage.sh flash changing` and `basic changing`, 244 of 244 lines equal each in 123 files, whatever the number of cores. Pages are drawn apart from this, as Python draws them in other processes |
| `native`: blocks of a page from its characters and drawings (`analyzers/native/pdf`) | done: runs of text and their repairs, the evidence of a page, figures, tables, code, contents, headers, footers and notes, formulas, titles, paragraphs, lists, references, the pipeline that calls all steps, order, styles inside text, the judgement of how far a page can be trusted. Tagged structure is in the crate `tagged` | `parity/stage.sh risk`: the points of every page equal on sub10, docs, olmocr, hostile (517) and DocVortex's test PDFs (3,315). `parity/stage.sh STAGE` with the stages `lines`, `collect`, `tables`, `merge`, `materialize`, `early`, `marginals`, `formulas`, `titles` and `paragraphs`: every page of sub10, docs, olmocr and hostile (517) equal, floats bit by bit. `native` (all steps, then the pieces of text) is equal on the same 517 pages. They are also equal on `upstream-pdfs`, the 1,621 PDFs of DocVortex's own tests (3,315 pages; `parity/upstream/record.sh pdfs`), which hold the rare input that the other sets lack. `parity/stage.sh recover` reads regions of each page in every way there is (docs with `REGIONS=4`): equal. `parity/stage.sh recover_made upstream-tables`: 18,889 of 18,889 made tables equal, and every way finds tables there |
| `tagged`: PDFs that have a structure of their own (`document/pdf/{structure,marked_content,marked_visibility}.py`, `tagged*.py`), joined with `native` for what the structure leaves out | done; the list of elements that DocVortex adds as an extension and that MinerU does not write is left out | `parity/stage.sh tagged hostile docs olmocr upstream-pdfs`: objects, blocks and claims of every page and the final blocks with their points, 2,592 of 2,592 lines equal, floats and pictures bit by bit (121 of the files are tagged) |
| `blocks`: blocks and pieces of text, what follows once all pages are read (`postprocess`, `content/table`, normalisation) | done for PDF; the paths for documents without positions (`post/flow.rs`) in use for CSV | `parity/stage.sh pages`: the pages of the document equal on sub10, olmocr, hostile and docs (517); of 1,621 DocVortex test files 16 of 4,931 lines differ, in the language of code, which Python guesses with a model |
| `render`: Markdown, structured content, HTML, LaTeX, Word, EPUB, PDF and the content lists | done. The PDF writer (`render::pdf`, `typeset`, `mathdraw`) can only be reached as a library function, as in Python | `archive` below; `parity/stage.sh pages`: Markdown in both modes equal byte by byte on sub10, olmocr, hostile and docs (230 files); `parity/stage.sh to_html`: 12,000 of 12,000 lines equal on `documents` (2,000 random documents with wrong pictures, addresses and tables) and all equal on Python's results for DOCX, PPTX, OFD, web pages and sub10; `parity/stage.sh to_latex documents`: 6,000 of 6,000, pictures by pixels; `parity/stage.sh to_docx documents`: 4,000 of 4,000, part by part; `parity/stage.sh to_lists documents` (content lists): 8,000 of 8,000; `parity/stage.sh to_epub documents`: 4,000 of 4,000, part by part, PNG files by pixels. `parity/stage.sh to_pdf documents` (both layouts and every option, objects, operators and fonts of each file): 6,000 of 6,000; `parity/stage.sh drawn formulas` (formulas drawn for PDF files): 60,000 of 60,000. All of these stages are also equal on Python's own results for 18 to 24 corpora (`from-docx`, `from-made-xls`, `from-basic-olmocr` and so on): `to_html` 127,597 lines, `to_latex` 38,169, `to_docx` 25,489, `to_lists` 45,351, `to_epub` 25,455 |
| `vision`: the models (ONNX Runtime) | layout (PP-DocLayoutV4), finding and reading lines of text (PP-OCRv6), formulas (PP-FormulaNet plus-M lite) with the repair of their LaTeX, the language of code (Magika), lines on seals done | `parity/stage.sh layout`: every region equal on sub10, docs (209 pages, with `PAGES=100`), hostile and olmocr. `read` (strips of many sizes, text and score): equal on sub10 and hostile, with at most four threads per model, which is also Python's default; from six on ONNX Runtime's last digits change. `parity/stage.sh stuck tokens` (when a formula that repeats itself is cut off): 40,000 of 40,000 made rows of tokens. `PAGES=4 parity/stage.sh mfr sub10` (pixels the model sees and LaTeX of every formula, and of pieces that are none): 10 of 10. `parity/stage.sh latex latex`: 80,000 of 80,000 made formulas repaired alike |
| `tables`: cells of tables on pictures (`model/table`): the model for drawn lines (UNet), the one for tables without lines (LynxTSR), the choice between them | done | `parity/stage.sh cells`: equal on sub10, olmocr (210 files) and, with `PAGES=40`, docs, on the first pages; `PAGES=4 parity/stage.sh cells sub10` (HTML from each model alone and from both together, with and without pictures and formulas in the cells): equal for all 4 tables |
| `mineru`: repair of lines that lack characters (`flash_unicode_repair.py`) | done | `parity/stage.sh repair`: the pages and Markdown of files with such lines equal on sub10, docs, olmocr and hostile, and on all of DocVortex's test PDFs but for the language of code |
| `mineru`: doubtful pages laid out anew with the layout model (`flash_layout.py`, `flash_layout_fill.py`) | done | `parity/stage.sh fill` treats every page as doubtful and compares its blocks, their pictures, the characters that no region holds and the verdict on the exchange: equal on sub10, hostile and olmocr (225 pages) |
| `paginate`: long pages of PDF files (`document/{pdf_pagination,_vector_pdf,_single_image_pdf}.py`, `parser/pagination.py`) | done | `parity/stage.sh long long long-mixed`: where each new page is from, the plan, and the size, text and every drawn pixel of each page: 543 of 543 and 454 of 454 lines equal for two sets of 137 files (`make_long.py`: joined pages, vector pages, single pictures, turned, cropped, with layers, forms, patterns, damaged), whole and without their first page. The same on sub10, docs-small, docs, hostile and olmocr, where nothing is long enough to divide |
| `office::csv`, `pack`, `codec`: CSV and TSV; packages and compound files; old encodings | done; the other formats have rows of their own | `parity/stage.sh flash csv`: 956 of 956 lines equal for 506 files (106 of other projects, 400 random ones) |
| `paginate`: pictures as input, long ones and leaflets divided into pages (`document/{image_pagination,_wide_folds,_streaming_png}.py`), files' kinds from their content (`document/detection.py`) | done but for the kinds of packages (office files, books) | `parity/stage.sh image images made-images`: kind, plan, size and every drawn pixel of each page equal for 117 and 107 files (`make_images.py`: long, wide, turned, with profiles, damaged, over 80 million pixels), with and without dividing: 699 of 699 and 860 of 860 lines |
| `markup`, `mathml`, `media`: HTML as lxml reads it, its styles, main text and blocks; MathML; pictures in documents, SVG as PNG | HTML files, web archives (MHTML), EPUB books and MinerU's own HTML done | `parity/stage.sh flash made-wire` (5,445 pages that MinerU writes, by `make_wire.py`, two thirds of them with something changed): 10,886 of 10,886 lines equal; `parity/stage.sh dom`: all trees equal; `parity/stage.sh flash web html weasy made-html made-svg`: 14 of 14, 1558 of 1558, 3984 of 3984, 5868 of 5868 and 1236 of 1236 lines equal (6,396 files, 3,618 of them random); `parity/stage.sh flash epub packages mhtml made-mhtml`: 97 of 97, 2640 of 2640, 3 of 3 and 5049 of 5049 lines equal (5,051 files; the made archives include wrong ones) |
| `equations`: formulas of Word (OMML) and MathType (MTEF 3 and 5, in objects, WMF and GIF pictures) as LaTeX | done | `parity/stage.sh equations equations`: 80,085 of 80,085 formulas equal (80,000 random ones, some damaged, by `make_equations.py`; 85 of real files). A formula with half of a surrogate pair stops Python when it writes the results; the port reads it as no formula |
| Comparison scripts (`parity/stage.sh`, `compare.py`) | in use | An error on both sides only counts as equal if `parity/errors/` lists it: per request for the servers and commands (`parity/meant.py`), per corpus for the stages. `parity/selftest.sh`: each of 19 scripts (`page`, `flash`, `basic`, `archive`, `to_html`, `exits`, `hardware`, `config`, `vlm_server`, `options`, `remote`, `assist`, `file_parse`, `router`, `library`, `api`, `cost`, `robust`, `planes`) passes as it is, and fails with a program that crashes and with each small fault put into its output. `hardware` measures speed, so it only passes on a machine that does nothing else |
| `mineru::pdf`, `mineru-kit parse`: `flash` | done for text and scans (lines, tables' orientation, straightened pages), page ranges, zip output, long pages | `parity/stage.sh flash`: middle JSON and Markdown equal on olmocr (420 of 420 lines in 210 files), sub10 (20 of 20), docs (10 of 10 in five documents, 292 pages), docs-small (4 of 4), hostile (10 of 10), long and long-mixed (272 of 272 each). `parity/stage.sh archive`: every file in the zip archive, with the pictures byte by byte, for all pages and for `-p 1,3-4,r2`: equal on sub10 (98 of 98 files), hostile (30 of 30), docs-small (273 of 273), docs (494 of 494), long (4190 of 4190) and pictures (images 530 of 530, made-images 949 of 949) |
| `mineru-kit parse`: `basic` | done but for what `flash` lacks too | `parity/stage.sh basic`: middle JSON and Markdown equal on sub10, hostile, docs-small (17 files) and on 8 made pages with seals (`make_seals.py`); olmocr 420 of 420 lines in 210 files; docs 10 of 10 lines in five documents (292 pages). `archive_basic`: sub10 106 of 106 files, hostile 30, docs-small 278, images 530, made-images 949, all equal |
| Bent lines on seals (`seal_crop.py`, `seal_det_warp.py`) | done | `parity/stage.sh bent bent`: all pixels of about 20,000 cut lines equal (`make_bent.py`) |
| `vlm`: what the large model is asked and what its answers mean (`mineru_vl_utils`: `mineru_client.py`, `post_process`) | done but for joining tables across pages, which MinerU leaves off | with the row below |
| `mineru::{high,review}`: the tiers `standard` and `advanced` | done | `parity/stage.sh high …` and `xhigh …`, with the answers that the large model gave to Python (`parity/answers.py`): middle JSON and Markdown equal for both tiers on sub10 (20 of 20 lines), docs-small (4 of 4), hostile (10 of 10), docs (10 of 10, 292 pages), seals (16 of 16) and olmocr (420 of 420); `high images`: 230 of 230 |
| `paddle`, `vision::layout::paddle`, `mineru::paddleocr_vl`: the tier `paddleocr-vl`, which follows PaddleOCR | done for PDF files and pictures on this computer, with the formats `markdown` and `zip` | see "An addition" above; `parity/selftest.sh paddleocr_vl paddleocr_vl_zip`: both pass as they are and fail with 8 and 7 faults. Tried with graphics card and processor on Linux only |
| `vlm::{client,local}`: the large model on this computer (llama.cpp's `llama-server`, the build that Python loads) or on a server | done, also on graphics cards when the other models are on one | on sub10 with the real model (Vulkan, tier `standard`) nine of ten middle JSON files are equal to Python's; in the tenth one word differs, which also changes in both programs with the questions that share a batch, and is equal when the file is converted alone. Server: `parity/http_client.py` with recorded answers, ten cases with names, keys, failures and cut-off answers: same questions, same results |
| `config`: `config.yaml` and `MINERU_…` variables (`config.py`) | done for reading | `parity/config.py`: 2,967 of 2,967 combinations equal |
| `fetch`, `mineru-kit models`: models from Hugging Face or ModelScope (`model/{registry,download,_release,_download_manifest}.py`) | done | `models show` and `models verify` print what Python prints; files fetched from both sites pass Python's `models verify`; a cut-off download goes on (unit test) |
| `mineru-kit vlm-server` | done for llama.cpp | `parity/vlm_server.py`: the options for llama.cpp equal in 756 of 756 combinations of options and variables, 29 of them on the graphics card because the other models are |
| `office::word`, `mammoth`, `equations`: Word files (DOCX) with lists, tables, formulas of Word and MathType, charts, headers and footers | done | `parity/stage.sh equations equations`: 80,085 of 80,085 lines equal; `parity/stage.sh flash docx` (511 files): 996 of 996 lines equal |
| `office::slides`: PowerPoint files (PPTX) with titles, lists, tables, charts, pictures, formulas and notes, and the repair of damaged ones | done | `parity/stage.sh flash pptx` (336 files): 658 of 658 lines equal; `flash made-pptx` (800 made by `make_pptx.py`: nested groups, places in layouts and masters, lists, links, tables, lost parts, the strict form): 1,528 of 1,528 |
| `office::xlsx`, `office::grid`: Excel files (XLSX) with their tables, links, rich text, charts, pictures, formulas and pictures in cells; the search for tables in a sheet is DocVortex's own core | done but for `picture.xlsx`, see below | `parity/stage.sh flash sheets` (500 files): 1,000 of 1,000 lines equal; `flash xlsx` (441 files): 841 of 843, the other two are of that file; `flash made-xlsx` (800 made by `make_xlsx.py`): 1,575 of 1,575; `flash broken-zips`: 33 of 33 |
| `office::odf`: OpenDocument files (ODT, ODS, ODP) with their styles, lists, notes, tables, charts, formulas, pictures, slides and kinds of pages | done | `parity/stage.sh flash odt` (707 files): 1,366 of 1,366 lines equal; `flash ods` (122): 241 of 241; `flash odp` (30): 60 of 60; `flash made-odf` (900 made by `make_odf.py`): 1,770 of 1,770 |
| `office::rtf`: Rich Text Format with its fonts and code pages, styles, lists, tables, notes, links, formulas, pictures, headers and footers | done | `parity/stage.sh flash rtf` (63 files): 123 of 123 lines equal; `flash made-rtf` (1,500 made by `make_rtf.py`): 2,997 of 2,997 |
| `office::xls`, `office::legacy`: Excel files of 1993 to 2003 (XLS) with their number formats, rich text, links, merged cells, text boxes, pictures, formulas and charts; OfficeArt records | done | `parity/stage.sh flash xls` (457 files): 890 of 890 lines equal; `flash made-xls` (1,500 made by `make_xls.py`): 2,818 of 2,818 |
| `office::doc`: Word files of 1997 to 2003 (DOC) with their styles, lists, fields, tables, notes, sections, headers and footers, pictures, formulas and charts | done | `parity/stage.sh flash doc` (215 files): 403 of 403 lines equal, 27 of them refused by both; `flash made-doc` (1,500 made by `make_doc.py`, with charts of Excel and Microsoft Graph): 2,957 of 2,957 |
| `office::ppt`: PowerPoint files of 1997 to 2003 (PPT) with their masters, titles, lists and numbering, links, tables made of shapes, pictures, formulas, charts and notes, and the search for slides in damaged files | done but for one drawing, see below | `parity/stage.sh flash ppt` (169 files): 311 of 311 lines equal, 27 of them refused by both; `flash made-ppt` (1,500 made by `make_ppt.py`): 2,931 of 2,933, the other two have the drawing under "Deliberate differences" that Python stops at |
| `ofd`: OFD files with their templates, fonts, text, tables made of lines, pictures, and pages of only paths as pictures | done but for damaged CFF fonts, see below | `parity/stage.sh flash ofd` (87 files): 164 of 164 lines equal, 10 of them refused by both; `flash made-ofd` (1,500 made by `make_ofd.py`, with 400 made fonts): 2,846 of 2,847. The boxes of 885,064 glyphs in 463 fonts are equal but for 2 in that one font |
| `texmath`: LaTeX as MathML and Office Math (`latex2mathml`, `mathml2omml`, with DocVortex's repairs) | done | `parity/stage.sh omml formulas latex`: 60,000 of 60,000 formulas made by `make_formulas.py` and 80,000 of 80,000 made by `make_latex.py` equal, letter by letter |
| `metafile`: drawings in WMF, EMF and EMF+ as SVG with a picture inside, or as PNG (`metafile-render`) | done | `parity/stage.sh drawing drawings`: 8,178 of 8,180 lines equal in 2,045 files (177 out of office files, 1,200 made by `make_drawings.py` and 668 damaged ones), the SVG letter by letter and the pictures pixel by pixel. The other two are of one file, which is under "Deliberate differences" |
| `glyphs`: texts in drawings, measured and drawn as Pillow does | done | `parity/stage.sh letters letters`: 19,952 of 20,000 random texts equal in size and every pixel; the others are under "Deliberate differences" |
| `server`, `mineru-kit api-server`: the parse server with tasks, uploads, files from the web, results in all formats, keys and the pages at `/docs` and `/redoc` | done | `parity/api_server.py`, in a network of its own: status, headers that matter and content of the answers to 256 requests (tier `flash`), 273 (`basic`) and 15 with a key equal; results file by file, pictures by their pixels. `parity/api_times.py`: files that take too long 9 of 9, results that expire 11 of 11, models loaded in advance or missing 14 of 14 |
| `client`, `mineru-kit parse --remote`: conversion on a parse server, with uploads, broken connections and moved results | done; not compared with the official service, as no document may go there | `parity/remote.py`, both programs with Python's server, the port's, and one that plays 39 kinds of faults: 96 of 96 results and lists of requests equal, 29 of the 56 results being errors that are meant |
| `server::file_parse`, `mineru-kit file-parse-server`: one request, with the result as the answer | done | `parity/file_parse.py`: status, headers and content of the answers, before Python's parse server and one that plays faults, with both programs killed in the middle and each going on with the folder of the other: 232 of 232 equal |
| `server::router`, `mineru-kit router`: one address for several parse servers, with servers of its own that are started again if they end, and the interface that adds and removes servers | done; `--local-gpus auto` starts one server, as Python's does without PyTorch; `--reload` is left out | `parity/router.py`, in a network of its own: `usual` 256 of 256 answers equal, `own` 29 of 29 (with a server killed at work), `keys` 68 of 68, `faults` 86 of 86 and the outcome for 40 faults as in Python or as under "Deliberate differences" |
| `library`, `server::library`: the document library with its database, queue, folders that are followed, search, and server on a socket or port | done; results of MinerU 3 and of the first 4.x are read again instead of converted | `parity/library.py`, in a network of its own, with a home for each program: `api` 2,446 of 2,446 answers equal (files of every kind, results by page and block, search, rules, settings, followed folders, cleaning up, and the pictures of pages and blocks of PDFs with forms, tiny and uneven pages and image files, pixel by pixel), `swap` 76 of 76 with each program in the home that the other left, `managed` 47 of 47 with the parse server that the library starts (`basic`) |
| `mineru`: the commands for the library, in English and Chinese | done; its colours and the breaking of lines on a terminal only looked at | `parity/library.py … cli`: output, errors and exit codes of 217 calls equal |
| `mineru-api`, `mineru-router`, `mineru-models-download`, `mineru-openai-server` | done, as links to `mineru-kit`, on Windows as small programs that run it | made by `tools/package.sh` |
| `gpus`, `vision::card`, `mineru::device`: the models on graphics cards (WebGPU part of ONNX Runtime, Linux), whether to use one, and the times that decide for cards without memory of their own (`model/runtime/{webgpu,vulkan,gpu_hardware,onnx_device,rec_calibration}.py`) | done for Linux, tried on one card (RTX 2080) | `parity/card.py`, middle JSON of both programs on that card: `flash` and `basic` docs and hostile 10 of 10 files equal each, `basic` sub10 10 of 10, docs-small 2 of 2, olmocr 210 of 210; `standard` sub10 8 of 10, and the other two are equal when converted alone (one word and one comma change with the questions that share a batch). Time on docs and hostile: `flash` 193 s in Python, 28 s in the port; `basic` 267 s and 107 s, on olmocr 297 s and 237 s. On sub10: `basic` 17.8 s and 13.4 s; `standard` 57.8 s and 32.8 s (single runs). Other cards were not tried |
| `mineru-kit hardware detect` and `info` | done | `parity/hardware.py`: 84 of 84 answers, texts and settings files equal: as the machine is, with settings and variables, without a driver, and with a Vulkan library (`fake_vulkan.c`) that calls the card integrated, virtual, small or without memory |
| `assist`: a language model on a server that is asked for the levels of titles and for table cells that go on over a page (`postprocess/{llm_aided,title_leveling}.py`, `table_merge/llm_cell_merge.py`); off unless the settings turn it on | done; tried with a made-up server on this machine only, never with a real model | `parity/assist.py`: all questions, the middle JSON and the Markdown equal in 9 of 9 cases on docs (292 pages, 36 questions), with a server that is busy, breaks off, refuses, thinks aloud or answers what does not fit. `parity/stage.sh judged answers`: what 40,000 made answers mean, most of them damaged: 39,987 equal, the others are under "Deliberate differences" |
| Options, variables and settings of `mineru-kit parse` | done | `parity/options.py`: middle JSON or Markdown equal in 20 of 20 cases (resolution, small pages, size of a window, `--ocr-mode`, `--pages`, trust in layouts, turned pages, marks of formulas), each of which changes the result or is marked as not doing so |
| How `mineru-kit` ends, `version` | done | `parity/exit_codes.py`: 56 of 56 calls, right and wrong ones, end with the same status, but for one that is named there |
| Texts of `mineru-kit` in English and Chinese | done | `parity/texts.py`: 46 of 46 outputs and errors equal, but that the port has no version of Python to name |
| Unseen files: not looked at while porting | equal but for the damaged files under "Deliberate differences" | `parity/stage.sh flash damaged`: 724 of 728 lines equal, and `basic damaged`: 726 of 729, in 400 PDF files with bytes changed, lost or doubled, passwords, turned pages, odd sizes and pages in another order (`make_damaged.py`), the other lines are of three files; `flash scripts` and `basic scripts`: 28 of 28 lines each for 14 articles in as many scripts, from Amharic to Thai; `flash upstream-pdfs`: 3,237 of 3,237 lines equal in DocVortex's 1,621 test PDFs; the writers on 2,000 new made documents (`documents-new`): `to_pdf` 6,000 of 6,000, `to_html` 12,000 of 12,000, `to_latex` 6,000, `to_lists` 8,000, `to_docx` and `to_epub` 4,000 each, all equal |
| Workspace checks | pass | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (90 suites), `tools/package.sh` with and without `--cpu`, `parity/package.sh` |
| Files that crash, hang or take all memory, and what else the port promises as a program | done | `unshare -rn python parity/robust.py <mineru-kit>`, in 15 parts: 70 of 70 checks, among them files larger than the memory, what a reading process may send, how quick the library stays while it reads a slow file, and names that are no text. With the builds that were reviewed, these parts failed |
| Packages for Windows (x64) and macOS (arm64) | done, on the processor | `.github/workflows/package.yml` on GitHub's machines (Windows Server 2025, macOS 26, Ubuntu 26.04), run 52629968201: `tools/check_package.sh` (files, folders, parse server, library, and one page with `standard`) and `tools/check_protection.py` (files that crash, hang or take all memory) pass on all three; `tools/check_events.ps1`: ONNX Runtime alone sends 3 events to Windows, the port none. `parity/systems.py` compares the outputs with those of the Linux package, see "Between systems". All tests of the workspace pass on the three: `ci.yml`, run 52628174334 |
| Entities in Word files, and where libxml2 refuses them | done | `parity/stage.sh flash entities` (200 made by `make_entities.py`): 296 of 296 lines equal, 104 files refused by both |
| Odd pictures: TIFF in all packings, wide numbers, planes | equal but for one damaged JPEG, see below | `parity/stage.sh flash odd-images`: 532 of 533 lines in 309 files; `parity/planes.py`: 18 of 18 files |
| Independent reviews against the Python source | done, for `58e2d96` with 14 findings and for `42019d2` with 10; all are settled | Its files and its fresh Python results were compared again after that: in `flash` 2,399 of 2,429 files equal, 18 of the others odd pictures and 2 damaged PDFs that are under "Deliberate differences", and 10 without a result from Python; in `basic` 40 of 40 |
| Accuracy (olmOCR-Bench, the sample of 210 pages) | equal in all tiers | `parity/score.sh <side> <stage>`, Python and the port: `flash` 44.5 and 44.5, `basic` 73.3 and 73.3, `standard` 80.0 and 80.0, `advanced` 79.0 and 79.0, with the same count in every group of tests |

## Cost

`parity/cost.py`, the port and Python in turns on the same files, on a Ryzen 7
3700X (8 cores, 16 threads) with no graphics card visible. Each cell is wall
time in seconds / CPU time in seconds / peak memory of all processes in MB,
the median of three runs. `sub10` is ten PDFs of one page, `resnet` a paper of
12 pages with text, `naca` 12 scanned pages, `census` a report of 62 pages and
`nist` one of 183 (one run each). Loading the models is included. `standard` and
`advanced` were measured once, before files were read in a process of their own;
nearly all of their time and memory is that of the large model.

Four cores and at most 8 GB of memory without swap (`--limit 3 0-3`). No run
of either program was stopped by the limit. The port was measured again after the
second review, `basic` in two runs, on census in five. The peak of `basic` depends
on which regions of the pages are read at the same moment: on census it was
between 3,594 and 4,478 MB, the highest that was seen for any file:

| Tier | Files | Python | Port | Wall time |
| --- | --- | --- | --- | --- |
| `flash` | sub10 | 8.07 / 17.5 / 1,323 | 4.98 / 11.0 / 1,112 | 1.6 times as fast |
| `flash` | resnet | 7.04 / 7.9 / 518 | 1.11 / 2.0 / 374 | 6.3 |
| `flash` | naca | 25.51 / 86.6 / 2,314 | 20.27 / 70.4 / 1,740 | 1.3 |
| `flash` | census | 110.89 / 144.6 / 1,824 | 22.07 / 55.9 / 1,107 | 5.0 |
| `flash` | nist | 48.32 / 75.8 / 2,130 | 20.26 / 48.0 / 1,067 | 2.4 |
| `basic` | sub10 | 52.97 / 180.0 / 4,617 | 47.81 / 161.3 / 3,075 | 1.1 |
| `basic` | resnet | 28.14 / 77.8 / 4,335 | 19.76 / 62.5 / 2,672 | 1.4 |
| `basic` | naca | 112.03 / 406.5 / 4,321 | 100.55 / 345.0 / 2,866 | 1.1 |
| `basic` | census | 195.34 / 673.8 / 6,591 | 143.68 / 516.2 / 4,217 | 1.4 |
| `basic` | nist | 214.17 / 598.8 / 5,698 | 142.91 / 505.2 / 2,945 | 1.5 |
| `standard` | sub10 | 844.27 / 2,947.6 / 3,488 | 733.87 / 2,887.3 / 3,293 | 1.15 |
| `advanced` | sub10 | 1,464.02 / 5,207.1 / 3,392 | 1,283.04 / 5,059.0 / 3,255 | 1.14 |

All cores, no limit (`3 0-15`):

| Tier | Files | Python | Port | Wall time |
| --- | --- | --- | --- | --- |
| `flash` | sub10 | 7.94 / 19.1 / 1,308 | 4.47 / 12.2 / 1,096 | 1.8 times as fast |
| `flash` | resnet | 7.33 / 10.0 / 519 | 1.11 / 2.4 / 511 | 6.6 |
| `flash` | naca | 22.76 / 85.9 / 2,325 | 16.23 / 84.3 / 1,715 | 1.4 |
| `basic` | sub10 | 51.16 / 178.9 / 4,509 | 36.87 / 172.9 / 3,325 | 1.4 |
| `basic` | resnet | 28.10 / 79.8 / 4,334 | 15.50 / 71.6 / 3,405 | 1.8 |
| `basic` | naca | 107.07 / 400.9 / 4,233 | 72.29 / 424.5 / 3,576 | 1.5 |

Where the models do nearly all the work, both programs run the same models in
the same ONNX Runtime and llama.cpp, so the gain is small. The port takes more
CPU time than Python for `basic` on naca with all cores.

Reading each file in a process of its own costs little. `BEFORE=<folder with the
earlier programs> parity/cost.py --limit … 0-3 flash`, before and after it:

| Files | Before | After |
| --- | --- | --- |
| resnet (5 runs) | 1.17 / 2.1 / 402 | 1.13 / 2.1 / 393 |
| sub10 (3 runs) | 4.84 / 10.7 / 943 | 4.99 / 11.0 / 1,106 |
| nist (3 runs) | 19.52 / 46.4 / 1,394 | 20.48 / 48.3 / 1,104 |

What the port writes does not depend on the number of cores:
`parity/cores.py` gave equal results for 56 of 56 files in `flash` with 1, 2, 3,
4, 6 and 8 cores, and for 10 of 10 (sub10) in `basic` with 1, 2, 3, 4, 6 and 8.

## Between systems

The packages convert the same 6 files on each system with `flash` and `basic`: arXiv
1512.03385, a picture of text in several scripts, a web page, a Word file, a
PowerPoint file and a book (EPUB); and one page with `standard`. `parity/systems.py` compares Markdown, middle
JSON, structured content and pictures; `parity/systems.known` lists what may differ.
Run 52629968201, against the Linux package:

| | Windows | macOS |
| --- | --- | --- |
| Files that are the same | 77 of 93 | 75 of 93 |
| Text that differs | none | none |
| Positions that differ | 9 in middle JSON, by 0.001 of the page | 11 in middle JSON, by 0.001 of the page |
| Pictures that differ | figures on 3 pages of the arXiv paper | the same, and one more figure |

- Three pages of that paper name Helvetica and Times-Roman and do not contain them.
  PDFium takes such fonts from the system, and each system has others. So the
  labels in those figures look different, and the edges found for a few blocks move.
- One more figure on macOS differs in 0.14 % of its pixels, by at most 26 of 255. It
  is drawn by PDFium's build for ARM.
- ONNX Runtime gives the same numbers on Windows as on Linux, bit for bit, for the
  models that find and read lines on that picture. On macOS they differ by at most
  0.000008 and 0.000034. No text, line or box of the files changes by that.
- `ort` lets ONNX Runtime choose a device if nobody does. On macOS that is CoreML,
  which moved scores by up to 0.15 and read other text. So the port asks for the
  processor.

## Deliberate differences

- The large model runs in a process of its own: `llama-server`, from the same
  build of llama.cpp that Python loads into its process. It is asked the same,
  listens on this computer only, with a key that no other process knows, and
  ends with the program. It gets as many threads as the program may use cores;
  Python always takes all cores of the machine.
- If `llama-server` ends by a fault, the parse server fails the files that were
  in it and starts it again for the next one. Python's refuses all work with
  `engine_dead` until somebody restarts it.
- The parse server sends results as they are. Python compresses them once more
  if the caller accepts gzip, though they are mostly archives. The page at
  `/docs/oauth2-redirect` is left out: the server has no such login.
- A result from a parse server whose compressed data is damaged is loaded
  again, like one with a wrong checksum. Python only tries again for the latter
  and stops at the former with an unexpected error.
- The router loads each result from its parse server as soon as it is there.
  In Python it stays there and is lost with that server. So the port's says when
  a result expires, gives parts of it as the parse server does, and a server
  can be removed when its last file is done. It tries again what failed for a
  moment, where Python's gives up, and fails files whose result is damaged.
  Of what the caller sends, it passes on the login only.
- Every file is read in another process (`mineru::apart`), from its path, and that
  process also writes the result: what is in the file, PDFium and all that
  follows. The models stay in the process that was started, which
  runs them for the others, so each is in memory once. Python only draws pages
  in processes of their own, and stops itself where opening or loading a page
  takes all memory. A file at which such a process crashes, takes longer than
  `MINERU_PDF_RENDER_TIMEOUT` seconds (300) for one step of PDFium, or needs more
  memory than there is, for the machine or the control group, fails alone, with
  `parse_failed` or `resource_limit`. The next file gets a new process.
  The time limit is for every step of PDFium, also for opening a file and for the
  text of a page. In Python it is for drawing only, and a page whose text takes
  longer than that is waited for.
- What the reading process sends is limited, so that a fault in it does not take
  the other one down: it fails if nothing comes from it for 120 seconds (it says
  every 5 that it is at work), if a message would take more than half of the free
  memory, or if it asks more than 1,024 questions at once.
- In the process that was started stay: the parsed documents of the library, which
  it stores, searches and writes as Markdown in parts; archives with results of
  other servers, whose files are only unpacked if memory allows; and joining the
  parts of a PDF that was divided for another server. None of it reads the
  file itself.
- The system keeps the memory of a reading process within its limit on Linux
  (`RLIMIT_DATA`) and Windows (a job object). macOS has nothing like it: there
  the process that was started looks every 50 milliseconds at what the other one
  has, and ends it above the limit. A file that takes a lot in between can go
  over it for that long. On Windows a job object also ends the reading process
  and `llama-server` with the program that started them; on macOS a reading
  process ends when its connection does, and a small shell that waits for the
  program ends `llama-server`.
- A request to a server that is not a file (JSON, settings) may have 64 MB. The
  answer to a longer one is 413; Python takes any size into memory.
- A scan of the library counts files whose names are not UTF-8 as errors and goes
  on, as its database holds text. Python's scan fails there and leaves out all
  that comes after. `mineru-kit parse` takes any name, as Python's.
- A batch of `mineru-kit parse` goes on after such a file. Python's ends there,
  as after every `parse_failed`.
- A server that is told to end (SIGTERM, Ctrl-C) stops the files that it reads
  and ends with status 0. A second signal ends it at once, whatever it waits
  for, with status 130, and still removes its temporary folder. Python's ends by
  the signal, or, if a file took too long, goes on with it.
- The library only asks the remote server (`https://mineru.net/api` if no other
  is set) what it can do if the user has set one up, by an address, a key or a
  rule with `remote`, or when something is to be converted there (`--remote`).
  Python's asks it at the start and then every 30 seconds, whoever uses it. So
  the hint that `--remote` could be used is only given if it was set up.
- TIFF files with a plane for each colour, and those with packed 32 bit numbers
  whose higher byte comes first, get the pixels that are in them. Pillow stops
  at most of the former ("unknown raw mode"), reads those of 16 bits wrongly,
  and turns the bytes of the latter twice. `parity/planes.py` writes such files
  in the usual order, where the port draws from the old what Python draws from
  the new: 18 of 18 files.
- A parse server that the router started ends when its input does, which the
  system also closes if the router is killed.
- A web archive (MHTML) that only holds a page gets names of links that depend
  on the address of the file. In a file that was sent to Python's server that is
  a new temporary folder each time; the port takes no address.
- Of what Python notes in `config.yaml`, the port leaves out which site it
  loaded models from.
- Models run on graphics cards with Linux only. Python uses DirectML with
  Windows, and Metal for llama.cpp with macOS; the port reports
  `unsupported_platform` there and uses the processor, as the machines of GitHub
  that it is tested on have no real card. So it loads the usual build of ONNX
  Runtime 1.32.0 on Windows, where Python has `onnxruntime-windowsml`, and the
  package for Windows leaves out llama.cpp's library for Vulkan. The variants
  of MinerU for CUDA and PyTorch are left out.
- Intel Macs are out of scope: ONNX Runtime 1.32.0 has no build for them.
- On Windows, archives cannot hold links, so `mineru.exe` and the others are a
  small program that runs `mineru-kit.exe` under their name. A file that
  `mineru parse -o` writes ends its lines as on Linux (`\n`), where Python's
  would have `\r\n`, as its source says; those of `mineru-kit parse` are the same
  in both. The programs that need Microsoft's C++ runtime have it next to them.
- On Windows the library only listens on a port, as Python has no Unix sockets
  there either.
- If the model for formulas cannot be loaded on the graphics card, the port says
  so and reads them on the processor. Python stops with an error.
- These variables have no effect, as the port has nothing that they are for:
  `MINERU_PDF_RENDER_THREADS` and `DOCVORTEX_PDF_RENDER_{BACKEND,THREADS}`
  (processes that draw pages; the port reads and draws those of a file in one),
  `MINERU_TABLE_DEVICE` (CUDA for tables), `MINERU_DEVICE_MODE`,
  `MINERU_VIRTUAL_VRAM_SIZE`, `MINERU_VLLM_DEVICE`, `MINERU_LMDEPLOY_…` (PyTorch
  and engines in Python), `MINERU_MALLOC_TRIM`, `MINERU_MAX_CONCURRENT_WINDOWS`
  and `MINERU_ENABLE_…_INFERENCE_LOCKS` (speed only), and those for debugging
  (`MINERU_ONNX_PROFILE_DIR`, `MINERU_PROFILE_STAGES`, `MINERU_SEAL_OCR_DEBUG…`,
  `MINERU_VL_DEBUG_ENABLE`).
- `mineru-kit hardware info` says nothing about Python, PyTorch, or a process
  of its own for each question, as the port has none of them. It asks
  `llama-server` for its cards; Python fails to load the llama.cpp that it
  comes with (`Cannot find the packaged ggml device registry library`).
- HTML is cleaned with `ammonia` 4.2.7. Python's `nh3` 0.3.8 holds 4.2.5, which
  was withdrawn for faults in elements that MinerU does not let through.
- The engines vLLM, LMDeploy and MLX, which are Python programs, and the small
  models in PyTorch are not started by the port. A server that runs one of them
  can be used through `model.vlm.server_url`.
- An Excel file is read even if openpyxl refuses it for something that no
  output shows, such as an unknown attribute of a style. Of 941 files in the
  corpora this concerns one, `picture.xlsx`.
- A sheet in which many cells share one long text is refused when its tables
  would not fit in memory. Python needs more than 18 GB for
  `poc-shared-strings.xlsx`, a file of 110 kB, which is not in the corpus.
- A property of an old Office file that claims to have billions of items is
  left out. Python works through all of them: it did not finish
  `cf5f6fde99a8b3ea5a4946c258b7abad6f30b0c5.ppt`, a file of 10 kB, in three
  minutes and 1.7 GB, so that file is not in the corpus.
- In an OFD file, a character whose outline in a CFF font is damaged gets the
  box of a character without an outline. fontTools draws some of these, such as
  outlines without a first point. This moved one box in 1,587 files, by 0.002
  of the page.
- A drawing (SVG) inside a document never loads another file; Python's library
  would read any path that the drawing names.
- A formula on a slide that the first converter of LaTeX cannot turn into
  anything, though it has text, shows that text. Python then asks a second
  converter, out of python-pptx. No file that was compared has one.
- What a badly damaged answer of the language model for titles and table cells
  means is found by a small reader instead of `json_repair`. In 13 of 40,000 made
  answers, with loose brackets or letters between the members, only one of the
  two programs makes sense of it. Such an answer is then asked for again.
- Help texts are plain, without Typer's frames.
- PDF files: a colour in a formula is read as a name, a number such as `#0b6fc2`
  or `rgb(…)`. ReportLab also reads `cmyk(…)`, `hsl(…)` and expressions in
  Python; the formula is then shown as its LaTeX.
- PDF files: a formula that takes more than 3,000,000 steps to lay out is shown
  as its LaTeX. Python works through all of them, for minutes or longer.
- PDF files: a heading that is higher than a page and stands alone makes
  ReportLab try the same page forever. The port ends with an error.

- Where Python's table recovery stops with an `IndexError` (some areas that
  hold no real table), the port finds no grid. Python then does the same,
  because its caller catches the error.
- NumPy's `argsort` orders equal values differently on processors with AVX2,
  with AVX-512 and with neither, and Python cuts the lines that OCR reads into
  batches by it. The port has the AVX2 order on every machine
  (`pyext::argsort`, checked by `parity/argsort.py`), except where the sort
  makes no progress on more than 256 values with very few distinct ones: NumPy
  then calls the C++ library's `std::sort` (GPL source), and the port keeps
  equal values in order.
- The two pictures that stand for a drawing which cannot be shown, or is too
  large, are always the same files. Python draws them with whatever font the
  machine has; they are what it draws with Liberation Sans.
- Texts in WMF and EMF drawings: the FreeType inside of Pillow asks HarfBuzz
  which glyphs are superscripts and hints those apart, in fonts without hints
  of their own; and HarfBuzz places accents by the hinted glyph in fonts
  without rules for them. The port does neither, so that a few pixels of such
  letters differ (48 of 20,000 random texts).
- A blank letter that begins less than 0.00000003 pixels before a whole one
  makes Pillow ask for a picture of negative size, and Python stops with a
  `ValueError` (one of 2,045 test files). The port draws nothing for it. In
  general, a drawing that Python stops at with an error other than its own
  kinds shows the fixed picture for drawings that cannot be read.
- Pictures inside of EMF+ drawings count against the limit for all pictures
  (128 MB) with their pixels only. Python adds the size of the PNG file that it
  makes of each.
- The name of a font in a drawing is only looked up among the fonts of the
  system. Python also opens a file of that name from the current folder.
- A damaged PDF file that PDFium can open, but pypdf stops at with an error that
  Python does not expect (page trees that lead back to themselves, drawings
  whose streams have no end), is converted without what cannot be read. Python
  gives `parse_failed` and no document (2 of 400 damaged files).
- A damaged JPEG file with impossible values in it gets the pixels that
  libjpeg-turbo works out without vector instructions. With them, as in Python on most
  processors, such values overflow otherwise (640 pixels of one of 400 damaged
  files, which changed a line of OCR text). With `JSIMD_FORCENONE=1` Python gives
  the same pixels as the port.
- PNG files inside of documents are packed by another library than Pillow's, so
  their bytes differ. `parity/compare.py` compares their mode, size and every
  pixel.
- A picture that is changed to PNG for a book is named after the hash of its
  file, so its name differs too. `parity/to_epub.py` names both after the
  pixels.
- Usage data is never sent, so the library does not count any either:
  `mineru telemetry status` says that it is off, and the notice about it is
  never shown. Neither program looks for a newer version on PyPI, as the port is
  not there.
- `mineru` is a link to `mineru-kit`. `mineru server start` runs `mineru-kit
  library-server` where Python runs `python -m mineru.doclib.app`. No version of
  Python is named. How the text of `--help` is set differs.
- The library reads a file again if its stored result was written by MinerU 3 or
  has schema 1.0, where Python converts the old form.
- `mineru parse` names the batches that it waits for in the way the server
  reads. Python's names them where its server does not look, and so gets the
  latest 50 batches instead.
- Usage data is also never sent by ONNX Runtime. ONNX Runtime 1.32 queues events with the CPU
  model, the program's path and an installation ID while it loads, even with its
  telemetry off; every program, worker and test sets `ORT_DISABLE_TELEMETRY=1`
  before the library is loaded, and `env.sh` sets it for the reference.
- The plan of a divided page has the hash of a picture. Where that picture is
  not a JPEG file of the document, Python makes a PNG file with Pillow and
  takes its hash; the port takes that of the pixels. `parity/long.py` leaves
  out this one value for such pictures. The hash of the pixels, which the plan
  has too, is compared.
- `basic`: Python stops with an error, and gives no document, if the place of a
  display formula fits none or several of a page's equation blocks. The port
  fills each block that fits and leaves the others out.
- `basic`: on a page with characters that have no Unicode value, Python takes a
  slower path that gives a letter joined with its accent the index of the
  earlier of the two. The port numbers them as on all other pages. This can only
  matter where two lines claim that character.

Of the tier `paddleocr-vl`, against PaddleOCR:

- Fonts that a PDF names and does not contain are replaced by the one that
  MinerU has for that, on every computer. PaddleOCR leaves this to PDFium, which
  takes what the system has. Two of the 210 pages (Japanese and Chinese) are
  drawn differently for that.
- `llama-server` is the build of the other tiers (b12503), not b13721. One long
  table of the 210 pages (`863c470240a40ad162e052484aaf68601f9a_pg4_pg1`) breaks
  off with b12503 and comes out right with b13721, from the same question. That
  is the whole gap in `table_tests`: with PaddleOCR's text for that page alone, all
  scores are the same.
- ONNX Runtime runs the layout model, not PaddlePaddle, and rounds differently.
  The shrunk page that it sees differs from OpenCV's by 1 of 255 in at most 19 of
  1.92 million numbers.
- Pages are drawn with at most 14,400 pixels on the longer side, so that a file
  cannot ask for any amount of memory. PaddleOCR has no limit.
- A picture in a table is covered by a code while the model reads the table. The
  code is drawn with the font of the tier `standard`, not with OpenCV's.
- A picture as input is put into a PDF file and drawn from it, as in the other
  tiers. It can become one pixel wider and higher and change a little;
  PaddleOCR takes it as it is.
- Where the sides of a region cross, the larger half counts for what it covers.
  shapely is not read here, as its GEOS is under the LGPL. None of the 6,127
  regions of the 210 pages is like that.
- Pictures are in the Markdown itself, as data, or files in the archive with other
  names; PaddleOCR writes them next to it.
- A server for the large model in the settings is ignored, as it runs another
  model. `--remote` and `--format middle_json` are refused.
