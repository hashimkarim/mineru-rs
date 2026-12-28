"""Writes the tables of the standard PDF fonts for crates/typeset, from ReportLab.

    $PY tools/gen_pdf_fonts.py crates/typeset/src/data
"""
import sys
from pathlib import Path

from reportlab.pdfbase import _cidfontdata, _fontdata, cidfonts, pdfdoc, pdfmetrics

out = Path(sys.argv[1])
styles = ["", "-Bold", "-Oblique", "-BoldOblique"]
names = [family + style for family in ("Helvetica", "Courier") for style in styles] + ["Symbol", "ZapfDingbats"]
lines = ["# font, ascent, descent, width of each byte"]
for name in names:
    font = pdfmetrics.getFont(name)
    lines.append("\t".join([name, *map(str, _fontdata.ascent_descent[name]), " ".join(map(str, font.widths))]))
(out / "fonts.tsv").write_text("\n".join(lines) + "\n")

lines = ["# encoding, then characters and their bytes in hexadecimal"]
for name in ("WinAnsiEncoding", "SymbolEncoding", "ZapfDingbatsEncoding", "pdfdoc"):
    found = []
    for code in range(0x110000):
        try:
            found.append(f"{code:x}:{chr(code).encode(name)[0]:x}")
        except UnicodeEncodeError:
            pass
    lines.append(name + "\t" + " ".join(found))
(out / "encodings.tsv").write_text("\n".join(lines) + "\n")

lines = ["# font, ascent, descent, widths of characters that are not 1000 wide; then the font in a PDF file"]
document = pdfdoc.PDFDocument()
for name in ("STSong-Light", "HeiseiMin-W3", "HYSMyeongJo-Medium"):
    font = cidfonts.UnicodeCIDFont(name)
    widths = " ".join(f"{ord(char):x}:{width}" for char, width in sorted(font.unicodeWidths.items()))
    info = dict(_cidfontdata.CIDFontInfo[name], Name="/{name}", Encoding="/" + font.encodingName)
    shown = cidfonts.structToPDF(info).format(document).decode()
    lines.append("\t".join([name, str(font.face.ascent), str(font.face.descent), widths, shown.replace("\n", "\\n")]))
(out / "cid_fonts.tsv").write_text("\n".join(lines) + "\n")
