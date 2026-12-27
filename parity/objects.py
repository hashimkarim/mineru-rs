"""Stage `objects`: what pypdf reads from the PDF files given as arguments."""
import hashlib, json, logging, sys
import pypdf
from pypdf.generic import ContentStream, NullObject

logging.disable(logging.CRITICAL)
digest = lambda data: hashlib.sha256(data).hexdigest()[:16]


def fonts(page):
    found = []
    resources = page.get("/Resources")
    resources = resources.get_object() if resources is not None else {}
    if isinstance(resources, NullObject):
        return []
    listed = resources.get("/Font")
    for name, font in (listed.get_object() if listed is not None else {}).items():
        font = font.get_object()
        base = font.get("/BaseFont")
        unicode = font.get("/ToUnicode")
        unicode = unicode.get_object() if unicode is not None else None
        unicode = digest(unicode.get_data()) if hasattr(unicode, "get_data") else None
        found.append([name[1:], str(base.get_object())[1:] if base is not None else None, unicode])
    return sorted(found, key=lambda f: json.dumps(f, ensure_ascii=False, separators=(",", ":")))


for path in sys.argv[1:]:
    try:
        reader = pypdf.PdfReader(path)
        if reader.is_encrypted and not reader.decrypt(""):
            raise ValueError
        pages = list(reader.pages)
    except Exception:
        print(json.dumps({"file": path, "error": True}, separators=(",", ":")))
        continue
    for index, page in enumerate(pages):
        content = page.get("/Contents")
        content = content.get_object() if content is not None else None
        try:
            stream = ContentStream(content, reader)
            data, count = stream.get_data(), len(stream.operations)
        except Exception as error:
            data, count = b"", repr(error)
        box = [float(v.get_object()) for v in page["/MediaBox"]]
        print(json.dumps({"file": path, "page": index, "box": box, "content": [len(data), digest(data)],
                          "operators": count, "fonts": fonts(page)}, ensure_ascii=False, separators=(",", ":")))
