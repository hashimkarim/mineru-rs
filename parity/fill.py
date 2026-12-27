"""Stage `fill`: every page laid out with the layout model as if it were
doubtful: the blocks, the characters that no region holds, and whether they
may replace those of the native steps at three degrees of confidence."""
import functools, hashlib, json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from docvortex.analyzers.native.models import PdfModel
from docvortex.document.pdf import PDFDocument
from docvortex.document.pdf.visuals import attach_visual_block_images
from loguru import logger
from mineru.backend.analysis.pdf import flash_layout
from mineru.backend.analysis.pdf.flash_layout_fill import fill_flash_layout_page_with_coverage
from mineru.backend.analysis.pdf.flash_unicode_repair import FlashUnicodeLineRepairer
from mineru.backend.analysis.pdf.images import load_images_from_pdf_bytes_range
from mineru.model.layout.pp_doclayout_v4_onnx import PPDocLayoutV4LayoutModelONNX

logging.disable(logging.CRITICAL)
logger.remove()
MODEL = os.environ["MODELS"] + "/Layout/PP-DocLayoutV4/inference.onnx"
MOST = int(os.environ.get("PAGES", 20))
model = None


def plain(content):
    """Python writes an empty list of styles inside links, and only there."""
    if isinstance(content, str):
        return content
    drop = lambda s: {k: plain(v) if s["type"] == "hyperlink" and k == "content" else v for k, v in s.items() if v != []}
    return [drop(s) for s in content]


def show(block):
    lines = block.get("lines")
    picture = block.get("image_base64")
    return [
        block["type"],
        list(block["bbox"]),
        block.get("angle", 0),
        block.get("sub_type"),
        plain(block["content"]),
        None if lines is None else [line["bbox"] for line in lines],
        picture and hashlib.sha256(picture.encode()).hexdigest()[:16],
    ]


def main(path):
    global model
    if model is None:
        model = PPDocLayoutV4LayoutModelONNX(MODEL)
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    try:
        pages = PdfModel().predict(document, pdf_structure="off")
    except Exception as error:
        print(json.dumps({"file": path, "stopped": type(error).__name__}))
        return
    with FlashUnicodeLineRepairer(document) as repairer:
        for index, old in enumerate(pages[:MOST]):
            (image,) = load_images_from_pdf_bytes_range(
                document.bytes, document=document, start_page_id=index, end_page_id=index
            )
            page, picture = document[index], image["img_pil"]
            chars = sum(
                flash_layout._visible_nonws_chars(b) for b in old if b["type"] in flash_layout._CONTENT_BLOCK_TYPES
            )
            read = functools.partial(
                repairer.repair_page_candidates, page_image=picture, scale=float(image["scale"]), page_size=page.size
            )
            blocks, lost = fill_flash_layout_page_with_coverage(
                page, model.predict(picture), picture.size, measure_text_loss=chars >= 150, repair_page=read
            )
            kept = [
                flash_layout._check_pp_replacement_safety(
                    old, blocks, native_confidence=confidence, unassigned_char_centers=lost
                )
                is None
                for confidence in (0.3, 0.62, 0.9)
            ]
            try:
                attach_visual_block_images([blocks], [image], page_start_index=index)
                has_pictures = True
            except Exception:
                has_pictures = False
            found = {"file": path, "page": index, "blocks": [show(b) for b in blocks]}
            found |= {"lost": lost, "may_replace": kept, "has_pictures": has_pictures}
            print(json.dumps(found, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
