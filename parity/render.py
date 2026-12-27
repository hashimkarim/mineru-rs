"""Stage `render`: the picture of each page, and the middle of it as a WebP."""
import hashlib, json, logging, sys
from docvortex.document.pdf import PDFDocument
from docvortex.document.pdf.pdfium import pdfium_guard
from docvortex.document.pdf.raster import page_to_image
from docvortex.foundation._image_operations import encode_crop_as_webp_data_uri
from loguru import logger
import numpy as np
import pypdfium2 as pdfium

logging.disable(logging.CRITICAL)
logger.remove()


def digest(data):
    return hashlib.sha256(data).hexdigest()[:16]


def main(path):
    data = open(path, "rb").read()
    try:
        PDFDocument(data).page_count
        # A document of its own, as the workers that draw pages have.
        document = pdfium.PdfDocument(data)
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    for index in range(len(document)):
        try:
            image, scale = page_to_image(document[index])
        except Exception:
            print(json.dumps({"file": path, "page": index, "error": True}))
            continue
        pixels = np.asarray(image.convert("RGB"))
        height, width = pixels.shape[:2]
        box = (width / 3, height / 4, width * 2 / 3, height / 2)
        crop = encode_crop_as_webp_data_uri(pixels, box, index % 4 * 90)
        found = {"file": path, "page": index, "scale": scale, "size": [width, height]}
        print(json.dumps({**found, "pixels": digest(pixels.tobytes()), "crop": digest(crop.encode())}))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
