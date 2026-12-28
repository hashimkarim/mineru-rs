"""Makes random PowerPoint files for the corpus `made-pptx`, with what real
files rarely have. make_pptx.py OUTPUT-DIR"""
import io, pathlib, random, sys, zipfile

from PIL import Image

random.seed(8)
pick, rnd, whole = random.choice, random.random, random.randint
NS = ('xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
      'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
      'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
      'xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main" '
      'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" '
      'xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" '
      'xmlns:asvg="http://schemas.microsoft.com/office/drawing/2016/SVG/main" '
      'xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"')
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"
TYPE = "application/vnd.openxmlformats-officedocument.presentationml."
WORDS = ["Alpha", "beta", " ", "", "a < b & c", "  spaced  ", "中文字", "x_1", "*star*", "1. one", "- dash", "$5", "é\u00a0è",
         "long text with several words", "\n", "\t", "|", "# no", "https://x.org", "<b>"]
TITLES = ["title", "ctrTitle", "subTitle"]
PLACES = [*TITLES, *TITLES, "body", "body", "obj", None, "pic", "tbl", "chart", "dt", "ftr", "sldNum", "hdr", "clipArt", "media", "dgm"]


def text(): return "".join(pick(WORDS) for _ in range(whole(1, 3))).replace("&", "&amp;").replace("<", "&lt;")


def attrs(**all):
    return "".join(f' {k}="{v}"' for k, v in all.items() if v is not None)


def maybe(chance, value): return value if rnd() < chance else None


def look(tag="a:rPr", links=()):
    """Properties of letters."""
    toggles = ["1", "0", "1", "true", "false", "on", "off", "t", "x", " 1 "]
    sizes = [1200, 1200, 1200, 1400, 1800, 1800, 2000, 2400, 2400, 3200, 1250, 1245, "x"]
    link = ""
    if links and rnd() < .2:
        link = f'<a:hlinkClick r:id="{pick(links)}"/>' if rnd() < .95 else "<a:hlinkClick/>"
    return (f"<{tag}{attrs(sz=maybe(.6, pick(sizes)), b=maybe(.5, pick(toggles)), i=maybe(.15, pick(toggles)))}"
            f"{attrs(u=maybe(.15, pick(['sng', 'none', 'dbl', 'off'])), strike=maybe(.1, pick(['sngStrike', 'noStrike', 'dblStrike'])))}>"
            f"{link}</{tag}>")


def bullet():
    return pick(["", "", '<a:buNone/>', '<a:buChar char="•"/>', '<a:buAutoNum type="arabicPeriod"/>', '<a:buBlip/>',
                 f'<a:buAutoNum type="arabicPeriod" startAt="{pick([1, 2, 3, 5, 0, "x"])}"/>'])


def levels(names, chance=.5):
    out = ""
    for name in names:
        if rnd() < chance:
            out += f"<a:{name}>{bullet()}{look('a:defRPr') if rnd() < .6 else ''}</a:{name}>"
    return out


LEVELS = ["defPPr", "lvl1pPr", "lvl2pPr", "lvl3pPr"]


def math():
    run = lambda: f"<m:r><m:t>{pick(['x', 'y+1', 'α', '2', ' ', 'sin'])}</m:t></m:r>"
    body = pick([run, run, lambda: f"<m:f><m:num>{run()}</m:num><m:den>{run()}</m:den></m:f>",
                 lambda: f"<m:sSup><m:e>{run()}</m:e><m:sup>{run()}</m:sup></m:sSup>",
                 lambda: f"<m:rad><m:deg/><m:e>{run()}</m:e></m:rad>", lambda: ""])()
    return f"<m:oMath>{body}</m:oMath>"


