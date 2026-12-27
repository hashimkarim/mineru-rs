"""Stage `tagged`: PDFs with their own structure. The first lines have what the
structure gives for each page, the second what is made of it with the rest of
the page. A file without structure gives one line."""
import hashlib, json, logging, sys
from docvortex.analyzers.native.models import PdfModel
from docvortex.analyzers.native.pdf.tagged import prepare_tagged_analysis
from docvortex.document.pdf import PDFDocument
from loguru import logger

logging.disable(logging.CRITICAL)
logger.remove()
MARKER = ("node_id", "logical_id", "visual_parent", "inferred_visual_parent")
OWN = ("members", "link_target")


def spans(content):
    if isinstance(content, str):
        return content
    if content and all("type" in s and "bbox" in s for s in content):
        return [show(b) for b in content]
    drop = lambda s: {k: spans(v) if s["type"] == "hyperlink" and k == "content" else v for k, v in s.items() if v != []}
    return [drop(s) for s in content]


def show(b, is_final=False):
    out = {"type": b["type"], "bbox": b.get("bbox"), "content": spans(b.get("content", "")), "angle": b.get("angle", 0)}
    for key in ("level", "guess_lang", "sub_type"):
        if b.get(key) is not None:
            out[key] = b[key]
    if b.get("_tagged_line_boxes"):
        out["rows"] = b["_tagged_line_boxes"]
    if "_tagged_paragraph_parts" in b:
        out["parts"] = [show(p) for p in b["_tagged_paragraph_parts"]]
    if b.get("image_base64"):
        out["image"] = hashlib.sha256(b["image_base64"].encode()).hexdigest()[:16]
    if marker := b.get("_pdf_structure"):
        out["marker"] = {k: marker[k] for k in (MARKER if is_final else MARKER + OWN) if k in marker}
        if parts := marker.get("component_node_ids") or [x for x in [marker.get("component_node_id")] if x]:
            out["marker"]["component_node_ids"] = parts
    return out


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    analysis = prepare_tagged_analysis(document, collect_layout_diagnostics=True)
    if analysis is None:
        print(json.dumps({"file": path, "tagged": False}))
        return
    for i, page in enumerate(analysis.pages):
        n = page.page_index
        print(json.dumps({
            "file": path, "page": n, "trusted": analysis.trusted_order, "available": page.available,
            "objects": [[o.kind, o.stream, list(o.occurrence), o.mcid, o.bbox, "".join(c["char"] for c in o.chars),
                         o.path_index, o.artifact] for o in page.objects],
            "blocks": [show(b) for b in analysis.blocks[i]], "claimed": sorted(analysis.claimed[i]),
            "released": sorted(analysis.released_link_text.get(n, ())),
            "flattened": sorted(analysis.released_flattened_text.get(n, ())),
        }, ensure_ascii=False))
    model = PdfModel()
    pages = model.predict(document, collect_layout_diagnostics=True)
    for i, (blocks, risk) in enumerate(zip(pages, model.layout_page_assessments, strict=True)):
        print(json.dumps({"file": path, "final": i, "blocks": [show(b, True) for b in blocks], "points": risk.risk_points},
                         ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
