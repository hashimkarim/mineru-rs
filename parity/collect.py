"""Stage `collect`: the evidence on each page before its blocks are looked for."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lines import line, rule
from docvortex.analyzers.native.pdf import graphics, pipeline, text_noise
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)
# These come after what is compared here.
pipeline._detect_strong_graphic_bboxes = lambda source: []
text_noise.exclude_faint_native_noise = lambda *args: set()
graphics.group_native_raster_chart_descriptions = lambda source: None


def full(l):
    return line(l) | {"kind": l.semantic_type, "paragraph": [l.paragraph_group, l.title_suppressed]}


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    sources = pipeline._collect_document_sources(document)
    for i, source in enumerate(sources.page_sources):
        print(json.dumps({
            "file": path, "page": i,
            "styles": [[s.bbox, s.text, [[r.start, r.end, list(r.styles)] for r in s.style_ranges], s.source_index]
                       for s in sources.page_style_lines[i]],
            "links": [[s.bbox, s.text, [[r.start, r.end, r.target] for r in s.link_ranges], s.source_index]
                      for s in sources.page_link_lines[i]],
            "spacing": [[s.bbox, s.text, s.source_index, s.boundaries, s.suppressed_boundaries]
                        for s in sources.page_spacing_lines[i]],
            "lines": [full(l) for l in source.lines], "rules": [rule(r) for r in source.drawing_lines],
            "images": source.image_bboxes, "bases": sorted(source.inset_base_bboxes),
            "callouts": list(source.raster_callout_bboxes.items()), "captions": list(source.raster_caption_rows.items()),
            "discarded": sorted(source.discarded_raster_forms),
            "composites": [i.bbox for i in source.raster_composite_infos],
        }, ensure_ascii=False))


for path in sys.argv[1:]:
    main(path)
