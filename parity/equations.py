"""Stage `equations`: the LaTeX of formulas in all forms."""
import json, sys
from lxml import etree
from docvortex.analyzers.native.office.errors import LegacyOfficeResourceLimitError
from docvortex.analyzers.native.office.docx.equationxml import DocxEquationXmlDecoder
from docvortex.analyzers.native.office.equation import image, mtef, omml, ooxml

parser = etree.XMLParser(resolve_entities=False)


def of_omml(raw):
    # As the converters do it: a formula that fails is no formula.
    try:
        return str(omml.oMath2Latex(etree.fromstring(raw, parser))).strip() or None
    except Exception:
        return None


FORMS = {
    "omml": of_omml,
    "saved": lambda raw: DocxEquationXmlDecoder().decode(raw.decode()),
    "mtef": mtef.decode_mtef,
    "native": mtef.decode_equation_native,
    "object": lambda raw: ooxml.OoxmlEquationDecoder().decode(raw, prog_id="Equation.3"),
    "picture": lambda raw: image.OfficeImageEquationDecoder().decode(raw),
}


def main(path):
    for line in open(path, encoding="utf-8"):
        form, data = json.loads(line)
        try:
            latex = FORMS[form](bytes.fromhex(data))
        except LegacyOfficeResourceLimitError:
            latex = "too large"
        if latex and any("\ud800" <= c <= "\udfff" for c in latex):
            # Such a text stops Python when it writes the results. The port has
            # no formula then.
            latex = None
        print(json.dumps({"form": form, "data": data, "latex": latex}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
