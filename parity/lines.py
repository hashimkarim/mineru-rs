"""Stage `lines`: the runs of text of each page, as they are built and after
their geometry was mended."""
import json, logging, sys
from docvortex.analyzers.native.pdf import char_geometry as geometry, native_text as text
from docvortex.analyzers.native.pdf.pipeline import _prepare_owned_geometry_evidence, _prepare_owned_script_evidence
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def font(f):
    return None if f is None else list(f)


def line(l):
    cjk = l.native_cjk_style
    return {
        "text": l.text, "bbox": l.bbox, "angle": l.angle, "source": l.source_index, "source_bbox": l.source_bbox,
        "ink": l.ink_bbox, "baseline": l.baseline, "em": l.em_height, "height": l.effective_height,
        "chars": [c["char_idx"] for c in l.chars], "row": l.visual_row_id, "run": l.run_index,
        "font": font(l.font_signature), "coverage": l.font_coverage, "weight": l.dominant_font_weight,
        "width": l.median_glyph_width, "cjk": None if cjk is None else list(cjk),
        "emphasis": l.leading_emphasis_width, "typography": l.leading_typography_width,
        "split": [l.split_from_row, l.preserve_split_boundary], "restored": l.restored_inline_cluster,
        "formula": l.formula_candidate_only, "math": l.inline_math_regions, "ends": l.paragraph_terminal,
        "scale": l.native_typographic_scale, "note": l.note_marker_value, "heading": l.numbered_heading_start,
        "edges": [font(f) for f in l.edge_fonts], "repaired": l.style_scale_repaired,
    }


def rule(r):
    return [r.bbox, r.width, r.orientation == "horizontal"]


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        count = document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    pages, geometries, sizes, evidence, output = [], [], [], [], []
    for index in range(count):
        page = document._extract_native_page(index)
        size, turn = page.page_size, page.rotation
        owner = page.native_text
        shape, records = owner.prepare_visual_evidence(size, turn, (0.0, 90.0, 270.0))
        raw = shape.chars
        chars = text._filter_native_direction_chars(raw, page_rotation=turn)
        if chars is raw:
            lines = text._build_native_line_items_from_records(records, size)
        else:
            lines = text._build_native_line_items_from_chars(chars, size, page_rotation=turn)
        clean = text._deduplicate_overprinted_neighbors(chars, lines)
        if clean is not chars:
            lines = text._build_native_line_items_from_chars(clean, size, page_rotation=turn)
        owned = _prepare_owned_script_evidence(owner, raw)
        evidence.append(_prepare_owned_geometry_evidence(owner, raw, owned[1] if owned is not None else None))
        rules = text._coerce_pdf_drawing_lines(page.drawing_lines)
        lines, ornaments = text._extract_decorative_text_rules(lines, size)
        output.append({"file": path, "page": index, "lines": [line(l) for l in lines],
                       "rules": [rule(r) for r in rules + ornaments]})
        pages.append(lines), geometries.append(shape), sizes.append(size)
    plan = geometry.build_document_geometry_plan(pages, geometries, sizes, owned_geometry_inputs=evidence)
    for index, lines in enumerate(pages):
        geometry.apply_line_geometry_repairs(lines, page_index=index, plan=plan, allow_y_trim=False)
        output[index]["anomalous"] = plan.document_style_anomaly
        output[index]["boxes"] = sorted([k[1], r.layout_bbox] for k, r in plan.char_repairs.items() if k[0] == index)
        output[index]["mended"] = [line(l) for l in lines]
        print(json.dumps(output[index], ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
