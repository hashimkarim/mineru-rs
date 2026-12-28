"""Stage `drawn`: formulas as the shapes that go into PDF files."""
import json, sys

from docvortex.render._internal.pdf.formula import PdfFormulaError, _render_ziamath_formula
from reportlab.graphics.shapes import Group, Path, Rect
from ziamath.zmath import loadedfonts


def color(value):
    return None if value is None else list(value.rgb())


def shape(value):
    if isinstance(value, Group):
        return [shape(part) for part in value.contents]
    paint = [color(value.fillColor), color(value.strokeColor), value.strokeWidth]
    if isinstance(value, Path):
        return {"path": value.points, "steps": value.operators, "paint": paint}
    assert isinstance(value, Rect)
    return {"rect": [value.x, value.y, value.width, value.height], "paint": paint}


def drawn(formula, inline):
    try:
        found = _render_ziamath_formula(formula, inline=inline, font_size=10.5, color="#1f2937")
    except PdfFormulaError:
        return None
    finally:
        # An empty text leaves the font as it is for texts, also for the formulas after it.
        loadedfonts["default"].language("math", "")
    whole = found.drawing.contents[0]
    size = [found.width, found.height, found.ascent, found.descent, found.axis_height, found.multiline]
    return {"size": size, "at": list(whole.transform), "shapes": shape(whole)}


for line in open(sys.argv[1], encoding="utf-8"):
    formula = json.loads(line)
    print(json.dumps({"formula": formula, "inline": drawn(formula, True), "block": drawn(formula, False)}))
