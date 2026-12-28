"""Stage `to_lists`: the documents in a file with results as content lists of
version 1 and 2, also with other signs around formulas."""
import json, logging, sys

logging.disable(logging.CRITICAL)
from docvortex.options import LatexDelimitersConfig
from loguru import logger
from mineru.render._internal.content_list.v1 import render_content_list
from mineru.render._internal.content_list.v2 import render_content_list_v2
from mineru.types import MiddleJson

logger.remove()
OTHER = LatexDelimitersConfig.model_validate(
    {"display": {"left": "\\[", "right": "\\]"}, "inline": {"left": "\\(", "right": "\\)"}}
)


def written(middle):
    yield "v1", render_content_list(middle)
    yield "v2", render_content_list_v2(middle)
    yield "v1, base", render_content_list(middle, asset_base_url="a b/ü/", latex_delimiters=OTHER)
    yield "v2, base", render_content_list_v2(middle, asset_base_url="a b/ü/", latex_delimiters=OTHER)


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