def paragraph(links):
    out = ""
    if rnd() < .6:
        level = maybe(.5, pick([0, 1, 1, 2, 2, 3, 7, "x"] if rnd() < .1 else [0, 1, 1, 2, 3]))
        out += f"<a:pPr{attrs(lvl=level)}>{bullet()}{look('a:defRPr') if rnd() < .2 else ''}</a:pPr>"
    for _ in range(pick([0, 1, 1, 1, 2, 3])):
        kind = rnd()
        if kind < .8:
            out += f"<a:r>{look(links=links) if rnd() < .7 else ''}<a:t>{text()}</a:t></a:r>"
        elif kind < .87:
            out += pick(["<a:br/>", f"<a:br>{look()}</a:br>"])
        elif kind < .94:
            inner = f"<a:t>{text()}</a:t>" if rnd() < .8 else ""
            out += f'<a:fld id="{{1}}" type="slidenum">{look(links=links)}{inner}</a:fld>'
        else:
            out += f"<a14:m>{pick([math(), f'<m:oMathPara>{math()}</m:oMathPara>'])}</a14:m>"
    if rnd() < .2:
        out += look("a:endParaRPr")
    return f"<a:p>{out}</a:p>"


def body(links, tag="p:txBody", few=False):
    style = f"<a:lstStyle>{levels(LEVELS, .4)}</a:lstStyle>" if rnd() < .4 else ""
    count = whole(0, 2) if few else whole(1, 6)
    return f"<{tag}><a:bodyPr/>{style}{''.join(paragraph(links) for _ in range(count))}</{tag}>"


def xfrm(tag="a:xfrm", group=False):
    if rnd() < .15:
        return "" if tag == "a:xfrm" else "<p:xfrm/>"
    x, y, w, h = whole(-10, 80) * 100000, whole(-10, 60) * 100000, whole(1, 90) * 100000, whole(1, 60) * 100000
    if rnd() < .05:
        x = pick(["1in", "2.5cm", "30pt", "10mm", "x"])
    if rnd() < .05:
        w = pick([0, -5, "1in"])
    inner = f'<a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/>'
    if group and rnd() < .8:
        inner += (f'<a:chOff x="{whole(0, 20) * 100000}" y="{whole(0, 20) * 100000}"/>'
                  f'<a:chExt cx="{pick([0, 1, 1, 1]) * whole(5, 90) * 100000}" cy="{whole(5, 60) * 100000}"/>')
    return f"<{tag}>{inner}</{tag}>"


class File:
    def __init__(self):
        self.parts, self.types, self.media = {}, {}, []

    def add(self, name, data, kind, relations=()):
        self.parts[name] = data
        self.types[name] = kind
        if relations:
            folder, file = name.rsplit("/", 1)
            self.parts[f"{folder}/_rels/{file}.rels"] = (
                '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">' + "".join(
                    f'<Relationship Id="{i}" Type="{REL}{t}" Target="{to}"{attrs(TargetMode=mode)}/>'
                    for i, t, to, mode in relations) + "</Relationships>")


def picture():
    out = io.BytesIO()
    kind = pick(["PNG", "PNG", "JPEG", "GIF"])
    mode = pick(["RGB", "L", "RGBA", "P", "1"]) if kind == "PNG" else pick(["RGB", "L"])
    image = Image.new("RGB", (whole(1, 40), whole(1, 40)), (whole(0, 255), whole(0, 255), whole(0, 255)))
    image.convert(mode).save(out, kind)
    return kind.lower(), out.getvalue()


SVG = '<svg xmlns="http://www.w3.org/2000/svg" width="30" height="20"><rect width="{}" height="9" fill="red"/></svg>'
COUNT = 0


