"""Stage `classify`: whether a PDF needs OCR, and what the decision rests on."""
import json, logging, sys
from docvortex.document.pdf import PDFDocument, classify
from loguru import logger
from pypdf import PdfReader

logging.disable(logging.CRITICAL)
logger.remove()


def main(path):
    data = open(path, "rb").read()
    try:
        document = PDFDocument(data)
        count = document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    # The document's own handle, as `classify` gets it.
    seen = []
    whole = classify._collect_pdfium_text_samples
    classify._collect_pdfium_text_samples = lambda *a: seen.extend(whole(*a)) or seen
    print(json.dumps({"file": path, "kind": document.classify()}))
    classify._collect_pdfium_text_samples = whole
    pages = classify.get_sample_page_indices(count)
    try:
        fonts = classify._get_font_resource_signals_pypdf(data, pages)
    except Exception:
        fonts = None
    for sample in seen:
        index = sample["page_index"]
        found = {"file": path, "page": index, "text": len(sample["cleaned_text"]), "chars": sample["char_count"]}
        for key in ("null", "replacement", "control", "private_use"):
            found[key] = sample[f"{key}_char_count"]
        found["unmapped"] = sample["unicode_map_error_count"]
        names = sample["font_non_generated_char_counts"]
        cjk = sample["font_non_generated_cjk_char_counts"]
        found["fonts"] = {name: [n, cjk.get(name, 0)] for name, n in sorted(names.items()) if n}
        found["on_images"] = [sample["image_text_chars"], sample["painted_image_text_chars"], sample["image_backed_ocr"]]
        if fonts is not None:
            usage = fonts["cid_without_to_unicode_usage"].get(index, {})
            found["cid"] = usage.get("cid_font_char_count", 0)
            found["latin"] = sorted(fonts["latin_charset_with_to_unicode"]["page_fonts"].get(index, ()))
        print(json.dumps(found))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
