"""Makes random Excel files for the corpus `made-xlsx`, with what real files
rarely have. make_xlsx.py OUTPUT-DIR EQUATIONS (a file of the corpus
`equations`)"""
import io, json, pathlib, random, sys, zipfile

from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from compound import compound

random.seed(9)
pick, rnd, whole = random.choice, random.random, random.randint
MAIN = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
NS = f'xmlns="{MAIN}" xmlns:r="{REL}"'
DRAW = ('xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" '
        'xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" '
        'xmlns:etc="http://www.wps.cn/officeDocument/2017/etCustomData" '
        f'xmlns:r="{REL}"')
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml."
WORDS = ["Alpha", "beta", " ", "", "a < b & c", "  spaced  ", "中文字", "x005F_1", "*star*", "=1+2", "$5", "é\u00a0è", "\n",
         "long text with several words", "|", "https://x.org", "<b>", "12", "-", "_x000D_", "<p>x</p>"]
FORMATS = ["General", "0.00", "yyyy-mm-dd", "h:mm:ss", "[h]:mm", "d/m/yy h:mm", '"d" 0', "[Red]0", "mm:ss.0", "[$-409]d-mmm;@"]
LINKS = ["https://example.org/a?b=1&amp;c=2", "mailto:a@b.org", "javascript:alert(1)", "other.xlsx", "../x/y.docx", "/root",
         "ftp://x", "file:///c:/x", "  https://x.org  ", "http://"]


def text(): return "".join(pick(WORDS) for _ in range(whole(1, 2))).replace("&", "&amp;").replace("<", "&lt;")


def letters(column):
    out = ""
    while column:
        column, rest = divmod(column - 1, 26)
        out = chr(65 + rest) + out
    return out


def place(row, column): return f"{letters(column)}{row}"


def attrs(**all): return "".join(f' {k}="{v}"' for k, v in all.items() if v is not None)


def maybe(chance, value): return value if rnd() < chance else None


def switch(name, chance=.3): return f"<{name}{attrs(val=maybe(.4, pick(['0', '1', 'true', 'false', 'f', 't'])))}/>" if rnd() < chance else ""


def rich():
    """The inside of a text."""
    kind = rnd()
    if kind < .5:
        return f"<t>{text()}</t>"
    if kind < .53:
        return pick(["", "<t/>", "<r><t/></r>", f"<t>{text()}</t><r><t>b</t></r>"])
    out = ""
    for _ in range(whole(1, 4)):
        look = ""
        if rnd() < .75:
            under = pick(["<u/>", '<u val="double"/>', '<u val="none"/>', '<u val="singleAccounting"/>'] + ['<u val=""/>'] * (rnd() < .05))
            script = f'<vertAlign val="{pick(["superscript", "subscript", "baseline"])}"/>'
            look = f"<rPr>{switch('b')}{switch('i')}{switch('strike', .2)}{maybe(.2, script) or ''}{maybe(.25, under) or ''}<sz val=\"11\"/></rPr>"
        out += f"<r>{look}<t>{text()}</t></r>"
    if rnd() < .1:
        out += '<rPh sb="0" eb="1"><t>phonetic</t></rPh>'
    return out


def picture():
    out = io.BytesIO()
    image = Image.new("RGB", (whole(1, 20), whole(1, 20)), (whole(0, 255), whole(0, 255), whole(0, 255)))
    kind = pick(["png", "png", "jpeg", "gif", "bmp"])
    image.save(out, kind)
    return kind, out.getvalue()


def math():
    run = lambda: f"<m:r><m:t>{pick(['x', 'y+1', 'α', '2', ' ', 'sin'])}</m:t></m:r>"
    body = pick([run, lambda: f"<m:f><m:num>{run()}</m:num><m:den>{run()}</m:den></m:f>", lambda: ""])()
    return f"<m:oMath>{body}</m:oMath>"


class File:
    def __init__(self, equations):
        self.parts, self.types, self.rels, self.strings, self.equations = {}, {}, {}, [], equations
        self.images = {}

    def add(self, name, data, kind=None):
        self.parts[name] = data
        if kind:
            self.types[name] = kind

    def relate(self, part, kind, target, external=False):
        rels = self.rels.setdefault(part, [])
        rels.append(f'<Relationship Id="rId{len(rels) + 1}" Type="{REL}/{kind}" Target="{target}"'
                    f'{attrs(TargetMode="External" if external else None)}/>')
        return f"rId{len(rels)}"

    def media(self):
        if self.images and rnd() < .4:
            return pick(list(self.images))
        kind, data = picture()
        if rnd() < .05:
            data = data[:whole(0, len(data))]
        if rnd() < .1:
            kind, data = "wmf", bytes.fromhex(pick(self.equations["picture"]))
        name = f"xl/media/image{len(self.images) + 1}.{kind}"
        self.images[name] = data
        self.parts[name] = data
        return name

    def target(self, name): return "../" + name[3:] if rnd() < .9 else "/" + name


