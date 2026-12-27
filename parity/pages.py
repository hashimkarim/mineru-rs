"""Stage `pages`: the pages of the document from the blocks of the native
steps alone, without pictures and without models, and their Markdown."""
import contextlib, json, logging, sys
from docvortex.analyzers.native.pdf import pipeline
from docvortex.content import normalize_pdf_model_text
from docvortex.document.pdf import PDFDocument
from docvortex.postprocess.pages import model_json_to_pages
from docvortex.render.contracts import RenderMode
from docvortex.render.markdown import render_markdown
from docvortex.schema import DocumentMetadata, MiddleJson, ModelJson, Producer
from loguru import logger
from mineru.backend.analysis.pdf.flash_unicode_repair import FlashUnicodeLineRepairer
from mineru.backend.analysis.pdf.normalization import _normalize_pdf_model_list

logging.disable(logging.CRITICAL)
logger.remove()


def lacks_characters(document, index):
    snapshot = document.get_page_snapshot(index, visible_only=True)
    return bool(snapshot.unicode_map_error_indices)


def main(path, repair=False):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    if repair and not any(lacks_characters(document, i) for i in range(document.page_count)):
        print(json.dumps({"file": path, "complete": True}))
        return
    try:
        with FlashUnicodeLineRepairer(document) if repair else contextlib.nullcontext() as reader:
            found = pipeline._analyze_native_document(document, unicode_error_line_repairer=reader)
    except Exception as error:
        print(json.dumps({"file": path, "stopped": type(error).__name__}))
        return
    normalize_pdf_model_text(found)
    _normalize_pdf_model_list(found)
    metadata = DocumentMetadata(file_suffix="pdf", producer=Producer(name="mineru", version="4.5.6"))
    pages = model_json_to_pages(ModelJson(pages=found, page_index_map=[], metadata=metadata, extensions={}))
    for page in pages:
        print(json.dumps({"file": path, "page": page.to_dict()}, ensure_ascii=False))
    document = MiddleJson(pages=pages, is_full_document=True, metadata=metadata)
    markdown = [render_markdown(document, mode=mode) for mode in (RenderMode.DEFAULT, RenderMode.FULL)]
    print(json.dumps({"file": path, "markdown": markdown}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
