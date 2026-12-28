"""Makes random OpenDocument files for the corpus `made-odf`, with what real
files rarely have. make_odf.py OUTPUT-DIR"""
import base64, io, pathlib, random, sys, zipfile
from xml.sax.saxutils import escape, quoteattr

from PIL import Image

random.seed(11)
pick, rnd, whole = random.choice, random.random, random.randint
OASIS = "urn:oasis:names:tc:opendocument:xmlns:"
NS = {"chart": OASIS + "chart:1.0", "dc": "http://purl.org/dc/elements/1.1/", "draw": OASIS + "drawing:1.0",
      "fo": OASIS + "xsl-fo-compatible:1.0", "math": "http://www.w3.org/1998/Math/MathML", "meta": OASIS + "meta:1.0",
      "office": OASIS + "office:1.0", "presentation": OASIS + "presentation:1.0", "style": OASIS + "style:1.0",
      "svg": OASIS + "svg-compatible:1.0", "table": OASIS + "table:1.0", "text": OASIS + "text:1.0",
      "xlink": "http://www.w3.org/1999/xlink"}
XMLNS = " ".join(f'xmlns:{prefix}="{uri}"' for prefix, uri in NS.items())
WORDS = ["alpha", "beta ", " gamma", "a < b & c", "*star*", "$5", "  two  spaces ", "\n", "中文", "é\xa0è", "1.", "- x", "https://x.org",
         "&amp;", "<b>", "|", "\t", "", "Long text with several words in it.", "x_1", "`code`", "#", "0"]
STYLES = ["", "T1", "T2", "T3", "T4", "Loop1", "Loop2", "Missing"]
PARAGRAPHS = ["", "P1", "P2", "Title", "My_20_Title", "First", "Second", "Child", "Loop1", "Missing"]
LISTS = ["", "Bullets", "Numbers", "Empty", "Mixed", "Missing"]
LENGTHS = ["1cm", "2.5cm", "30mm", "1in", "72pt", "10pc", "100px", "5", "-1cm", "", "wide", " 3cm ", ".5in", "1.cm", "0cm"]


def attrs(**values):
    return "".join(f" {name.replace('__', ':').replace('_', '-')}={quoteattr(str(value))}"
                   for name, value in values.items() if value is not None)


def maybe(value, chance=.5):
    return value if rnd() < chance else None


def word():
    return "".join(pick(WORDS) for _ in range(whole(1, 3)))


def picture():
    size = whole(1, 20), whole(1, 20)
    kind = pick(["png", "png", "jpeg", "gif", "bmp", "svg", "svg", "svm", "bad", "empty", "wmf"])
    if kind == "svg":
        data = f'<svg xmlns="http://www.w3.org/2000/svg" width="{size[0]}" height="{size[1]}"><rect width="5" height="5" fill="red"/></svg>'
        return kind, pick([data.encode(), data.encode(), data.encode()[:40], b""])
    if kind in ("svm", "bad", "empty", "wmf"):
        return pick([kind, "png"]), {"svm": b"VCLMTF" + bytes(20), "bad": b"no picture", "empty": b"", "wmf": b"\x01\0\x09\0" + bytes(30)}[kind]
    out = io.BytesIO()
    mode = pick(["RGB", "L", "RGBA", "P"]) if kind in ("png", "gif") else "RGB"
    Image.new("RGBA", size, (whole(0, 255), whole(0, 255), whole(0, 255), whole(0, 255))).convert(mode).save(out, kind)
    data = out.getvalue()
    return kind, data[:whole(8, len(data))] if rnd() < .05 else data