def marker(tag, row, column):
    return (f"<xdr:{tag}><xdr:col>{column}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{row}</xdr:row>"
            f"<xdr:rowOff>0</xdr:rowOff></xdr:{tag}>")


def area(sheet, rows, columns):
    r, c = whole(1, rows), whole(1, columns)
    name = pick([sheet, sheet, sheet, sheet, f"'{sheet}'", "Other"])
    if rnd() < .05:
        return pick([f"{name}!$A:$B", f"{name}!#REF!", "A1:B2", f"({name}!$A$1,{name}!$B$2)", f"{name}!$1:$2"])
    if rnd() < .4:
        return f"{name}!${letters(c)}${r}"
    side = rnd() < .5
    r2, c2 = (min(rows, r + whole(0, 6)), c) if side else (r, min(columns, c + whole(0, 4)))
    return f"{name}!${letters(c)}${r}:${letters(c2)}${r2}"


def chart(file, sheet, rows, columns):
    number = sum(name.startswith("xl/charts/") for name in file.parts) + 1
    kind = pick(["barChart", "lineChart", "pieChart", "scatterChart", "areaChart"])
    x, y = ("xVal", "yVal") if kind == "scatterChart" else ("cat", "val")
    series = ""
    for i in range(whole(0, 3)):
        name = f"<c:tx><c:strRef><c:f>{area(sheet, rows, columns)}</c:f></c:strRef></c:tx>" if rnd() < .5 else ""
        labels = pick(["numRef", "strRef", "multiLvlStrRef"])
        labels = f"<c:{x}><c:{labels}><c:f>{area(sheet, rows, columns)}</c:f></c:{labels}></c:{x}>" if rnd() < .7 else ""
        if rnd() < .02:
            labels = f"<c:{x}/>"
        values = f"<c:{y}><c:numRef><c:f>{area(sheet, rows, columns)}</c:f></c:numRef></c:{y}>"
        series += f'<c:ser><c:idx val="{i}"/><c:order val="{i}"/>{name}{labels}{values}</c:ser>'
    ids = "" if kind == "pieChart" else '<c:axId val="1"/><c:axId val="2"/>'
    first, second = ("valAx", "valAx") if kind == "scatterChart" else ("catAx", "valAx")
    axes = "" if kind == "pieChart" else "".join(
        f'<c:{a}><c:axId val="{i + 1}"/><c:scaling/><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="{2 - i}"/></c:{a}>'
        for i, a in enumerate([first, second]))
    head = {"barChart": '<c:barDir val="col"/><c:grouping val="clustered"/>', "lineChart": '<c:grouping val="standard"/>',
            "scatterChart": '<c:scatterStyle val="lineMarker"/>', "areaChart": '<c:grouping val="standard"/>'}.get(kind, "")
    name = f"xl/charts/chart{number}.xml"
    file.add(name, f"<c:chartSpace {DRAW}><c:chart><c:plotArea><c:layout/><c:{kind}>{head}{series}{ids}</c:{kind}>{axes}"
                   "</c:plotArea></c:chart></c:chartSpace>",
             "application/vnd.openxmlformats-officedocument.drawingml.chart+xml")
    return name


