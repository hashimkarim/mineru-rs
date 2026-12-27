"""Stage `titles`: the steps that look for titles, in the order of the
pipeline. Each file is read three times: as it is, with the lines in its
figures and tables, and as if the heights of all lines had been repaired. After
each step the lines that it changed are written."""
import json, logging, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from copy import copy
from docvortex.analyzers.native.pdf import formulas, graphics, line_merging as merging, native_cjk_bands, native_text, pipeline
from docvortex.analyzers.native.pdf import table_detection as detection
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.geometry import _bbox_overlap_in_first
from docvortex.analyzers.native.pdf.models import _PreparedPage
from docvortex.analyzers.native.pdf.title_analysis import body_profile, compact_titles, document_profile
from docvortex.analyzers.native.pdf.title_analysis import native_boundaries as bands, page_titles, panels, structural
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def state(l):
    return [l.source_index, l.text, l.semantic_type, l.title_band_id, l.structural_title, l.explicit_section_title,
            l.title_suppressed, l.paragraph_group, l.paragraph_terminal, l.style_scale_repaired]


class Steps:
    def __init__(self, lines):
        self.known, self.steps = [], []
        self.note(lines)

    def note(self, lines):
        now = [state(l) for l in lines]
        if len(now) == len(self.known):
            self.steps.append([[i, b] for i, (a, b) in enumerate(zip(self.known, now)) if a != b])
        else:
            self.steps.append(now)
        self.known = now


def early(source, visuals, tables, is_repaired):
    size = source.page_size
    is_inside = lambda l, b: b[0] <= (l.bbox[0] + l.bbox[2]) / 2 <= b[2] and b[1] <= (l.bbox[1] + l.bbox[3]) / 2 <= b[3]
    # `replace` would read a line's markers again, which the pipeline does not.
    copies = [copy(l) for l in source.lines]
    for l in copies:
        l.chars, l.inline_math_regions = list(l.chars), list(l.inline_math_regions)
        l.style_scale_repaired = l.style_scale_repaired or is_repaired
    lines = [l for l in copies if not any(is_inside(l, b) for b in visuals + tables)]
    pipeline._mark_native_caption_starts(lines)
    steps = Steps(lines)
    bands.classify_bilingual_term_bands(lines)
    steps.note(lines)
    bands.classify_appendix_title_bands(lines, size)
    steps.note(lines)
    structural._mark_emphasized_quote_prose(lines)
    steps.note(lines)
    structural._classify_native_display_resets(
        lines, size, visuals, tables, page_index=source.page_index, reference_lines=copies)
    steps.note(lines)
    native_cjk_bands.restore_native_cjk_bands(lines, size, visuals + tables, source.page_index)
    steps.note(lines)
    bands.protect_parallel_table_end_fields(lines, tables)
    steps.note(lines)
    letters = [copy(l) for l in lines]
    structural._classify_bold_numbered_heading_rows(letters, size, visuals + tables, appendix_only=True)
    lettered = [state(l) for l in letters if l.semantic_type]
    lines = native_text.attach_interior_scripts(merging.merge_text_line_clusters(lines, size, tables), size)
    only = [l for l in lines if l.formula_candidate_only]
    lines = [l for l in lines if not l.formula_candidate_only]
    conditions, ink = formulas._piecewise_condition_members(lines + only), formulas._capture_formula_crop_ink(lines + only)
    pipeline._compact_prepared_lines(lines, size)
    pipeline._compact_prepared_lines(only, size)
    blocks = [{"type": "image", "bbox": b, "angle": 0, "content": ""} for b in visuals]
    blocks += [{"type": "table", "bbox": b, "angle": 0, "content": ""} for b in tables]
    inside = [l for l in copies if any(_bbox_overlap_in_first(l.bbox, b) >= 0.9 for b in tables)]
    page = _PreparedPage(
        page_size=size, remaining_lines=lines, table_bboxes=tables, drawing_lines=source.drawing_lines,
        fixed_blocks=blocks, formula_candidate_lines=only, formula_crop_ink=ink, piecewise_conditions=conditions,
        preserve_non_title_roles=is_repaired, table_body_profile_lines=inside if len(lines) <= 6 else [])
    return page, {"early": steps.steps, "letters": lettered}


def body(p):
    return p and [p.body_height, p.body_weight, sorted(map(list, p.regular_fonts)), p.has_style_scale_repairs]


