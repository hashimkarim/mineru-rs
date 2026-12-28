"""Stage `paragraphs`: from the lines of a page to its paragraphs, titles, notes
and lists. Each file is read twice: as it is, and with the lines in its figures
and tables. The blocks are written after each step that changes them."""
import json, logging, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from docvortex.analyzers.native.pdf import auxiliary_text, line_merging as merging, local_lists, pipeline, text_assembly
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.text_assembly import annotations, assembly, continuity
from docvortex.analyzers.native.pdf.title_analysis import body_profile, compact_titles, document_profile, structural
from docvortex.document.pdf import PDFDocument
from marginals import DOCUMENT
from titles import early, late, places_of

logging.disable(logging.CRITICAL)


def describe(b):
    fonts = b.get("_font_signatures")
    return [
        b["type"], b["bbox"], b.get("angle", 0), b["content"], [l.source_index for l in b.get("_text_lines", [])],
        b.get("_local_line_bboxes", []), b.get("_local_output_line_bboxes", []), bool(b.get("_output_bbox_repaired")),
        b.get("_line_heights", []), sorted(map(list, fonts or [])), b.get("_lane_interval"), b.get("_lane_is_span"),
        [bool(b.get(f"_{k}_before")) for k in ("hard_break", "protected_hard_break", "explicit_break", "rule_break", "geometry_break")],
        sorted(b.get("_visual_row_ids") or []), b.get("_single_run_row_id"), b.get("_reference_group"),
        b.get("_hanging_indent_group"), bool(b.get("_leading_emphasis_start")), b.get("_inline_math_regions", []),
        bool(b.get("_paragraph_formula_context")), bool(b.get("_recovered_inline_math_fragments")), b.get("_geometry_barriers", [])]


class Steps:
    def __init__(self):
        self.known, self.steps = None, []

    def note(self, blocks):
        now = [describe(b) for b in blocks]
        self.steps.append(None if now == self.known else now)
        self.known = now


def groups(lines):
    return [[l.source_index, l.semantic_type, l.paragraph_group, l.reference_start]
            for l in lines if l.paragraph_group is not None]


def blocks_of(page, lines, equations, index):
    size, tables = page.page_size, page.table_bboxes
    images = [b["bbox"] for b in page.fixed_blocks if b["type"] == "image"]
    lines = merging._merge_metric_heading_fragments(lines, size)
    lines = merging._merge_title_resolved_visual_rows(lines, size)
    lines = merging._merge_post_semantic_text_runs(lines, size, tables)
    continuity.group_reference_lines(lines, page)
    if index == 0:
        continuity.group_front_matter_lines(lines, size)
    steps, grouped = Steps(), groups(lines)
    blocks = assembly._build_text_blocks(
        lines, tables, size, page.drawing_lines, equation_bboxes=[b.get("_tight_output_bbox", b["bbox"]) for b in equations],
        page_footnote_groups=page.page_footnote_groups, page_index=index, visual_bboxes=images)
    steps.note(blocks)
    blocks = continuity.merge_overlapping_member_blocks(blocks, size)
    steps.note(blocks)
    blocks = annotations._merge_multiline_title_blocks(blocks)
    steps.note(blocks)
    blocks = annotations._merge_front_matter_column_blocks(blocks, size, page_index=index)
    steps.note(blocks)
    blocks = annotations._merge_image_caption_text_blocks(blocks, images, tables)
    steps.note(blocks)
    blocks = annotations._merge_fragmented_header_blocks(blocks)
    steps.note(blocks)
    blocks = assembly._restore_caption_wrap_text(blocks, images, size)
    steps.note(blocks)
    blocks = annotations._merge_repeated_compact_title_continuations(blocks, size)
    steps.note(blocks)
    blocks = annotations._split_labeled_visual_note_blocks(blocks, images)
    steps.note(blocks)
    blocks = local_lists.split_local_list_blocks(blocks, page.bullet_paths)
    steps.note(blocks)
    ordered = continuity.order_body_above_reference_band(blocks, page)
    places = {id(b): i for i, b in enumerate(blocks)}
    return {"groups": grouped, "notes": [sorted(g) for g in page.page_footnote_groups], "blocks": steps.steps,
            "order": [places[id(b)] for b in ordered]}


def read(sources, places, is_bare):
    pages = []
    for source, (visuals, tables) in zip(sources, places):
        page, _ = early(source, visuals, tables, False)
        page.bullet_paths = tuple(p for p in source.path_infos if p.fill_visible and not p.stroke_visible
                                  and not p.rectangle_bboxes and 8 <= p.segment_count <= 100)
        if is_bare:
            # As if a formula were drawn in every fourth line.
            regions = [(l.bbox, {l.source_index}) for l in page.remaining_lines[::4]]
            continuity.group_native_inline_formula_prose(page.remaining_lines, regions)
        auxiliary_text._classify_page_auxiliary_text(page)
        pages.append(page)
    pipeline._mark_attested_hyphen_tails(pages)
    for step in DOCUMENT:
        step(pages)
    usual = body_profile._infer_document_body_profile(pages)
    canonical = body_profile._infer_document_body_profile(pages, use_canonical_scale=True)
    styles = document_profile._infer_document_title_profile(pages, usual)
    structural._classify_document_structural_titles(
        pages, canonical, legacy_body_profile=usual, document_title_profile=styles)
    structural._classify_recurrent_unknown_weight_titles(pages)
    continuity.mark_document_reference_regions(pages)
    output = []
    for i, page in enumerate(pages):
        if page.numbered_references:
            continuity.group_reference_lines(page.remaining_lines, page)
        compact_titles._classify_small_emphasized_titles(page, i)
    for i, page in enumerate(pages):
        regions = [list(map(float, r)) for r in page.reference_regions]
        tails = [[l.source_index, sorted(l.attested_hyphen_tails)] for l in page.remaining_lines if l.attested_hyphen_tails]
        _, lines, equations = late(page, i, usual, canonical, styles)
        output.append({"references": [regions, page.numbered_references, page.bracketed_reference_numbers], "tails": tails,
                       **blocks_of(page, lines, equations, i)})
    return output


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
    for name, is_bare in (("real", False), ("bare", True)):
        for i, page in enumerate(read(sources, [([], [])] * len(sources) if is_bare else places, is_bare)):
            print(json.dumps({"file": path, "mode": name, "page": i} | page, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
