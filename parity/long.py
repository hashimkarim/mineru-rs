"""Stage `long`: PDF files whose long pages are divided, whole and without
their first page. For each the plan, and the text and pixels of all pages."""
import hashlib, io, json, logging, sys
import numpy as np
import pypdfium2 as pdfium
from docvortex.document.image_pagination import ImagePaginationLimitError
from docvortex.document.pdf import PDFDocument
from docvortex.document.pdf.pdfium import safe_rewrite_pdf_bytes_with_pdfium_result
from docvortex.document.pdf.raster import page_to_image
from loguru import logger
from mineru.parser.pagination import prepare_pdf_for_mineru
from pypdf import PdfReader
from pypdf.generic import DictionaryObject

logging.disable(logging.CRITICAL)
logger.remove()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def jpeg_hashes(data):
    """Of the JPEG files in a file. Other pictures have the hash of a PNG file
    in the plan, which only Pillow can write."""
    out = set()
    for page in PdfReader(io.BytesIO(data)).pages:
        objects = page["/Resources"].get("/XObject")
        objects = [value.get_object() for value in objects.get_object().values()] if objects else []
        out |= {sha(value._data) for value in objects if value.get("/Filter") == "/DCTDecode"}
    return out


def main(path):
    data = open(path, "rb").read()
    try:
        count = PDFDocument(data).page_count
    except pdfium.PdfiumError:
        print(json.dumps({"file": path, "error": "open"}))
        return
    for part in (False, True):
        if part and count < 2:
            continue
        found = {"file": path, "part": part}
        pdf, more = data, {}
        if part:
            taken = safe_rewrite_pdf_bytes_with_pdfium_result(data, page_indices=list(range(1, count)))
            pdf = taken.pdf_bytes
            more = {"original_pdf": data, "source_indices": taken.retained_page_indices, "broken_indices": [0]}
        try:
            prepared = prepare_pdf_for_mineru(pdf, **more)
        except Exception as error:
            limit = isinstance(error, ImagePaginationLimitError) or getattr(error, "code", "") == "resource_limit"
            print(json.dumps({**found, "error": "limit" if limit else "invalid"}))
            continue
        if not prepared.paginated:
            print(json.dumps({**found, "plan": None}))
            continue
        plan = json.loads(prepared.plan_json)
        if "plan" in plan:
            for key in ("source_sha256", "normalized_sha256"):
                if plan["plan"][key] == sha(pdf):
                    plan["plan"][key] = "file"
                elif key == "source_sha256" and plan["plan"][key] not in jpeg_hashes(pdf):
                    plan["plan"][key] = ""
        print(json.dumps({**found, "plan": plan}))
        document = PDFDocument(prepared.pdf_bytes)
        for index in range(document.page_count):
            with document._open_page(index) as page:
                pixels = np.asarray(page_to_image(page)[0])
            text = "".join(c["char"] for c in document.get_page_chars(index))
            print(json.dumps({
                **found, "page": index, "size": document.page_size(index), "text": sha(text.encode("utf-8", "replace"))[:16],
                "shape": pixels.shape[:2], "digest": sha(pixels.tobytes())[:16],
            }))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
