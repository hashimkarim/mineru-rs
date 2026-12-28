"""Stage `to_epub`: the documents in a file with results as books, part by part,
also with their pictures as files like on the server."""
import base64, hashlib, io, json, logging, re, sys, zipfile
from datetime import datetime, timedelta, timezone

logging.disable(logging.CRITICAL)
from docvortex.export.files import materialize_middle, validate_materialized_assets
from loguru import logger
from mineru.render import render_epub
from mineru.types import MiddleJson
from PIL import Image

logger.remove()


def parts(data):
    """PNG files are named after what they show, as Pillow packs those that it
    converts in its own way. Their order comes from their names, so it is left
    out."""
    out, names = [], {}
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for info in archive.infolist():
            name, part = info.filename, archive.read(info)
            if name.endswith(".png"):
                with Image.open(io.BytesIO(part)) as image:
                    pixels = image.convert("RGB").tobytes()
                    if "A" in image.getbands():
                        pixels += image.getchannel("A").tobytes()
                    shown = hashlib.sha256(f"{image.width} {image.height} ".encode() + pixels).hexdigest()
                names[name[12:-4]] = shown
                part = ""
            elif name.startswith("EPUB/assets"):
                part = hashlib.sha256(part).hexdigest()[:16]
            else:
                part = part.decode()
            out.append([name, part, info.compress_type])
    for old, new in names.items():
        for entry in out:
            entry[0], entry[1] = entry[0].replace(old, new), entry[1].replace(old, new)
    for entry in out:
        if entry[0].endswith(".opf"):
            entry[1] = "\n".join(sorted(re.sub(r'id="asset-\d+" ', "", entry[1]).split("\n")))
    # The time of the first file, as DOS has it.
    return [data[10:14].hex(), sorted(out)]


def tried(write):
    try:
        return parts(write())
    except Exception as error:
        print(type(error).__name__, str(error)[:200], file=sys.stderr)
        return "error"


def server(middle):
    middle, assets = materialize_middle(middle)
    validate_materialized_assets(middle, assets)
    when = datetime(2020, 2, 29, 23, 30, 59, tzinfo=timezone(timedelta(hours=-1)))
    return render_epub(
        middle,
        title=" <A> & \x01ü ",
        authors=(" A. B ", "C & D"),
        language=" zh-Hans-CN ",
        identifier=" urn:isbn:1 ",
        modified_at=when,
        asset_resolver=assets.__getitem__,
    )


def written(middle):
    old = datetime(1972, 2, 29, 1, 2, 3, tzinfo=timezone.utc)
    yield "default", tried(lambda: render_epub(middle, modified_at=old))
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
