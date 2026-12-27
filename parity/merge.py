"""Stage `merge`: the runs of each page joined to lines, with the raised and
lowered characters. The titles are made up by a rule, to reach the code that
works on titles before the port finds them itself."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lines import line
from docvortex.analyzers.native.pdf import line_merging as merging, pipeline
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.analyzers.native.pdf.inline.scripts import detect_pdf_text_script_lines
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def full(l):
    return line(l) | {
        "kind": l.semantic_type, "compact": l.compact_formula_cluster, "paragraph": l.paragraph_group,
        "title": [l.title_band_id, l.structural_title, l.explicit_section_title, l.title_suppressed],
        "words": sorted(l.native_math_words), "caption": l.caption_start, "label": l.native_title_label_left,
    }


def script(s):
    return {"bbox": s.bbox, "text": s.text, "source": s.source_index, "angle": s.angle,
            "scripts": [[r.start, r.end, r.style == "superscript", r.bbox, r.stable_body_count, r.formula_region]
                        for r in s.script_ranges]}


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    collected = pipeline._collect_document_sources(document)
    sources, shapes = collected.page_sources, collected.page_text_geometries
    normalize_page_forms(sources)
    for i, (source, shape) in enumerate(zip(sources, shapes)):
        size, images = source.page_size, source.image_bboxes
        joined = merging.merge_text_line_clusters(source.lines, size, images)
        seams = merging.script_seam_rows(joined, size)
        scripts = detect_pdf_text_script_lines(
            joined, size, shape.tight_bboxes, shape.origins, all_chars=source.chars, drawing_lines=source.drawing_lines)
        page = {"file": path, "page": i, "joined": [full(l) for l in joined], "scripts": [script(s) for s in scripts],
                "seams": [[*k, full(l)] for k, l in seams.items()]}
        restored = merging._restore_dense_split_visual_rows(joined, size, images)
        page["restored"] = [full(l) for l in restored]
        restored = merging._merge_same_baseline_text_lines(restored, size, images)
        for n, l in enumerate(restored):
            if l.semantic_type is None and ((l.dominant_font_weight or 0) >= 600 or n % 3 == 0 and len(l.text) <= 12):
                l.semantic_type = "paragraph_title"
        page["titles"] = [l.semantic_type for l in restored]
        merging._demote_runin_title_fragments(restored, size)
        page["demoted"] = [full(l) for l in restored]
        rows = merging._merge_metric_heading_fragments(restored, size)
        rows = merging._merge_title_resolved_visual_rows(rows, size)
        page["rows"] = [full(l) for l in rows]
        page["plain"] = [full(l) for l in merging._merge_post_semantic_text_runs(rows, size, images)]
        print(json.dumps(page, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
