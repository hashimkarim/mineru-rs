"""Stage `early`: what is taken from each page before its tables are looked for:
contents, figures above captions, the parts of large drawings, forms to open."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from docvortex.analyzers.native.pdf import graphics, pipeline, form_expansion, graphic_partitions, index_blocks
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.layout_visual_role_risk import collect_visual_tables
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)
SUPPORT = {"闭合横竖轨": "Grid", "重复列轨与三条横线": "ThreeRules", "重复底纹与数值列轨": "Shading"}


def show(b):
    return [b["type"], b["bbox"], b["angle"], b["content"], b.get("_tight_output_bbox")]


def kinds(source):
    return [l.semantic_type for l in source.lines]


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
        line = {"file": path, "page": i, "expandable": form_expansion.expandable_forms(source)}
        line["visual"] = [[t.bbox, t.rows, t.columns, SUPPORT[t.support]] for t in collect_visual_tables(
            source.lines, source.drawing_lines, source.path_infos, source.page_size)]
        containers = source.image_bboxes + source.signature_bboxes
        blocks, _ = index_blocks._extract_index_blocks(source.lines, source.page_size, containers, require_heading=True, require_explicit_heading=True)
        line["index"], line["kinds"] = [show(b) for b in blocks], kinds(source)
        figures, claims = pipeline._build_caption_supported_graphics(source)
        line["figures"], line["claims"] = [show(b) for b in figures], sorted(claims)
        cores = graphics._detect_strong_graphic_bboxes(source)
        parts, claims = graphic_partitions.build_native_graphic_partitions(
            source, cores, [b["bbox"] for b in figures + blocks])
        line["parts"], line["part_claims"] = [show(b) for b in parts], sorted(claims)
        blocks, _ = index_blocks._extract_index_blocks(source.lines, source.page_size, containers)
        line["free_index"], line["free_kinds"] = [show(b) for b in blocks], kinds(source)
        print(json.dumps(line, ensure_ascii=False))


for path in sys.argv[1:]:
    main(path)
