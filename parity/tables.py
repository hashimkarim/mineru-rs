"""Stage `tables`: the drawings that are figures and the tables on each page,
with the forms as they are after those that hold text were opened."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lines import rule
from docvortex.analyzers.native.pdf import graphics, pipeline, table_detection as detection
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def table(source, t, captions):
    verified = None
    if hasattr(t, "verified_region_rows"):
        verified = [t.verified_region_rows, t.verified_region_columns, t.verified_region_gutters,
                    t.verified_region_body_band, t.verified_period_columns, t.verified_period_dependencies,
                    t.verified_grid_tracks]
        verified = verified if any(verified) else None
    return {
        "bbox": t.bbox, "local": t.local_bbox, "angle": t.angle, "score": t.score, "core": t.core_bbox,
        "lines": sorted(t.line_indices),
        "annotations": [[a.kind, a.bbox, [list(l) for l in a.line_bboxes.items()]] for a in t.annotations],
        "grid": [rule(r) for r in t.inferred_grid],
        "flags": [t.preserve_inline_font_styles, t.inferred_grid_authoritative], "verified": verified,
        "captions": captions.get(id(t), []), "closed": detection.has_native_closed_grid(source, t),
    }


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
        plain = [table(source, t, {}) for t in detection._detect_table_candidates(source)]
        strong = graphics._detect_strong_graphic_bboxes(source)
        captions = {}
        found = detection._detect_table_candidates(
            source, excluded_bboxes=strong, caption_owners=captions, vector_graphics=strong)
        print(json.dumps({
            "file": path, "page": i,
            "lines": [[l.source_index, l.text, l.semantic_type] for l in source.lines],
            "chars": [c["char_idx"] for c in source.chars],
            "forms": source.form_bboxes, "retained": sorted(source.retained_page_forms),
            "owned": [[b, sorted(m)] for b, m in sorted(source.form_member_sources.items())],
            "depths": [p.form_depth for p in source.path_infos],
            "plain": plain, "strong": strong, "tables": [table(source, t, captions) for t in found],
            "figures": graphics._select_form_image_bboxes(source),
        }, ensure_ascii=False))


for path in sys.argv[1:]:
    main(path)
