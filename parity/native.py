"""Stage `native`: the whole way from the characters of a page to its blocks.
`blocks` are those before links and styles are put into their text, `spans` the
text of the blocks after that."""
import json, logging, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from docvortex.analyzers.native.pdf import pipeline
from docvortex.document.pdf import PDFDocument
from loguru import logger

logging.disable(logging.CRITICAL)
logger.remove()
STYLES = {"bold": 1, "underline": 2, "strikethrough": 4}


def block(b):
    return [b["type"], b["bbox"], b.get("angle", 0), b["content"], bool(b.get("_native_numeric_grid")), b.get("guess_lang")]


def show(b):
    shown = {k: v for k, v in b.items() if k not in ("_native_image_ready", "lines", "_paragraph_boundary")}
    shown["lines"] = [l["bbox"] for l in b["lines"]] if "lines" in b else None
    return shown | {"starts": bool(b.get("_paragraph_boundary"))}


def plain(content):
    """Python writes an empty list of styles inside links, and only there."""
    if isinstance(content, str):
        return content
    drop = lambda s: {k: plain(v) if s["type"] == "hyperlink" and k == "content" else v for k, v in s.items() if v != []}
    return [drop(s) for s in content]


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"error": True, "file": path}))
        return
    pages = []
    finalize, materialize = pipeline._finalize_prepared_page, pipeline._materialize_document_inline

    def record(prepared, index, **kwargs):
        lines = [[l.source_index, l.text, l.bbox, l.semantic_type] for l in prepared.remaining_lines]
        pages.append({
            "file": path, "page": index, "found": [block(b) for b in prepared.fixed_blocks], "text": lines,
            "only": [l.source_index for l in prepared.formula_candidate_lines],
            "scripts": [[l.bbox, l.text, l.source_index, [[s.start, s.end, s.style == "superscript"] for s in l.script_ranges]]
                        for l in prepared.script_lines]})
        try:
            blocks = finalize(prepared, index, **kwargs)
            pages[-1]["blocks"] = [show(b) for b in blocks]
            return blocks
        except Exception as error:
            pages[-1]["raised"] = type(error).__name__
        return []

    def evidence(finalized, prepared, sources, diagnostics):
        for page, styles, links in zip(pages, sources.page_style_lines, sources.page_link_lines):
            page["styles"] = [[l.bbox, l.text, l.source_index, [[r.start, r.end, sum(STYLES[s] for s in r.styles)] for r in l.style_ranges]] for l in styles]
            page["links"] = [[l.bbox, l.text, l.source_index, [[r.start, r.end, r.target] for r in l.link_ranges]] for l in links]
        materialize(finalized, prepared, sources, diagnostics)
        for page, blocks in zip(pages, finalized):
            page["spans"] = [plain(b["content"]) for b in blocks]

    pipeline._finalize_prepared_page, pipeline._materialize_document_inline = record, evidence
    try:
        pipeline._analyze_native_document(document)
    except Exception as error:
        print(json.dumps({"file": path, "stopped": type(error).__name__}))
        return
    finally:
        pipeline._finalize_prepared_page, pipeline._materialize_document_inline = finalize, materialize
    for page in pages:
        print(json.dumps(page, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