class Document:
    def __init__(self, suffix):
        self.suffix, self.files, self.types, self.depth, self.ids, self.names = suffix, {}, {}, 0, 0, []

    def math(self):
        body = pick(["<math:mi>x</math:mi>", "<math:mfrac><math:mn>1</math:mn><math:mi>α</math:mi></math:mfrac>", "",
                     "<math:msup><math:mi>e</math:mi><math:mrow><math:mo>-</math:mo><math:mi>t</math:mi></math:mrow></math:msup>",
                     "<math:semantics><math:mrow><math:mi>a</math:mi><math:mo>≤</math:mo><math:mi>b</math:mi></math:mrow></math:semantics>",
                     "<math:mrow><math:mo>(</math:mo><math:mi>&lt;</math:mi><math:mo>)</math:mo></math:mrow>"])
        return f"<math:math>{body}</math:math>"

    def link(self):
        return pick(["https://x.org/a?b=1&c", "http:/bad", "mailto:a@b.org", "#place1", "#place2", "#lost", "../up/x.odt", "ftp://x.org/f",
                     "javascript:alert(1)", "", "/root", "x.html#a", "tel:+1", " https://y.org ", "file:///c/x"])

    def inline(self, count=None):
        out = ""
        self.depth += 1
        for _ in range(count if count is not None else whole(0, 5)):
            r = rnd()
            if r < .4 or self.depth > 5:
                out += escape(word())
            elif r < .55:
                out += f"<text:span{attrs(text__style_name=pick(STYLES) or None)}>{self.inline(whole(0, 3))}</text:span>"
            elif r < .63:
                out += f"<text:a{attrs(xlink__href=self.link())}>{self.inline(whole(0, 2))}</text:a>"
            elif r < .68:
                out += f"<text:s{attrs(text__c=maybe(pick([1, 2, 7, 0, 'x', '+3', '', ' 4 ', -2])))}/>"
            elif r < .72:
                out += pick(["<text:tab/>", "<text:line-break/>", "<text:line-break/>", "<text:soft-page-break/>", "<!-- remark -->", "<?x y?>"])
            elif r < .76:
                name = pick(["place1", "place2", "place3", ""])
                out += pick([f'<text:bookmark text:name="{name}"/>', f'<text:bookmark-start text:name="{name}"/>x<text:bookmark-end text:name="{name}"/>'])
            elif r < .81:
                citation = pick([f"<text:note-citation>{pick(['1', 'i', ' * ', ''])}</text:note-citation>", ""])
                body = pick([f"<text:note-body>{self.blocks(whole(0, 2))}</text:note-body>"] * 4 + [""])
                out += f"<text:note>{citation}{body}</text:note>"
            elif r < .84:
                out += f"<office:annotation><dc:creator>me</dc:creator>{self.blocks(whole(0, 2))}</office:annotation><office:annotation-end/>"
            elif r < .92:
                out += self.frame()
            elif r < .95:
                out += self.math()
            else:
                tag = pick(["meta", "ruby", "date", "page-number"])
                out += f"<text:{tag}>{self.inline(1)}</text:{tag}>"
        self.depth -= 1
        return out

    def image(self):
        if rnd() < .1:
            data = base64.b64encode(picture()[1]).decode()
            data = pick([data, data[:10] + "\n " + data[10:], data[:-1], data + "=", "§§", " "])
            return f"<draw:image><office:binary-data>{data}</office:binary-data></draw:image>"
        kind, data = picture()
        name = f"Pictures/{len(self.files)}.{kind}"
        self.files[name] = data
        if rnd() < .7:
            self.types[name] = {"svg": "image/svg+xml", "svm": 'application/x-openoffice-gdimetafile;windows_formatname="GDIMetaFile"'}.get(kind, f"image/{kind}")
        href = pick([name] * 8 + ["./" + name, "Pictures/lost.png", "../" + name, "https://x.org/a.png", "", "Pictures%2F" + name[9:], name + "#x"])
        return f"<draw:image{attrs(xlink__href=href)}/>"

    def object(self):
        r = rnd()
        if r < .3:
            return f"<draw:object>{self.math()}</draw:object>"
        name = f"Object {len(self.files)}"
        if r < .5:
            data = pick([f'<math xmlns="{NS["math"]}"><mi>y</mi></math>', f'<math xmlns="{NS["math"]}"/>', "<broken", "<other/>"])
            self.files[name + "/content.xml"] = data.encode()
        else:
            rows, columns = whole(1, 5), whole(1, 4)
            area = lambda: f"local-table.$A$1:.${'ABCDEF'[whole(0, 5)]}${whole(1, 6)}"
            series = "".join(f"<chart:series{attrs(chart__values_cell_range_address=maybe(pick([area(), area(), 'x', 'Sheet1.$B$2'])), chart__label_cell_address=maybe(area(), .3))}/>"
                             for _ in range(whole(0, 3)))
            tables = "".join(self.table(rows, columns, True) for _ in range(pick([1, 1, 1, 0, 2])))
            chart = f"<chart:chart{attrs(table__cell_range_address=maybe(area(), .2))}><chart:plot-area>{series}</chart:plot-area>{tables}</chart:chart>"
            self.files[name + "/content.xml"] = f"<office:document-content {XMLNS}><office:body><office:chart>{chart}</office:chart></office:body></office:document-content>".encode()
        href = pick(["./" + name, "./" + name, name, name + "/", name + "/content.xml", "./Lost", ""])
        return f"<draw:object{attrs(xlink__href=href)}/>"

    def frame(self, **more):
        self.depth += 2
        r = rnd()
        if r < .45 or self.depth > 7:
            inner = self.image()
        elif r < .65:
            inner = self.object() + (self.image() if rnd() < .6 else "")
        elif r < .85:
            inner = f"<draw:text-box>{self.blocks(whole(0, 3))}</draw:text-box>"
        elif r < .95:
            inner = self.table(whole(1, 3), whole(1, 3)) + (self.image() if rnd() < .3 else "")
        else:
            inner = ""
        if rnd() < .3:
            inner += f"<svg:title>{escape(word())}</svg:title>"
        if rnd() < .2:
            inner += f"<svg:desc>{escape(word())}</svg:desc>"
        self.depth -= 2
        size = attrs(svg__width=maybe(pick(LENGTHS), .8), svg__height=maybe(pick(LENGTHS), .8), svg__x=maybe(pick(LENGTHS), .8),
                     svg__y=maybe(pick(LENGTHS), .8), **more)
        return f"<draw:frame{size}>{inner}</draw:frame>"

    def paragraph(self):
        if rnd() < .2:
            level = maybe(pick([1, 2, 3, 6, 10, 0, -1, "x"]), .8)
            return f"<text:h{attrs(text__style_name=maybe(pick(PARAGRAPHS) or None), text__outline_level=level)}>{self.inline()}</text:h>"
        return f"<text:p{attrs(text__style_name=maybe(pick(PARAGRAPHS) or None))}>{self.inline()}</text:p>"

    def list(self):
        self.depth += 1
        items = ""
        for _ in range(whole(0, 4)):
            tag = "list-header" if rnd() < .1 else "list-item"
            inner = "".join(self.list() if rnd() < .25 and self.depth < 5 else self.block() if rnd() < .15 and self.depth < 5 else self.paragraph()
                            for _ in range(pick([0, 1, 1, 1, 2, 3])))
            items += f"<text:{tag}{attrs(text__start_value=maybe(pick([1, 3, 0, -4, 'x']), .1))}>{inner}</text:{tag}>"
            if rnd() < .05:
                items += "<!-- between -->"
        self.ids += 1
        name = f"list{self.ids}"
        before = maybe(pick(self.names), .3) if self.names else None
        more = attrs(text__style_name=maybe(pick(LISTS) or None, .7), xml__id=maybe(name, .6), text__continue_list=before,
                     text__continue_numbering=maybe(pick(["true", "false"]), .2))
        self.names.append(name)
        self.depth -= 1
        return f"<text:list{more}>{items}</text:list>"

    def cell(self, plain):
        spans = {}
        if rnd() < .1:
            spans = dict(table__number_columns_spanned=whole(1, 3), table__number_rows_spanned=whole(1, 3))
        kind = pick(["float", "percentage", "currency", "date", "time", "boolean", "string", "void", None, None])
        value = pick(["1", "0.5", "1234567", "1e-7", "x", "", "-0", "100000", "0.1234567891", " 2 ", "inf"])
        values = attrs(office__value_type=kind, office__value=maybe(value, .9), office__currency=maybe(pick(["EUR", "$", ""])), office__date_value=maybe("2020-01-02"),
                       office__time_value=maybe("PT1H"), office__boolean_value=maybe(pick(["true", "false", "TRUE", "x"])), office__string_value=maybe(word()),
                       table__number_columns_repeated=maybe(pick([1, 2, 3, 0, "x", "+2"]), .15), **spans)
        r = rnd()
        if r < .25:
            inner = ""
        elif r < .7 or plain or self.depth > 4:
            inner = f"<text:p>{escape(word())}</text:p>" * pick([1, 1, 1, 2])
        else:
            inner = "".join(pick([self.paragraph, self.paragraph, self.list, self.frame, lambda: self.table(2, 2)])() for _ in range(whole(1, 2)))
        return f"<table:table-cell{values}>{inner}</table:table-cell>"

    def table(self, rows=None, columns=None, plain=False, more="", inner=""):
        self.depth += 2
        rows, columns = rows or whole(1, 6), columns or whole(1, 5)
        out = []
        for _ in range(rows):
            cells = "".join("<table:covered-table-cell/>" if rnd() < .07 else self.cell(plain) if rnd() < .9
                            else f'<table:table-cell table:number-columns-repeated="{whole(1, 5)}"/>' for _ in range(columns))
            out.append(f"<table:table-row{attrs(table__number_rows_repeated=maybe(pick([1, 2, 3, 0]), .1))}>{cells}</table:table-row>")
            if rnd() < .1:
                out.append(f'<table:table-row table:number-rows-repeated="{pick([1, 2, 5, 1000])}"><table:table-cell table:number-columns-repeated="{pick([1, 9, 1000])}"/></table:table-row>')
        head = whole(0, len(out)) if rnd() < .3 else 0
        body = "".join(out[head:])
        if head:
            body = f"<table:table-header-rows>{''.join(out[:head])}</table:table-header-rows>{body}"
        if rnd() < .2:
            body = f"<table:table-{pick(['rows', 'row-group'])}>{body}</table:table-?>"
            body = body.replace("table-?", "table-rows" if body.startswith("<table:table-rows") else "table-row-group")
        self.depth -= 2
        return f"<table:table{more}>{inner}<table:table-column/>{body}</table:table>"

    def block(self):
        r = rnd()
        self.depth += 1
        if r < .45 or self.depth > 5:
            out = self.paragraph()
        elif r < .65:
            out = self.list()
        elif r < .77:
            out = self.table()
        elif r < .84:
            out = f"<text:section>{self.blocks(whole(0, 3))}</text:section>"
        elif r < .9:
            tag = pick(["table-of-content", "alphabetical-index", "bibliography", "illustration-index", "table-index"])
            out = f"<text:{tag}><text:index-body><text:index-title>{self.paragraph()}</text:index-title>{self.blocks(whole(0, 3))}</text:index-body></text:{tag}>"
        elif r < .95:
            out = pick([self.frame(), f"<draw:g>{self.frame()}{self.frame()}</draw:g>", f"<draw:custom-shape>{self.paragraph()}</draw:custom-shape>"])
        else:
            out = pick([f"<office:annotation>{self.paragraph()}</office:annotation>", "<text:sequence-decls/>", "<text:unknown><text:p>lost</text:p></text:unknown>"])
        self.depth -= 1
        return out

    def blocks(self, count):
        return "".join(self.block() for _ in range(count))

    def shape(self):
        kind = pick(["title", "subtitle", "outline", "page-number", "footer", "header", "date-time", None, None, None])
        if rnd() < .7:
            return self.frame(presentation__class=kind)
        place = attrs(svg__x=maybe(pick(LENGTHS)), svg__y=maybe(pick(LENGTHS)), presentation__class=kind)
        if rnd() < .3:
            return f"<draw:g{place}>{self.shape()}{self.shape()}</draw:g>"
        tag = pick(["custom-shape", "rect", "ellipse", "caption", "line"])
        return f"<draw:{tag}{place}>{self.blocks(whole(0, 2))}</draw:{tag}>"

    def body(self):
        if self.suffix == "odt":
            return f"<office:text>{self.blocks(whole(0, 9))}</office:text>"
        if self.suffix == "odp":
            pages = ""
            for _ in range(whole(0, 5)):
                notes = f"<presentation:notes>{self.frame()}{self.frame()}</presentation:notes>" if rnd() < .4 else ""
                hides = attrs(draw__style_name=maybe(pick(["Shown", "Hidden", "HiddenToo", "Missing"])), presentation__visibility=maybe(pick(["hidden", "visible", "HIDDEN"]), .1))
                pages += f"<draw:page{hides}>{''.join(self.shape() for _ in range(whole(0, 5)))}{notes}</draw:page>"
            return f"<office:presentation>{pages}<presentation:settings/></office:presentation>"
        sheets = ""
        for i in range(whole(0, 4)):
            more = attrs(table__name=maybe(pick([f"Sheet{i}", "a & b", ""]), .9), table__style_name=maybe(pick(["Shown", "Hidden", "HiddenToo"]), .3), table__display=maybe(pick(["true", "false"]), .1))
            shapes = f"<table:shapes>{''.join(self.frame() for _ in range(whole(0, 3)))}</table:shapes>" if rnd() < .3 else ""
            sheets += self.table(whole(1, 12), whole(1, 8), rnd() < .3, more, shapes)
        return f"<office:spreadsheet>{sheets}</office:spreadsheet>"

    def styles(self):
        properties = lambda: "<style:text-properties" + attrs(
            fo__font_weight=maybe(pick(["bold", "normal", "700", "400", " Bold ", "600", "1001", "x"])), fo__font_style=maybe(pick(["italic", "normal", "oblique"])),
            style__text_underline_style=maybe(pick(["solid", "none"]), .3), style__text_line_through_style=maybe(pick(["solid", "none"]), .3),
            style__text_position=maybe(pick(["super 58%", "sub 58%", "33% 58%", "-20% 58%", "0% 100%", "0%", "x", " Super"]), .3)) + "/>"
        out = "".join(f'<style:default-style style:family="{family}">{properties()}</style:default-style>' for family in ("text", "paragraph") if rnd() < .3)
        for name, parent in [("T1", None), ("T2", "T1"), ("T3", "T2"), ("T4", "Missing"), ("Loop1", "Loop2"), ("Loop2", "Loop1")]:
            out += f"<style:style{attrs(style__name=name, style__family='text', style__parent_style_name=parent)}>{properties()}</style:style>"
        for name, parent, master, title in [("P1", None, None, None), ("P2", "P1", None, None), ("Title", None, None, None), ("My_20_Title", None, None, "My Title"), ("Child", pick(["Title", "First"]), None, pick([None, "标题"])),
                                            ("First", None, "M1", None), ("Second", "P1", pick(["M2", "M3", ""]), None), ("Loop1", "Loop1", None, None)]:
            more = attrs(style__name=name, style__family="paragraph", style__parent_style_name=parent, style__master_page_name=master, style__display_name=title)
            out += f"<style:style{more}>{properties() if rnd() < .4 else ''}</style:style>"
        for family, part, attribute, off in [("table", "table-properties", "table:display", "false"), ("drawing-page", "drawing-page-properties", "presentation:visibility", "hidden")]:
            out += f'<style:style style:name="Shown" style:family="{family}"><style:{part}/></style:style>'
            out += f'<style:style style:name="Hidden" style:family="{family}"><style:{part} {attribute}="{off}"/></style:style>'
            out += f'<style:style style:name="HiddenToo" style:family="{family}" style:parent-style-name="Hidden"/>'
        bullet = lambda level: f'<text:list-level-style-bullet text:level="{level}" text:bullet-char="•"/>'
        number = lambda level: f"<text:list-level-style-number{attrs(text__level=level, style__num_format=pick(['1', 'a', '', None]), text__start_value=maybe(pick([1, 3, 0, 'x']), .3))}/>"
        out += f'<text:list-style style:name="Bullets">{bullet(1)}{bullet(2)}</text:list-style>'
        out += f'<text:list-style style:name="Numbers">{number(1)}{number(2)}{number(3)}</text:list-style>'
        out += f'<text:list-style style:name="Mixed">{number(1)}{bullet(2)}{number(3)}</text:list-style><text:list-style style:name="Empty"/>'
        return out

    def masters(self):
        out = ""
        for name in pick([["M1", "M2"], ["M2", "M1", "M2"], ["M3"], []]):
            parts = "".join(f"<style:{tag}>{self.blocks(whole(1, 2))}</style:{tag}>" for tag in ("header", "header-left", "footer", "footer-left") if rnd() < .4)
            out += f'<style:master-page style:name="{name}">{parts}</style:master-page>'
        return f"<office:master-styles>{out}</office:master-styles>"

    def meta(self):
        values = [("dc:title", " A title "), ("dc:creator", "Someone"), ("dc:creator", "Other"), ("meta:initial-creator", "First"), ("dc:subject", ""), ("dc:description", "About\nit"),
                  ("meta:keyword", "one"), ("meta:keyword", "two"), ("meta:keyword", "one"), ("dc:language", "en-GB"), ("dc:identifier", "id"), ("dc:publisher", "P"), ("dc:title", "Second"),
                  ("meta:creation-date", pick(["2020-01-02T03:04:05", "2020", "x", "2020-01-02T03:04:05.123456789Z"])), ("dc:date", "2021-05-06T07:08:09"), ("meta:generator", "LibreOffice/7")]
        out = "".join(f"<{name}>{escape(value)}</{name}>" for name, value in values if rnd() < .6)
        out += f"<meta:document-statistic{attrs(meta__page_count=maybe(pick([1, 12, 0, 20000, 'x', -1])))}/>"
        return f"<office:document-meta {XMLNS}><office:meta>{out}</office:meta></office:document-meta>"

    def write(self, path):
        kinds = {"odt": "text", "ods": "spreadsheet", "odp": "presentation"}
        kind = "application/vnd.oasis.opendocument." + kinds[self.suffix]
        automatic = self.styles()
        body = self.body()
        content = f"<office:document-content {XMLNS}><office:automatic-styles>{automatic}</office:automatic-styles><office:body>{body}</office:body></office:document-content>"
        styles = f"<office:document-styles {XMLNS}><office:styles>{self.styles()}</office:styles>{self.masters()}</office:document-styles>"
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as out:
            out.writestr("mimetype", kind, zipfile.ZIP_STORED)
            out.writestr("content.xml", content)
            if rnd() < .95:
                out.writestr("styles.xml", styles)
            if rnd() < .9:
                out.writestr("meta.xml", self.meta() if rnd() < .95 else "<broken")
            for name, data in self.files.items():
                out.writestr(name, data)
            entries = "".join(f'<m:file-entry m:full-path="{name}" m:media-type="{escape(value, {chr(34): "&quot;"})}"/>' for name, value in [("/", kind), *self.types.items()])
            if rnd() < .9:
                out.writestr("META-INF/manifest.xml", f'<m:manifest xmlns:m="{OASIS}manifest:1.0">{entries}</m:manifest>')


folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
for i in range(900):
    suffix = ("odt", "ods", "odp")[i % 3]
    Document(suffix).write(folder / f"{i:03}.{suffix}")
