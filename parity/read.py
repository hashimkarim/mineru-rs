"""Stage `read`: what the text model reads in strips of many sizes, cut from
the first pages."""
import json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from docvortex.assets import calculate_contrast
from docvortex.document.pdf.raster import page_to_image
from loguru import logger
from mineru.model.ocr.image import rgb_to_bgr
from mineru.model.ocr.pp_ocr_v6_onnx import PPOCRV6_DICT_PATH, TextRecognizerONNX
import numpy as np
import pypdfium2 as pdfium

logging.disable(logging.CRITICAL)
logger.remove()
MODEL = os.environ["MODELS"] + "/OCR/paddleocr/ch_PP-OCRv6_small_rec_infer.onnx"
model = None


def main(path):
    global model
    if model is None:
        model = TextRecognizerONNX(MODEL, str(PPOCRV6_DICT_PATH))
    try:
        document = pdfium.PdfDocument(open(path, "rb").read())
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    for index in range(min(3, len(document))):
        image, _ = page_to_image(document[index])
        page = rgb_to_bgr(np.array(image))
        strips, y = [], 0
        while y + 12 < page.shape[0] and len(strips) < 40:
            i = len(strips)
            h, w = (24, 41, 48, 60, 100)[i % 5], page.shape[1] // (1, 2, 3, 7)[i % 4]
            strips.append(page[y : y + h, i * 5 % 50 : w].copy())
            y += h
        contrast = [calculate_contrast(strip, img_mode="bgr") for strip in strips]
        found, _ = model(strips, split_wide_batches=index % 2 == 1)
        print(json.dumps({"file": path, "page": index, "contrast": contrast, "read": found}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
