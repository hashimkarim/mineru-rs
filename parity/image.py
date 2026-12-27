"""Stage `image`: the pages that a picture is divided into. For each the sizes
and the pixels that PDFium draws from the file, and the plan."""
import hashlib, json, logging, os, sys
import numpy as np
import pypdfium2 as pdfium
from docvortex.document.image_pagination import ImagePaginationLimitError
from docvortex.document.pdf.raster import page_to_image
from mineru.parser.file_type import guess_suffix_by_path
from mineru.parser.pagination import prepare_image_for_mineru

logging.disable(logging.CRITICAL)


def main(path, options):
    found = {"file": path, "options": str(options)}
    kind = guess_suffix_by_path(path)
    print(json.dumps({**found, "kind": kind}))
    try:
        prepared = prepare_image_for_mineru(open(path, "rb").read(), **options)
    except Exception as error:
        limit = isinstance(error, ImagePaginationLimitError) or getattr(error, "code", "") == "resource_limit"
        print(json.dumps({**found, "error": "limit" if limit else "invalid"}))
        return
    plan = prepared.plan_json and json.loads(prepared.plan_json)
    print(json.dumps({**found, "plan": plan, "pages": prepared.output_page_count}))
    document = pdfium.PdfDocument(prepared.pdf_bytes)
    for index in range(len(document)):
        page = document[index]
        pixels = np.asarray(page_to_image(page)[0])
        digest = hashlib.sha256(pixels.tobytes()).hexdigest()[:16]
        print(json.dumps({**found, "page": index, "size": page.get_size(), "shape": pixels.shape[:2], "digest": digest}))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path, {})
        main(path, {"options": None})
