"""Stage `layout`: what the layout model finds on each page. The first pages
only of long files."""
import json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from docvortex.document.pdf.raster import page_to_image
from loguru import logger
from mineru.model.layout.pp_doclayout_v4_onnx import PPDocLayoutV4LayoutModelONNX
import pypdfium2 as pdfium

logging.disable(logging.CRITICAL)
logger.remove()
MODEL = os.environ["MODELS"] + "/Layout/PP-DocLayoutV4/inference.onnx"
MOST = int(os.environ.get("PAGES", 20))
model = None


def main(path):
    global model
    if model is None:
        model = PPDocLayoutV4LayoutModelONNX(MODEL)
    try:
        document = pdfium.PdfDocument(open(path, "rb").read())
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    for index in range(min(MOST, len(document))):
        image, _ = page_to_image(document[index])
        found = [[r["label"], r["score"], *r["bbox"], r["index"]] for r in model.predict(image)]
        print(json.dumps({"file": path, "page": index, "regions": found}))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