class Page:
    """A slide, a layout or a master."""

    def __init__(self, file, upper=(), places=()):
        self.file, self.relations, self.places = file, list(upper), list(places)
        self.links = []
        if rnd() < .7:
            for to in ["https://example.org/a?b=1&amp;c=2", "mailto:a@b.c", "slide2.xml", " ", "javascript:x()", "file:///x"]:
                if rnd() < .6:
                    name = f"rId{len(self.relations) + 1}"
                    self.relations.append((name, "slide" if to.startswith("slide") else "hyperlink", to,
                                           None if to.startswith("slide") else "External"))
                    self.links.append(name)
            self.links.append("rId99")

    def own(self, name="sp", ph=False, extra=""):
        global COUNT
        COUNT += 1
        number = COUNT if rnd() < .97 else pick([2, "x"])
        place = ""
        if ph:
            kind, index = pick(self.places) if self.places and rnd() < .8 else (pick(PLACES), maybe(.5, whole(0, 14)))
            place = f"<p:ph{attrs(type=kind, idx=index)}/>"
        words = maybe(.4, pick(["A picture", " ", "x &amp; y"]))
        tag = {"sp": "nvSpPr", "pic": "nvPicPr", "graphicFrame": "nvGraphicFramePr", "grpSp": "nvGrpSpPr", "cxnSp": "nvCxnSpPr"}[name]
        inner = {"sp": "cNvSpPr", "pic": "cNvPicPr", "graphicFrame": "cNvGraphicFramePr", "grpSp": "cNvGrpSpPr", "cxnSp": "cNvCxnSpPr"}[name]
        return f'<p:{tag}><p:cNvPr id="{number}" name="n"{attrs(descr=words)}/><p:{inner}/><p:nvPr>{place}{extra}</p:nvPr></p:{tag}>'

    def relate(self, kind, to):
        name = f"rId{len(self.relations) + 1}"
        self.relations.append((name, kind, to, None))
        return name

    def text(self, ph=None):
        ph = rnd() < .5 if ph is None else ph
        inside = body(self.links) if rnd() < .95 else ""
        return f"<p:sp>{self.own(ph=ph)}<p:spPr>{xfrm() if not ph or rnd() < .4 else ''}</p:spPr>{inside}</p:sp>"

    def image(self):
        kind, data = picture()
        if rnd() < .05:
            data = data[:whole(0, len(data))]
        name = f"/ppt/media/image{len(self.file.media)}.{kind}"
        self.file.media.append(name)
        self.file.parts[name] = data
        blip = self.relate("image", f"../media/{name.rsplit('/', 1)[1]}")
        inner = ""
        if rnd() < .2:
            vector = name.rsplit(".", 1)[0] + ".svg"
            self.file.parts[vector] = SVG.format(whole(1, 30)) if rnd() < .7 else "<svg"
            inner = f'<a:extLst><a:ext uri="x"><asvg:svgBlip r:embed="{self.relate("image", vector)}"/></a:ext></a:extLst>'
        target = pick([f'r:embed="{blip}"'] * 12 + ['r:embed="rId98"', 'r:link="rId97"', ""])
        film = "<a:videoFile r:link='x'/>" if rnd() < .05 else ""
        shown = "".join([f"<a:blip {target}>{inner}</a:blip>"] if rnd() < .97 else [])
        return (f"<p:pic>{self.own('pic', rnd() < .15, film)}<p:blipFill>{shown}</p:blipFill>"
                f"<p:spPr>{xfrm()}</p:spPr></p:pic>")

    def table(self):
        columns = whole(1, 4)
        rows = ""
        for _ in range(whole(1, 4)):
            cells = ""
            for _ in range(columns):
                inside = body(self.links, "a:txBody", True) if rnd() < .95 else ""
                cells += (f"<a:tc{attrs(rowSpan=maybe(.1, whole(0, 3)), gridSpan=maybe(.15, whole(0, 3)), hMerge=maybe(.1, 1))}>"
                          f"{inside}<a:tcPr/></a:tc>")
            rows += f'<a:tr h="1">{cells}</a:tr>'
        return self.frame(f"<a:tbl><a:tblPr/><a:tblGrid/>{rows}</a:tbl>", "http://schemas.openxmlformats.org/drawingml/2006/table")

    def frame(self, inside, uri):
        return (f"<p:graphicFrame>{self.own('graphicFrame', rnd() < .1)}{xfrm('p:xfrm')}<a:graphic>"
                f'<a:graphicData uri="{uri}">{inside}</a:graphicData></a:graphic></p:graphicFrame>')

    def chart(self):
        name = f"/ppt/charts/chart{len(self.file.parts)}.xml"
        points = lambda kind, values: (f'<c:{kind}Cache><c:ptCount val="{len(values)}"/>' + "".join(
            f'<c:pt idx="{i}"><c:v>{v}</c:v></c:pt>' for i, v in enumerate(values)) + f"</c:{kind}Cache>")
        series = "".join(
            f"<c:ser><c:idx val='{i}'/><c:order val='{i}'/><c:tx><c:strRef><c:f>S!A{i}</c:f>{points('str', [text()])}</c:strRef></c:tx>"
            f"<c:cat><c:strRef><c:f>S!B1</c:f>{points('str', ['a', 'b', 'c'])}</c:strRef></c:cat>"
            f"<c:val><c:numRef><c:f>S!C1</c:f>{points('num', [whole(0, 99) / 4 for _ in range(whole(1, 3))])}</c:numRef></c:val></c:ser>"
            for i in range(whole(1, 3)))
        kind = pick(["barChart", "lineChart", "pieChart"])
        self.file.add(name, f"<c:chartSpace {NS}><c:chart><c:plotArea><c:{kind}>{series}</c:{kind}></c:plotArea></c:chart></c:chartSpace>",
                      "application/vnd.openxmlformats-officedocument.drawingml.chart+xml")
        return self.frame(f'<c:chart r:id="{self.relate("chart", name)}"/>', "http://schemas.openxmlformats.org/drawingml/2006/chart")

    def object(self):
        inside = f'<p:oleObj{attrs(progId=pick(["Equation.3", "Equation.DSMT4", "Excel.Sheet.8", None]), showAsIcon=maybe(.2, pick([0, 1])))}>'
        inside += pick(["<p:embed/>", "<p:link/>"]) + (self.image() if rnd() < .7 else "") + "</p:oleObj>"
        if rnd() < .3:
            inside = f"{math()}{inside}"
        return self.frame(inside, "http://schemas.openxmlformats.org/presentationml/2006/ole")

    def group(self, depth):
        inside = "".join(self.shape(depth + 1) for _ in range(whole(0, 4)))
        return f"<p:grpSp>{self.own('grpSp')}<p:grpSpPr>{xfrm(group=True)}</p:grpSpPr>{inside}</p:grpSp>"

    def shape(self, depth=0):
        kind = rnd()
        if kind < .55:
            return self.text()
        if kind < .68:
            return self.image()
        if kind < .75:
            return self.table()
        if kind < .8:
            return self.chart()
        if kind < .84:
            return self.object()
        if kind < .87:
            return f"<p:cxnSp>{self.own('cxnSp')}<p:spPr>{xfrm()}</p:spPr></p:cxnSp>"
        if kind < .9:
            choice = pick([self.text(), self.text() + self.text(), "<p:contentPart/>", ""])
            other = pick([self.text(), self.image() + self.text(), ""])
            return pick([f'<mc:AlternateContent><mc:Choice Requires="a14">{choice}</mc:Choice><mc:Fallback>{other}</mc:Fallback></mc:AlternateContent>',
                         f"<mc:AlternateContent><mc:Fallback>{other}</mc:Fallback></mc:AlternateContent>"])
        return self.group(depth) if depth < 3 else self.text()

    def root(self, name, shapes, more=""):
        return (f"<p:{name} {NS}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id='1' name=''/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>"
                f"<p:grpSpPr/>{shapes}</p:spTree></p:cSld>{more}</p:{name}>")