def drawing(file, sheet, number, rows, columns, objects):
    name, out = f"xl/drawings/drawing{number}.xml", ""
    for i in range(whole(1, 5)):
        row, column = whole(0, rows + 3), whole(0, columns + 3)
        kind = pick(["pic", "pic", "pic", "chart", "chart", "math", "group", "shape"])
        shape = pick(objects) if objects and rnd() < .5 else i + 2
        names = f'<xdr:nvSpPr><xdr:cNvPr id="{shape}" name="Shape {i}"/><xdr:cNvSpPr/></xdr:nvSpPr>'
        sp = lambda inside: (f'<xdr:sp macro="" textlink="">{names}<xdr:spPr/><xdr:txBody><a:bodyPr/><a:p>{inside}</a:p>'
                             "</xdr:txBody></xdr:sp>")
        if kind in ("pic", "group"):
            inside = ""
            for _ in range(whole(1, 2) if kind == "group" else 1):
                rel = file.relate(name, "image", file.target(file.media()))
                inside += (f'<xdr:pic><xdr:nvPicPr><xdr:cNvPr id="{shape}" name="Picture {i}"/><xdr:cNvPicPr/></xdr:nvPicPr>'
                           f'<xdr:blipFill><a:blip r:embed="{rel}"/><a:stretch/></xdr:blipFill><xdr:spPr/></xdr:pic>')
            if kind == "group":
                inside = (f'<xdr:grpSp><xdr:nvGrpSpPr><xdr:cNvPr id="{shape}" name="Group"/><xdr:cNvGrpSpPr/></xdr:nvGrpSpPr>'
                          f"<xdr:grpSpPr/>{inside}</xdr:grpSp>")
        elif kind == "chart":
            rel = file.relate(name, "chart", file.target(chart(file, sheet, rows, columns)))
            inside = (f'<xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{shape}" name="Chart"/><xdr:cNvGraphicFramePr/>'
                      '</xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="1" cy="1"/></xdr:xfrm><a:graphic>'
                      f'<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart r:id="{rel}"/></a:graphicData>'
                      "</a:graphic></xdr:graphicFrame>")
        else:
            # Formulas are inside of alternatives, which openpyxl does not see.
            inside = sp("" if kind == "shape" else "".join(math() for _ in range(whole(1, 2))))
            inside = ('<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006">'
                      f'<mc:Choice Requires="a14">{inside}</mc:Choice><mc:Fallback/></mc:AlternateContent>')
        anchor = pick(["twoCellAnchor"] * 4 + ["oneCellAnchor"] * 2 + ["absoluteAnchor"])
        head = {"twoCellAnchor": marker("from", row, column) + marker("to", row + 2, column + 2),
                "oneCellAnchor": marker("from", row, column) + '<xdr:ext cx="9" cy="9"/>',
                "absoluteAnchor": '<xdr:pos x="1" y="1"/><xdr:ext cx="9" cy="9"/>'}[anchor]
        out += f"<xdr:{anchor}>{head}{inside}<xdr:clientData/></xdr:{anchor}>"
    file.add(name, f"<xdr:wsDr {DRAW}>{out}</xdr:wsDr>", "application/vnd.openxmlformats-officedocument.drawing+xml")
    return name


def cell(file, row, column, styles, named):
    kind, style = rnd(), maybe(.4, whole(0, styles - 1))
    head = attrs(r=place(row, column) if rnd() < .97 else None, s=style)
    if kind < .4:
        file.strings.append(rich())
        return f'<c{head} t="s"><v>{len(file.strings) - 1}</v></c>'
    if kind < .7:
        number = pick([whole(-5, 60000), whole(0, 99) / 8, "1E5", "1.5e-7", "45000.5", "0.1", "60", "59", "0", "-1.5", "3000000", "007",
                       "123456789012345678901234567890", "1.0", "2958466", ""])
        return f"<c{head}><v>{number}</v></c>"
    if kind < .76:
        return f'<c{head} t="inlineStr"><is>{rich().replace(chr(60) + "u val=" + chr(34) * 2 + "/>", "")}</is></c>'
    if kind < .8:
        return f'<c{head} t="b"><v>{pick([0, 1])}</v></c>'
    if kind < .84:
        return f'<c{head} t="str"><f>A1&amp;"x"</f><v>{text()}</v></c>'
    if kind < .87:
        return f'<c{head} t="e"><v>#DIV/0!</v></c>'
    if kind < .9:
        return f'<c{head} t="d"><v>{pick(["2020-01-02", "2020-01-02T03:04:05", "12:30:00", "2020-01-02T03:04:05Z"])}</v></c>'
    if kind < .93 and named:
        return f'<c{head} t="str"><v>=DISPIMG("{pick(named)}",1)</v></c>'
    return f"<c{head}/>"


