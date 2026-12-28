"""Stage `letters`: how large texts are, and how they are drawn."""
import hashlib, json, sys
from PIL import Image
from metafile_render.fonts.resolve import resolve_font


def main(path):
    for line in open(path, encoding="utf-8"):
        case = json.loads(line)
        out = {"case": case}
        try:
            font = resolve_font(case["name"], case["size"], case["weight"], case["italic"], case["charset"]).font
            text, anchor = case["text"], case["anchor"]
            out["metrics"], out["length"] = list(font.getmetrics()), font.getlength(text)
            out["bbox"] = list(font.getbbox(text, "L", anchor=anchor))
            mask, offset = font.getmask2(text, "L", anchor=anchor, start=tuple(case["start"]))
            out["size"], out["offset"] = list(mask.size), list(offset)
            out["pixels"] = hashlib.sha256(Image.Image()._new(mask).tobytes() if 0 not in mask.size else b"").hexdigest()
        except OSError as error:
            out["error"] = True
        print(json.dumps(out, ensure_ascii=False))


main(sys.argv[1])
