"""Stage `to_pdf`: the documents in a file with results as PDF files, object by
object, with the data of streams as it is before packing."""
import base64, hashlib, json, logging, re, sys, zlib

logging.disable(logging.CRITICAL)
from docvortex.export.files import materialize_middle
from loguru import logger
from mineru.render.contracts import PdfLayout
from mineru.render.pdf import render_pdf
from mineru.types import MiddleJson
from ziamath.zmath import loadedfonts

logger.remove()
OBJECT = re.compile(rb"(\d+) 0 obj\r?\n(.*?)\r?\nendobj", re.S)
STREAM = re.compile(rb"(.*?)stream\r?\n(.*?)endstream", re.S)


def shown(data):
    """An object as text; the length of a packed stream says nothing."""
    found = STREAM.fullmatch(data)
    if not found:
        return data.decode("latin-1")
    head, data = found.groups()
    head = head.decode("latin-1")
    if "/ASCII85Decode" in head:
        data = base64.a85decode(data.strip().removesuffix(b"~>"))
    if "/FlateDecode" in head:
        data = zlib.decompress(data)
    head = re.sub(r"/Length \d+", "/Length", head)
    if "/Subtype /Image" in head or "/Length1" in head:
        return [head, len(data), hashlib.sha256(data).hexdigest()[:16]]
    return [head, data.decode("latin-1")]


def parts(data):
    trailer = data[data.rindex(b"trailer"):].split(b"startxref")[0].decode("latin-1")
    # The mark of a file is made from its packed data.
    trailer = re.sub(r"\[<\w+><\w+>\]", "[]", trailer)
    return [[int(number), shown(body)] for number, body in OBJECT.findall(data)] + [trailer]


def tried(write):
    # An empty text in a formula changes the font for all that come after it.
    if "default" in loadedfonts:
        loadedfonts["default"].language("math", "")
    try:
        return parts(write())
    except Exception as error:
        print(type(error).__name__, str(error)[:200], file=sys.stderr)
        return "error"


def server(middle):
    middle, assets = materialize_middle(middle)
    return render_pdf(middle, asset_resolver=assets.__getitem__)


def written(middle):
    yield "reflow", tried(lambda: render_pdf(middle, layout=PdfLayout.REFLOW, document_title=" A \x01 title\n"))
    yield "original", tried(lambda: render_pdf(middle, layout=PdfLayout.ORIGINAL))
    yield "server", tried(lambda: server(middle))


def main(path):
    number = 0
    for line in open(path, encoding="utf-8"):
        value = json.loads(line)
        if "middle" not in value:
            continue
        try:
            middle = MiddleJson.from_dict(value["middle"])
        except ValueError as error:
            print(error, file=sys.stderr)
            found = [("refused", None)]
        else:
            found = written(middle)
        for name, value in found:
            print(json.dumps({"document": number, "name": name, "value": value}, ensure_ascii=False))
        number += 1


main(sys.argv[1])