def sheet(file, number, title, styles, named):
    name = f"xl/worksheets/sheet{number}.xml"
    rows, columns = whole(1, 14), whole(1, 9)
    density = pick([.2, .5, .8, 1])
    data, row = "", 0
    while row < rows:
        row += 1 if rnd() < .85 else whole(2, 5)
        cells = "".join(cell(file, row, column, styles, named) for column in range(1, columns + 1) if rnd() < density)
        if cells or rnd() < .3:
            data += f'<row{attrs(r=row if rnd() < .97 or row > 1 else None)}>{cells}</row>'
    if rnd() < .05:
        data += f'<row r="{pick([5000, 1048576])}"><c r="{pick(["A", "XFD"])}{pick([5000, 1048576])}"><v>9</v></c></row>'
    after = ""
    if rnd() < .5:
        merged = []
        for _ in range(whole(1, 4)):
            r, c = whole(1, rows), whole(1, columns)
            r2, c2 = r + pick([0, 0, 1, 2, 3]), c + pick([0, 1, 1, 2, 3])
            if rnd() < .05:
                r2 = r + pick([64, 65, 200, 2000])
            if rnd() < .05:
                c2 = c + pick([63, 64, 70, 300])
            box = (r, r2, c, c2)
            overlaps = rnd() < .1
            # Python keeps the areas in a set: of two with the same first cell a random one counts.
            if overlaps and any((r, c) == (o[0], o[2]) for o in merged):
                continue
            if overlaps or not any(r <= o[1] and o[0] <= r2 and c <= o[3] and o[2] <= c2 for o in merged):
                merged.append(box)
        after += "<mergeCells>" + "".join(f'<mergeCell ref="{place(r, c)}:{place(r2, c2)}"/>' for r, r2, c, c2 in merged) + "</mergeCells>"
    if rnd() < .4:
        links = ""
        for _ in range(whole(1, 4)):
            r, c = whole(1, rows + 1), whole(1, columns + 1)
            ref = place(r, c) if rnd() < .8 else f"{place(r, c)}:{place(r + whole(0, 2), c + whole(0, 2))}"
            rel = file.relate(name, "hyperlink", pick(LINKS), True) if rnd() < .7 else None
            location = maybe(.4, pick(["Sheet2!A1", "'My sheet'!B2", ""]))
            links += f'<hyperlink ref="{ref}"{attrs(location=location, display=maybe(.3, "shown"))}{f" r:id={chr(34)}{rel}{chr(34)}" if rel else ""}/>'
        after += f"<hyperlinks>{links}</hyperlinks>"
    objects, ole = [], ""
    if rnd() < .15:
        for i in range(whole(1, 2)):
            shape = 1025 + i
            objects.append(shape)
            stream = bytes.fromhex(pick(file.equations["native"]))
            part = f"xl/embeddings/oleObject{number}_{i}.bin"
            file.add(part, compound({"Equation Native": stream} if rnd() < .8 else {"Other": b"x"}))
            rel = file.relate(name, "oleObject", "../embeddings/" + part.split("/")[-1])
            inside = ""
            if rnd() < .6:
                shown = file.relate(name, "image", file.target(file.media()))
                inside = (f'<objectPr defaultSize="0" r:id="{shown}"><anchor moveWithCells="1">'
                          f'{marker("from", whole(0, rows), whole(0, columns)).replace("<xdr:from>", "<from>").replace("</xdr:from>", "</from>")}'
                          f'{marker("to", 9, 9).replace("<xdr:to>", "<to>").replace("</xdr:to>", "</to>")}</anchor></objectPr>')
            program = pick(["Equation.3", "Equation.DSMT4", "Equation.DSMT4", "Excel.Sheet.8"])
            ole += (f'<oleObject progId="{program}" shapeId="{shape}" r:id="{rel}"'
                    f'{attrs(dvAspect=maybe(.15, "DVASPECT_ICON"), link=maybe(.05, "x"))}>{inside}</oleObject>')
        ole = f"<oleObjects>{ole}</oleObjects>"
    if rnd() < .5:
        part = drawing(file, title, number, rows, columns, objects)
        after += f'<drawing r:id="{file.relate(name, "drawing", file.target(part))}"/>'
    if objects and rnd() < .6:
        part = f"xl/drawings/vmlDrawing{number}.vml"
        shapes = ""
        for shape in objects:
            rel = file.relate(part, "image", file.target(file.media()))
            where = pick([f"<x:Anchor> {whole(0, 5)}, 1, {whole(0, 9)}, 2, 5, 1, 9, 2</x:Anchor>", f"<x:Row>{whole(0, 9)}</x:Row><x:Column>2</x:Column>", ""])
            shapes += (f'<v:shape id="_x0000_s{shape}" type="#t"><v:imagedata o:relid="{rel}" r:id="{rel}"/>'
                       f'<x:ClientData ObjectType="Pict">{where}</x:ClientData></v:shape>')
        file.add(part, f'<xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" '
                       f'xmlns:x="urn:schemas-microsoft-com:office:excel" xmlns:r="{REL}">{shapes}</xml>')
        after += f'<legacyDrawing r:id="{file.relate(name, "vmlDrawing", "../drawings/" + part.split("/")[-1])}"/>'
    file.add(name, f'<worksheet {NS} xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing">'
                   f"<sheetData>{data}</sheetData>{after}{ole}</worksheet>", TYPE + "worksheet+xml")
    return name


