"""Stage `to_html`: the documents in a file with results as HTML, with each of
the options, and as the server writes them, with their pictures in them."""
import hashlib, json, logging, sys

logging.disable(logging.CRITICAL)
from docvortex.export.html import embed_html_images
from docvortex.export.files import materialize_middle, validate_materialized_assets
from loguru import logger
from mineru.render.contracts import RenderMode
from mineru.render.html import render_html
from mineru.types import MiddleJson

logger.remove()


def written(middle):
    yield "default", render_html(middle, standalone=False)
    yield "full", render_html(middle, standalone=False, mode=RenderMode.FULL, asset_base_url="a b/ü")
    yield "places", render_html(middle, standalone=False, include_source_map=True, asset_base_url="https://x.org/y")
    yield "places, full", render_html(middle, standalone=False, include_source_map=True, mode=RenderMode.FULL)
    yield "title", render_html(middle, document_title=" <T> ")
    try:
        middle, assets = materialize_middle(middle)
        validate_materialized_assets(middle, assets)
        html = embed_html_images(render_html(middle), assets).encode("utf-8", errors="replace")
        yield "server", hashlib.sha256(html).hexdigest()[:16]
    except ValueError as error:
        print(error, file=sys.stderr)
        yield "server", "error"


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
