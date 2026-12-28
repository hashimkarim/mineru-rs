"""Stage `to_latex`: the documents in a file with results as LaTeX, and with
their pictures as the server writes them."""
import base64, hashlib, json, logging, sys

logging.disable(logging.CRITICAL)
from docvortex.api import render as render_artifact
from docvortex.export.files import materialize_middle, validate_materialized_assets
from loguru import logger
from mineru.render.latex import render_latex
from mineru.types import MiddleJson

logger.remove()


def tried(write):
    try:
        return write()
    except ValueError as error:
        print(str(error)[:200], file=sys.stderr)
        return "error"


def server(middle):
    middle, assets = materialize_middle(middle)
    validate_materialized_assets(middle, assets)
    made = render_artifact(middle, "latex", assets=assets)
    files = []
    for name, data in sorted(made.assets.items()):
        # PNG files are compared by what they show.
        files.append([name, f"data:image/png;base64,{base64.b64encode(data).decode()}" if name.endswith(".png") else hashlib.sha256(data).hexdigest()[:16]])
    return [made.content.decode(), files]


def written(middle):
    yield "default", tried(lambda: render_latex(middle))
    yield "base", tried(lambda: render_latex(middle, asset_base_path="C:\\a b/", document_title=" {T} "))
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
