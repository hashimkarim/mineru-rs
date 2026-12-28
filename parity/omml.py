"""Stage `omml`: formulas, one in each line, as MathML and as Office Math."""
import json, sys
from docvortex.render._internal.common.formula import latex_to_mathml
from docvortex.render._internal.docx.math import latex_to_omml, split_formula_tag
from lxml import etree

SPACE = ' xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"'


def tried(write):
    try:
        return write()
    except Exception:
        return None


def main(path):
    for line in open(path, encoding="utf-8"):
        formula = json.loads(line)
        if isinstance(formula, dict):
            continue
        body, tag = split_formula_tag(formula)
        out = {"formula": formula, "tag": tag}
        for name, display in (("inline", False), ("block", True)):
            out[name] = tried(lambda: latex_to_mathml(formula, display=name))
        omml = tried(lambda: etree.tostring(latex_to_omml(body, display=False), encoding="unicode"))
        out["office"] = omml and omml.replace(SPACE, "")
        print(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
