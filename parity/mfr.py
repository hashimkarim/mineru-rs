"""Stage `mfr`: what the formula model sees and reads in the formulas of the
first pages, and in pieces of them that are not formulas."""
import json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from pathlib import Path
from docvortex.document.pdf.raster import page_to_image
from loguru import logger
from mineru.model.layout.pp_doclayout_v4_onnx import PPDocLayoutV4LayoutModelONNX
from mineru.model.mfr.plus_m_lite import load_plus_m_lite
from mineru.model.mfr.pp_formulanet.processors import crop_formula_image
import numpy as np
import pypdfium2 as pdfium

logging.disable(logging.CRITICAL)
logger.remove()
MODELS = os.environ["MODELS"]
MOST = int(os.environ.get("PAGES", 4))
layout = model = None


def total(pixels):
    if pixels is None:
        return None
    bits = np.ascontiguousarray(pixels, np.float32).ravel().view(np.uint32).astype(np.uint64)
    return int((bits * np.arange(1, bits.size + 1, dtype=np.uint64)).sum())


def main(path):
    global layout, model
    if model is None:
        layout = PPDocLayoutV4LayoutModelONNX(MODELS + "/Layout/PP-DocLayoutV4/inference.onnx")
        model = load_plus_m_lite(Path(MODELS) / "MFR/pp_formulanet_plus_m_lite", "onnx")
    try:
        document = pdfium.PdfDocument(open(path, "rb").read())
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    for index in range(min(MOST, len(document))):
        image, _ = page_to_image(document[index])
        page = np.array(image)
        _, targets = model._build_formula_items(layout.predict(image), page)
        crops = [crop_formula_image(page, bbox, item["label"]) for item, bbox in targets]
        h, w = page.shape[:2]
        for i in range(4):
            x, y = w * (i + 1) // 7, h * (i * 2 + 1) // 9
            bbox = (x, y, min(x + 40 + i * 97, w), min(y + 25 + i * 20, h))
            crops.append(crop_formula_image(page, bbox, ["inline_formula", "display_formula"][i % 2]))
        seen = [total(model._preprocess(crop)) for crop in crops]
        read = model._infer_batch(crops)
        print(json.dumps({"file": path, "page": index, "seen": seen, "read": read}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
