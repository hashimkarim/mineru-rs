"""Stage `page`: what DocVortex reads from each page before interpreting it."""
import json, logging, sys
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)


def character(c):
    font = c["font"]
    return [c["char"], list(c["bbox"].bbox), c["rotation"], [font["name"], font["flags"], font["size"], font["weight"]],
            c["char_idx"], list(c["source_indices"]), c["raw_code"], c.get("is_generated"), c["text_object_id"],
            c["text_render_mode"], c["writing_angle"], c["origin"], c["loose_bbox"], c["tight_bbox"],
            c.get("text_is_visible")]


def form(f):
    return {"parent": f.parent_id, "occurrence": f.occurrence, "bbox": f.bbox, "declared": f.declared_bbox,
            "media": f.media_bbox, "matrix": f.matrix, "clip": f.clip, "order": f.paint_order,
            "characters": sorted(f.text_indices), "paths": sorted(f.path_indices),
            "images": [list(i) for i in zip(f.image_bboxes, f.image_source_ids)], "valid": f.structure_valid,
            "rules": f.parallel_rules_only, "watermark": f.declared_watermark, "untracked": f.has_untracked_content}


for path in sys.argv[1:]:
    try:
        document = PDFDocument(open(path, "rb").read())
        count = document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        continue
    for index in range(count):
        page = document._extract_native_page(index)
        text = page.native_text
        print(json.dumps({
            "file": path, "page": index, "size": page.page_size, "rotation": page.rotation,
            "raw_count": text.raw_char_count(), "unmapped": text.unicode_map_error_indices,
            "characters": [character(c) for c in page.text_geometry.chars],
            "lines": [[l.start, l.end, l.bbox, l.width, l.orientation] for l in page.drawing_lines],
            "paths": [[p.bbox, p.segment_count, p.fill_visible, p.stroke_visible, p.form_depth, p.source_index,
                       p.fill_rgba, p.rectangle_bboxes] for p in page.path_infos],
            "images": [{"bbox": i.bbox, "fingerprint": i.fingerprint, "smooth": i.smooth_background,
                        "blank_top": i.blank_top_bbox, "inner": i.composite_inner_bboxes, "ink": i.shadow_ink_bbox,
                        "quiet": i.quiet_band_backdrop, "occluded": i.occluded_inner_bboxes,
                        "repainted": i.repainted_inner_bboxes, "pair": i.raster_pair, "form": i.form_raster_id}
                       for i in page.image_infos],
            "form_boxes": page.form_bboxes, "forms": [form(f) for f in page.form_infos],
            "uncertain": page.text_visibility_uncertain, "signatures": page.signature_bboxes,
            "links": [[l.target, l.bboxes, l.source_index] for l in page.link_annotations],
        }, ensure_ascii=False))
        document._page_snapshots.clear() if hasattr(document, "_page_snapshots") else None