def make(path, equations):
    file, book = File(equations), "xl/workbook.xml"
    styles = [pick([0, 0, 14, 22, 46, 2, 9, *range(164, 164 + len(FORMATS))]) for _ in range(whole(2, 8))]
    named = []
    if rnd() < .2:
        images = ""
        for i in range(whole(1, 3)):
            named.append(f"ID_{i}")
            rel = file.relate("xl/cellimages.xml", "image", pick(["", "/xl/"]) * 0 + file.media()[3:])
            images += (f'<etc:cellImage><xdr:pic><xdr:nvPicPr><xdr:cNvPr id="{i}" name="ID_{i}"/></xdr:nvPicPr>'
                       f'<xdr:blipFill><a:blip r:embed="{rel}"/></xdr:blipFill></xdr:pic></etc:cellImage>')
        file.add("xl/cellimages.xml", f"<etc:cellImages {DRAW}>{images}</etc:cellImages>")
        named.append("ID_none")
    sheets = ""
    for number in range(1, pick([1, 1, 2, 3]) + 1):
        title = pick(["Data", "Sheet1", "data", "My sheet", "表", f"S{number}"])
        rel = file.relate(book, "worksheet", f"worksheets/sheet{number}.xml")
        sheets += f'<sheet name="{title}" sheetId="{number}"{attrs(state=maybe(.15, pick(["hidden", "veryHidden", "visible"])))} r:id="{rel}"/>'
        sheet(file, number, title, len(styles), named)
    mac = attrs(date1904=maybe(.1, pick([0, 1, "true"])))
    file.add(book, f"<workbook {NS}><workbookPr{mac}/><sheets>{sheets}</sheets></workbook>", TYPE + "sheet.main+xml")
    file.relate(book, "styles", "styles.xml")
    file.relate(book, "sharedStrings", "sharedStrings.xml")
    formats = "".join(f'<numFmt numFmtId="{164 + i}" formatCode="{f.replace(chr(34), "&quot;")}"/>' for i, f in enumerate(FORMATS))
    looks = "".join(f'<xf numFmtId="{style}" fontId="0" fillId="0" borderId="0"/>' for style in styles)
    file.add("xl/styles.xml", f'<styleSheet {NS}><numFmts>{formats}</numFmts><fonts><font><sz val="11"/></font></fonts>'
                              f"<fills><fill><patternFill/></fill></fills><borders><border/></borders><cellXfs>{looks}</cellXfs></styleSheet>",
             TYPE + "styles+xml")
    file.add("xl/sharedStrings.xml", f"<sst {NS}>{''.join(f'<si>{s}</si>' for s in file.strings)}</sst>", TYPE + "sharedStrings+xml")
    package = "http://schemas.openxmlformats.org/package/2006/"
    file.parts["_rels/.rels"] = (f'<Relationships xmlns="{package}relationships"><Relationship Id="rId1" Type="{REL}/officeDocument" '
                                 'Target="xl/workbook.xml"/></Relationships>')
    for part, rels in file.rels.items():
        folder, name = part.rsplit("/", 1)
        file.parts[f"{folder}/_rels/{name}.rels"] = f'<Relationships xmlns="{package}relationships">{"".join(rels)}</Relationships>'
    types = "".join(f'<Override PartName="/{name}" ContentType="{kind}"/>' for name, kind in file.types.items())
    types += "".join(f'<Default Extension="{e}" ContentType="{t}"/>' for e, t in [
        ("rels", "application/vnd.openxmlformats-package.relationships+xml"), ("xml", "application/xml"), ("png", "image/png"),
        ("jpeg", "image/jpeg"), ("gif", "image/gif"), ("bmp", "image/bmp"), ("wmf", "image/x-wmf"),
        ("bin", "application/vnd.openxmlformats-officedocument.oleObject"), ("vml", "application/vnd.openxmlformats-officedocument.vmlDrawing")])
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as out:
        out.writestr("[Content_Types].xml", f'<Types xmlns="{package}content-types">{types}</Types>')
        for name, data in file.parts.items():
            out.writestr(name, data)


def main(folder, equations):
    known = {}
    for line in open(equations):
        kind, data = json.loads(line)
        known.setdefault(kind, []).append(data)
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    for i in range(800):
        make(folder / f"{i:03}.xlsx", known)


if __name__ == "__main__":
    main(*sys.argv[1:])
