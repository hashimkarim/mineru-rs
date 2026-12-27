"""Stage `materialize`: the blocks that become of the tables of each page.

Three ways per page: the tables found in the page alone, those found when
strong drawings are left out, and one table around each run of lines, which
shows what happens where no table is."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from recover import regions
from docvortex.analyzers.native.pdf import graphics, pipeline, table_detection as detection, table_materialization as made
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.models import _TableCandidate
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def show(b):
    return {
        "type": b["type"], "bbox": b["bbox"], "angle": b["angle"], "content": b["content"],
        "lines": b.get("_local_line_bboxes", []), "inks": b.get("_local_output_line_bboxes", []),
        "ink": b.get("_output_bbox_repaired", False), "heights": b.get("_line_heights", []),
        "fonts": len(b.get("_font_signatures", ())), "note": b.get("_table_annotation_complete", False),
        "captions": b.get("_confirmed_table_caption_rows", []), "period": b.get("_verified_period_table", False),
    }


def build(source, tables, captions):
    grids = []
    kinds = [(l.source_index, l.semantic_type, l.explicit_section_title) for l in source.lines]
    blocks, notes, lines = made._materialize_table_blocks(
        source, tables, caption_owners=captions, independent_grid_bboxes=grids,
        tight_bboxes={c["char_idx"]: c["tight_bbox"] for c in source.chars if c.get("tight_bbox")},
        origins={c["char_idx"]: c["origin"] for c in source.chars if c.get("origin")})
    changed = [l.source_index for l, k in zip(source.lines, kinds) if (l.source_index, l.semantic_type, l.explicit_section_title) != k]
    return {"tables": [show(b) for b in blocks], "notes": [show(b) for b in notes], "lines": sorted(lines),
            "independent": grids, "titles": changed}


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    sources = pipeline._collect_document_sources(document).page_sources
    normalize_page_forms(sources)
    for i, source in enumerate(sources):
        strong = graphics._detect_strong_graphic_bboxes(source)
        captions = {}
        found = detection._detect_table_candidates(source, excluded_bboxes=strong, caption_owners=captions, vector_graphics=strong)
        plain = [_TableCandidate(b, b, 0, 1.0) for b in regions(source)]
        line = {"file": path, "page": i, "found": build(source, found, captions)}
        line["plain"] = build(source, detection._detect_table_candidates(source), {})
        line["areas"] = [build(source, [t], {}) for t in plain]
        print(json.dumps(line, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
