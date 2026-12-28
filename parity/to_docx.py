"""Stage `to_docx`: the documents in a file with results as Word files, part by
part, also with their pictures as files like on the server."""
import base64, hashlib, io, json, logging, sys, zipfile

logging.disable(logging.CRITICAL)
from docvortex.export.files import materialize_middle, validate_materialized_assets
from loguru import logger
from mineru.render.docx import render_docx
from mineru.types import MiddleJson

logger.remove()


def parts(data):
    out = []
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for name in archive.namelist():
            part = archive.read(name)
            if name in ("word/document.xml", "[Content_Types].xml") or name.endswith(".rels"):
                part = part.decode()
            elif name.endswith(".png"):
                # PNG files are compared by what they show.
                part = f"data:image/png;base64,{base64.b64encode(part).decode()}"
            else:
                part = hashlib.sha256(part).hexdigest()[:16]
            out.append([name, part])
    return out


def tried(write):
    try:
        return parts(write())
    except Exception as error:
        print(type(error).__name__, str(error)[:200], file=sys.stderr)
        return "error"


def server(middle):
    middle, assets = materialize_middle(middle)
    validate_materialized_assets(middle, assets)
    return render_docx(middle, asset_resolver=assets.__getitem__)


def written(middle):
    yield "default", tried(lambda: render_docx(middle))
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