def make():
    file = File()
    places = [(kind, i) for i, kind in enumerate(random.sample(PLACES, whole(2, 8)))]
    places = [(kind, i if rnd() < .9 else None) for kind, i in places]
    master = Page(file, places=places)
    styles = "".join(f"<p:{name}>{levels(LEVELS, .7)}</p:{name}>" for name in ["titleStyle", "bodyStyle", "otherStyle"] if rnd() < .9)
    shapes = "".join(master.text(True) for _ in range(whole(1, 4)))
    file.add("/ppt/slideMasters/slideMaster1.xml", master.root("sldMaster", shapes, f"<p:txStyles>{styles}</p:txStyles>" if rnd() < .95 else ""),
             TYPE + "slideMaster+xml", master.relations)
    layout = Page(file, [("rId1", "slideMaster", "../slideMasters/slideMaster1.xml", None)] if rnd() < .97 else [], places)
    shapes = "".join(f"<p:sp><p:nvSpPr><p:cNvPr id='{i + 2}' name='x'/><p:cNvSpPr/><p:nvPr><p:ph{attrs(type=kind, idx=index)}/></p:nvPr></p:nvSpPr>"
                     f"<p:spPr>{xfrm()}</p:spPr>{body([])}</p:sp>" for i, (kind, index) in enumerate(places))
    file.add("/ppt/slideLayouts/slideLayout1.xml", layout.root("sldLayout", shapes), TYPE + "slideLayout+xml", layout.relations)
    slides, relations = "", []
    count = whole(1, 5)
    for i in range(1, count + 1):
        # Files need not be named after their places.
        name = f"slide{count + 1 - i if count % 2 else i}.xml"
        page = Page(file, [("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml", None)] if rnd() < .97 else [], places)
        shapes = "".join(page.shape() for _ in range(whole(0, 8)))
        if rnd() < .3:
            notes = Page(file, places=[("body", 1), ("sldImg", 2), ("sldNum", 3), ("dt", 4), ("ftr", 5)])
            inside = "".join(notes.shape() for _ in range(whole(1, 4)))
            page.relate("notesSlide", f"../notesSlides/notes{i}.xml")
            file.add(f"/ppt/notesSlides/notes{i}.xml", notes.root("notes", inside), TYPE + "notesSlide+xml", notes.relations)
        kind = TYPE + "slide+xml" if rnd() < .98 else "application/xml"
        file.add(f"/ppt/slides/{name}", page.root("sld", shapes), kind, page.relations)
        relations.append((f"rId{i}", "slide", f"slides/{name}", None))
        slides += f'<p:sldId id="{255 + i}" r:id="rId{i}"/>'
    size = pick(['<p:sldSz cx="12192000" cy="6858000"/>', '<p:sldSz cx="9144000" cy="6858000"/>', ""])
    file.add("/ppt/presentation.xml", f"<p:presentation {NS}><p:sldIdLst>{slides}</p:sldIdLst>{size}</p:presentation>",
             TYPE + "presentation.main+xml", relations)
    parts = {"[Content_Types].xml": '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
             + "".join(f'<Default Extension="{e}" ContentType="{t}"/>' for e, t in
                       [("rels", "application/vnd.openxmlformats-package.relationships+xml"), ("xml", "application/xml"), ("png", "image/png"),
                        ("jpeg", "image/jpeg"), ("gif", "image/gif"), ("svg", "image/svg+xml")])
             + "".join(f'<Override PartName="{n}" ContentType="{t}"/>' for n, t in file.types.items()) + "</Types>",
             "_rels/.rels": '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
             f'<Relationship Id="rId1" Type="{REL}officeDocument" Target="ppt/presentation.xml"/></Relationships>'}
    parts |= {name[1:]: data for name, data in file.parts.items()}
    if rnd() < .04:
        parts.pop(pick(list(parts)[2:]))
    if rnd() < .05:
        # The strict form.
        for name, data in parts.items():
            if isinstance(data, str):
                for old in ["presentationml", "drawingml", "officeDocument"]:
                    data = data.replace(f"http://schemas.openxmlformats.org/{old}/2006/", f"http://purl.oclc.org/ooxml/{old}/")
                parts[name] = data
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as package:
        for name, data in parts.items():
            package.writestr(name, data)
    data = out.getvalue()
    media = [name for name in parts if name.startswith("ppt/media/")]
    if media and rnd() < .04:
        # A picture with a wrong checksum.
        at = data.rfind(pick(media).encode()) - 46 + 16
        data = data[:at] + bytes([data[at] ^ 1]) + data[at + 1:]
    return data


if __name__ == "__main__":
    folder = pathlib.Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for i in range(800):
        (folder / f"made-{i:04}.pptx").write_bytes(make())
