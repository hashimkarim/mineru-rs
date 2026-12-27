"""Stage `marginals`: headers, footers, page numbers, notes and side text.

Every step is shown as the lines whose role it changed. The document is read
twice: with the early search for repeated lines, and without it, so that the
later steps have more to find."""
import json, logging, sys
from docvortex.analyzers.native.pdf import auxiliary_text as steps, graphics, pipeline, table_detection as detection
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.models import _PreparedPage
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)
DOCUMENT = [
    steps._classify_repeated_visual_headers, steps._classify_repeated_page_marginals,
    steps._classify_split_marginal_row_companions, steps._classify_single_page_compound_headers,
    steps._classify_rule_delimited_headers, steps._classify_rule_delimited_footers,
    steps._classify_page_number_outer_companions, steps._classify_page_footnote_trailing_footers,
    steps._classify_isolated_first_page_footer,
]


class Kinds:
    """The roles of lines, to see what a step changes."""

    def __init__(self, pages):
        self.pages, self.known = pages, None
        self.changes()

    def changes(self):
        now = [[l.semantic_type for l in page] for page in self.pages]
        known, self.known = self.known or now, now
        return [[i, j, b] for i, (p, q) in enumerate(zip(known, now)) for j, (a, b) in enumerate(zip(p, q)) if a != b]


def prepared(source):
    strong = graphics._detect_strong_graphic_bboxes(source)
    tables = [t.core_bbox or t.bbox for t in detection._detect_table_candidates(source, excluded_bboxes=strong, vector_graphics=strong)]
    is_inside = lambda l, b: b[0] <= (l.bbox[0] + l.bbox[2]) / 2 <= b[2] and b[1] <= (l.bbox[1] + l.bbox[3]) / 2 <= b[3]
    lines = [l for l in source.lines if not any(is_inside(l, b) for b in tables)]
    images = [{"type": "image", "bbox": b, "angle": 0, "content": ""} for b in source.image_bboxes + strong]
    return _PreparedPage(source.page_size, lines, tables, source.drawing_lines, images)


def classify(sources, body):
    pages = [prepared(source) for source in sources]
    kinds, line = Kinds([p.remaining_lines for p in pages]), {}
    for page in pages:
        steps._classify_page_auxiliary_text(page)
    line["page"] = kinds.changes()
    line["footnotes"] = [[sorted(g) for g in p.page_footnote_groups] for p in pages]
    line["steps"] = []
    for step in DOCUMENT:
        step(pages)
        line["steps"].append(kinds.changes())
    steps._classify_deferred_image_footnotes(pages, body)
    line["deferred"] = kinds.changes()
    line["headers"] = [[b["bbox"] for b in p.fixed_blocks if b["type"] == "header"] for p in pages]
    return line


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    sources = pipeline._collect_document_sources(document).page_sources
    normalize_page_forms(sources)
    lines = [s.lines for s in sources]
    before = [[l.semantic_type for l in page] for page in lines]
    print(json.dumps({"file": path, "way": "late", **classify(sources, 10.0)}, ensure_ascii=False))
    for page, roles in zip(lines, before):
        for line, role in zip(page, roles):
            line.semantic_type = role
    kinds, line = Kinds(lines), {"file": path, "way": "early"}
    steps._classify_raw_page_marginals(sources)
    line["raw"] = kinds.changes()
    if sources:
        steps._classify_first_page_correspondence_footnotes(sources[0])
    line["contacts"] = kinds.changes()
    print(json.dumps({**line, **classify(sources, 12.0)}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
