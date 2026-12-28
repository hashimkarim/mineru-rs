"""Stage `drawing`: what WMF and EMF files become as SVG and as PNG."""
import base64, json, sys
from metafile_render import render_metafile
from metafile_render.models import MetafileMalformedError, MetafileResourceLimitError, MetafileUnsupportedError

KINDS = {MetafileMalformedError: "malformed", MetafileResourceLimitError: "limit", MetafileUnsupportedError: "unsupported"}


def one(data, kind, size):
    try:
        result = render_metafile(data, output_format=kind, dpi=200, size_hint=size)
    except tuple(KINDS) as error:
        return "error: " + next(name for known, name in KINDS.items() if isinstance(error, known))
    except (OverflowError, ValueError, ZeroDivisionError):
        # The port has no other kinds of errors.
        return "error: malformed"
    return result.data.decode() if kind == "svg" else "data:image/png;base64," + base64.b64encode(result.data).decode()


def main(path):
    with open(path, "rb") as file:
        data = file.read()
    for kind in ("svg", "png"):
        for size in (None, (180, 121)):
            print(json.dumps({"kind": kind, "size": size, "file": one(data, kind, size)}, ensure_ascii=False))


main(sys.argv[1])