def late(page, index, usual, canonical, styles):
    lines, size, images = page.remaining_lines, page.page_size, [b["bbox"] for b in page.fixed_blocks if b["type"] == "image"]
    known, lines = [l for l in lines if l.semantic_type], [l for l in lines if not l.semantic_type]
    boxes = [b["bbox"] for b in page.fixed_blocks]
    prose = page_titles._caption_continuation_sources(lines, boxes)
    lines = lines + page.formula_candidate_lines
    scales = {l.source_index: l.style_scale_repaired for l in lines}
    if page.canonical_formula_geometry:
        for l in lines:
            l.style_scale_repaired = True
    lines = merging._restore_dense_split_visual_rows(lines, size, page.table_bboxes)
    lines = merging._merge_same_baseline_text_lines(lines, size, page.table_bboxes)
    found, lines = formulas._build_formula_like_blocks(
        lines, page.table_bboxes, size, drawing_lines=page.drawing_lines, crop_ink=page.formula_crop_ink,
        piecewise_conditions=page.piecewise_conditions, terminal_rows={}, visual_bboxes=images)
    if page.canonical_formula_geometry:
        for l in lines:
            l.style_scale_repaired = scales.get(l.source_index, l.style_scale_repaired)
    known, lines = known + [l for l in lines if l.semantic_type], [l for l in lines if not l.semantic_type]
    steps = Steps(lines)
    structural._classify_explicit_section_titles(lines, size, container_bboxes=boxes, document_body_profile=usual)
    steps.note(lines)
    structural._classify_inline_typography_reset_titles(lines, size, container_bboxes=boxes, document_body_profile=usual)
    steps.note(lines)
    structural._classify_body_height_section_titles(
        lines, size, container_bboxes=boxes, document_body_profile=usual, page_index=index)
    steps.note(lines)
    page_titles._classify_page_titles(
        lines, size, page_index=index, container_bboxes=boxes, caption_container_bboxes=images, prose_sources=prose,
        document_body_profile=usual, document_title_profile=styles)
    steps.note(lines)
    bands.suppress_continuous_sentence_titles(lines)
    steps.note(lines)
    structural._promote_noninitial_document_title_band(
        lines, size, page_index=index, container_bboxes=boxes, document_body_profile=canonical or usual,
        title_candidate_source_indices={l.source_index for l in lines if l.semantic_type == "paragraph_title"})
    steps.note(lines)
    lines = known + lines
    steps.note(lines)
    merging._demote_runin_title_fragments(lines, size)
    steps.note(lines)
    structural._demote_regular_repeated_item_titles(lines, usual)
    steps.note(lines)
    panels.classify_panel_titles(lines, images, size[0])
    steps.note(lines)
    roles = {"respect_protected_roles": True} if page.preserve_non_title_roles else {}
    structural._classify_bold_numbered_heading_rows(lines, size, boxes, **roles)
    steps.note(lines)
    structural.restore_hanging_title_rows(lines)
    steps.note(lines)
    lines = structural._restore_wrapped_bold_title_tails(lines, size)
    steps.note(lines)
    structural._restore_short_heading_with_image_displaced_prose(lines, images)
    steps.note(lines)
    structural._classify_short_cjk_section_leads(lines)
    steps.note(lines)
    return {"prose": sorted(prose), "late": steps.steps}, lines, found


def read(sources, places, is_repaired=False):
    pages, output = [], []
    for source, (visuals, tables) in zip(sources, places):
        page, steps = early(source, visuals, tables, is_repaired)
        pages.append(page)
        output.append(steps)
    usual = body_profile._infer_document_body_profile(pages)
    canonical = body_profile._infer_document_body_profile(pages, use_canonical_scale=True)
    styles = document_profile._infer_document_title_profile(pages, usual)
    lines = [l for p in pages for l in p.remaining_lines]
    steps = Steps(lines)
    structural._classify_document_structural_titles(
        pages, canonical, legacy_body_profile=usual, document_title_profile=styles)
    steps.note(lines)
    structural._classify_recurrent_unknown_weight_titles(pages)
    steps.note(lines)
    for i, page in enumerate(pages):
        compact_titles._classify_small_emphasized_titles(page, i)
    steps.note(lines)
    looks = [[s.font_family, s.font_flags, s.height_ratio, s.weight, s.alignment, s.anchor_offset, s.support_count,
              s.support_pages] for s in styles.prototypes] if styles else []
    for i, page in enumerate(pages):
        output[i] |= late(page, i, usual, canonical, styles)[0]
    return {"body": body(usual), "canonical": body(canonical), "looks": looks, "document": steps.steps[1:], "pages": output}


def places_of(source):
    strong = graphics._detect_strong_graphic_bboxes(source)
    tables = detection._detect_table_candidates(source, excluded_bboxes=strong, vector_graphics=strong)
    return list(source.image_bboxes) + strong, [t.core_bbox or t.bbox for t in tables]


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    sources = pipeline._collect_document_sources(document).page_sources
    normalize_page_forms(sources)
    places = [places_of(source) for source in sources]
    nothing = [([], [])] * len(sources)
    for name, result in (("real", read(sources, places)), ("bare", read(sources, nothing)), ("repaired", read(sources, places, True))):
        pages = result.pop("pages")
        print(json.dumps({"file": path, "mode": name} | result, ensure_ascii=False))
        for i, page in enumerate(pages):
            print(json.dumps({"file": path, "mode": name, "page": i} | page, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
