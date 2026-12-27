"""Stage `risk`: how far the blocks of each page can be trusted, from the
native steps alone."""
import json, logging, sys
from docvortex.analyzers.native.models import PdfModel
from docvortex.document.pdf import PDFDocument
from loguru import logger

logging.disable(logging.CRITICAL)
logger.remove()


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    model = PdfModel()
    try:
        model.predict(document, pdf_structure="off", collect_layout_diagnostics=True)
    except Exception as error:
        print(json.dumps({"file": path, "stopped": type(error).__name__}))
        return
    for index, page in enumerate(model.layout_page_assessments):
        found = {"file": path, "page": index, "points": page.risk_points, "domains": list(page.domain_points.values())}
        # The reasons are for the reader of a difference only.
        print(json.dumps(found))
        print(json.dumps(page.reasons, ensure_ascii=False), file=sys.stderr)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
