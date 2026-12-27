"""Stage `formulas`: the steps of the pipeline that find formulas, in its
order. Each page is read twice: without the lines in its figures and tables,
and with all lines, so that more of them look like formulas."""
import json, logging, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from copy import copy
from merge import full as known
from docvortex.analyzers.native.pdf import formulas, graphics, line_merging as merging, native_text, pipeline
from docvortex.analyzers.native.pdf import table_detection as detection
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def full(l):
    style = l.native_cjk_style
    return known(l) | {
        "only": l.formula_candidate_only, "ends": l.paragraph_terminal, "cjk": style and list(style),
        "edges": [f and list(f) for f in l.edge_fonts or (None, None)],
        "leads": [l.numbered_run_in_lead, l.two_line_run_in_candidate, l.starts_lowercase, l.footnote_marker_start],
        "paint": list(l.paint_samples), "wrapped": l.wrapped_title_parts and [known(p) for p in l.wrapped_title_parts],
    }


def block(b):
    return {"type": b["type"], "bbox": b["bbox"], "angle": b["angle"], "content": b["content"],
            "tight": b.get("_tight_output_bbox"), "hosts": sorted(b.get("_inline_formula_prose_sources", ())),
            "edge": bool(b.get("_vector_edge_decoration"))}


def blocks(found):
    return [block(b) for b in found]


def read(source, visuals, tables):
    size, rules, barriers = source.page_size, source.drawing_lines, tables + visuals
    is_inside = lambda l, b: b[0] <= (l.bbox[0] + l.bbox[2]) / 2 <= b[2] and b[1] <= (l.bbox[1] + l.bbox[3]) / 2 <= b[3]
    # `replace` would read a line's markers again, which the pipeline does not.
    copies = [copy(l) for l in source.lines]
    for l in copies:
        l.chars, l.inline_math_regions = list(l.chars), list(l.inline_math_regions)
    lines = [l for l in copies if not any(is_inside(l, b) for b in barriers)]
    drawn, numbers = formulas._build_vector_formula_blocks(source, [{"bbox": b} for b in barriers], set())
    page = {"drawn": blocks(drawn), "numbers": sorted(numbers)}
    formulas.restore_equation_number_spacing(lines)
    derivations, lines = formulas.recover_aligned_derivation_rows(lines, rules, barriers, size)
    page["derivations"] = blocks(derivations)
    ends = native_text.terminal_triangle_rows(lines, barriers, size, rules)
    pipeline._compact_prepared_lines(list(ends.values()), size)
    page["ends"] = [[sorted(k), full(l)] for k, l in ends.items()]
    lines = formulas.restore_leading_inline_fractions(lines, rules, size)
    pipeline._mark_native_caption_starts(lines)
    page["fractions"] = [full(l) for l in lines]
    lines = native_text.attach_interior_scripts(merging.merge_text_line_clusters(lines, size, tables), size)
    lines = [l for l in lines if not l.formula_candidate_only] + [l for l in lines if l.formula_candidate_only]
    conditions = formulas._piecewise_condition_members(lines)
    ink = formulas._capture_formula_crop_ink(lines)
    pipeline._compact_prepared_lines(lines, size)
    page["released"] = [full(l) for l in lines]
    lines = merging._restore_dense_split_visual_rows(lines, size, tables)
    lines = merging._merge_same_baseline_text_lines(lines, size, tables)
    found, lines = formulas._build_formula_like_blocks(
        lines, tables, size, drawing_lines=rules, crop_ink=ink, piecewise_conditions=conditions, terminal_rows=ends,
        visual_bboxes=visuals)
    page["equations"], page["rest"] = blocks(found), [full(l) for l in lines]
    inks = formulas._unmapped_formula_ink_bboxes(source.chars)
    formulas._attach_unmapped_formula_ink(found, inks)
    lines = formulas._restore_inline_fraction_sentences(lines, rules, size)
    lines = formulas._restore_split_calculation_rows(lines, size, inks, found, barriers)
    page["inks"], page["left"] = inks, [full(l) for l in lines]
    everything = found + [{"type": "image", "bbox": b, "angle": 0, "content": ""} for b in visuals]
    everything += [{"type": "text", "bbox": l.bbox, "angle": l.angle, "content": l.text, "_text_lines": [l]} for l in lines]
    formulas.reconcile_display_peers(everything, found, size, rules, inks)
    page["peers"] = blocks(everything)
    formulas._absorb_nested_equations(everything)
    page["absorbed"] = blocks(everything)
    page["ordered"] = blocks(formulas.order_equation_markers(sorted(everything, key=lambda b: b["bbox"][1])))
    return page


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
        tables = [t.core_bbox or t.bbox for t in detection._detect_table_candidates(source, excluded_bboxes=strong, vector_graphics=strong)]
        real = read(source, list(source.image_bboxes) + strong, tables)
        print(json.dumps({"file": path, "page": i, "real": real, "bare": read(source, [], [])}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
