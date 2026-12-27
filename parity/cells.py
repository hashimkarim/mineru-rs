"""Stage `cells`: the tables on the first pages as each model reads them, and
as both do together; and also with some words as if they were formulas or
pictures."""
import html, json, logging, math, os, sys
os.environ["TQDM_DISABLE"] = "1"
from docvortex.document.pdf.raster import page_to_image
from loguru import logger
from mineru.model.ocr.image import rgb_to_bgr
from mineru.model.runtime.hybrid import HybridLocalModelContextSingleton
from mineru.model.table.selection import recognize_table
import numpy as np
import pypdfium2 as pdfium

logging.disable(logging.CRITICAL)
logger.remove()
MOST = int(os.environ.get("PAGES", 20))
context = None


def with_objects(words):
    words, atomic, pictures = [list(word) for word in words], set(), {}
    for i, word in enumerate(words):
        if i % 5 == 1:
            word[1] = f"<eq>{word[1]}</eq>"
            atomic.add(i)
        elif i % 7 == 3:
            low, high = word[0].min(0).tolist(), word[0].max(0).tolist()
            box = (*low, high[0], high[1] + 30)
            x, y = math.floor((box[0] + box[2]) / 2), math.floor((box[1] + box[3]) / 2)
            word[0] = np.asarray([[x - 1, y - 1], [x + 1, y - 1], [x + 1, y + 1], [x - 1, y + 1]], np.float32)
            word[1] = f'<img src="{i}"/>'
            atomic.add(i)
            pictures[i] = box
    return words, frozenset(atomic), pictures


def main(path):
    global context
    if context is None:
        context = HybridLocalModelContextSingleton().get_model()
    try:
        document = pdfium.PdfDocument(open(path, "rb").read())
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    wired, lynx = context.wired_table_model, context.lynx_table_model
    for index in range(min(MOST, len(document))):
        image, _ = page_to_image(document[index])
        page = np.array(image)
        h, w = page.shape[:2]
        for region in context.layout_model.predict(image):
            if region["label"] != "table":
                continue
            x0, y0, x1, y1 = region["bbox"]
            x0, y0 = max(0, math.floor(x0)), max(0, math.floor(y0))
            x1, y1 = min(w, math.ceil(x1)), min(h, math.ceil(y1))
            if x1 <= x0 or y1 <= y0:
                continue
            crop = page[y0:y1, x0:x1].copy()
            entries = context.table_ocr_model.ocr(rgb_to_bgr(crop))[0] or []
            words = [
                [np.asarray(box, np.float32), html.escape(text.strip()), float(score)]
                for box, (text, score) in entries
                if text.strip()
            ]
            words.sort(key=lambda word: (float(word[0][:, 1].min()), float(word[0][:, 0].min())))
            found = []
            for tokens, atomic, pictures in [(words, frozenset(), {}), with_objects(words)]:
                structure = wired.detect(crop)
                first = structure and wired.render(crop, structure, tokens, atomic, image_boxes=pictures)
                second = lynx.render(crop, lynx.detect(crop, tokens, atomic, image_boxes=pictures))
                both = recognize_table(context, crop, tokens, atomic, image_boxes=pictures)
                found.append([[first, second], both])
            line = {"file": path, "page": index, "bbox": [x0, y0, x1, y1], "words": len(entries), "tables": found}
            print(json.dumps(line, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
