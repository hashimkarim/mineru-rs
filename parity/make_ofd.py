"""Writes 1500 random OFD files to a folder, to compare with Python what real
files seldom have: python3 parity/make_ofd.py OUTPUT-DIR"""
import io, math, pathlib, random, sys, zipfile
from xml.sax.saxutils import escape, quoteattr

random.seed(4510)
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib.tables._c_m_a_p import CmapSubtable
from PIL import Image

rnd, pick, whole, real = random.random, random.choice, random.randint, random.uniform

SPACES = ["http://www.ofdspec.org/2016"] * 9 + ["http://www.ofdspec.org"]
WORDS = ["one ", "two", " three ", "Fünf ", "a <b> & c", "  ", "long text goes on here. ", "日本語", "€", "7", "第十二条", "1. ", "、中文", "(x)", "end.", "\u200b", "אב", "٣٤", "¤", "¤¤", "- ", "\\4e2d", "\\00", "ﬁ", "\U0001f600"]
LONG = ["the quick brown fox jumps over the lazy dog ", "一二三四五六七八九十百千万两零", "Lorem ipsum dolor sit amet, consectetur ", "中文段落的文字继续往下写着"]


def number(value):
    return f"{value:.{whole(0, 4)}f}"


def xml(name, attributes=None, *children):
    head = "".join(f" {key}={quoteattr(str(value))}" for key, value in (attributes or {}).items() if value is not None)
    return f"<ofd:{name}{head}>{''.join(children)}</ofd:{name}>" if children else f"<ofd:{name}{head}/>"


def document(name, *children, **attributes):
    head = "".join(f" {key}={quoteattr(value)}" for key, value in attributes.items())
    space = pick(SPACES) if rnd() < .999 else "http://example.org"
    kind = "<!DOCTYPE x>" if rnd() < .0005 else ""
    return f'<?xml version="1.0" encoding="UTF-8"?>{kind}<ofd:{name} xmlns:ofd="{space}"{head}>{"".join(children)}</ofd:{name}>'


def outline(pen, is_compact):
    for _ in range(pick([0, 1, 1, 1, 2, 3])):
        point = lambda: (whole(-300, 1200), whole(-400, 1100))
        if not is_compact and rnd() < .15:
            pen.qCurveTo(*(point() for _ in range(whole(1, 4))), None)
            pen.closePath()
            continue
        pen.moveTo(point())
        for _ in range(whole(0 if rnd() < .1 else 2, 5)):
            way = whole(0, 2)
            if way == 0:
                pen.lineTo(point())
            elif is_compact:
                pen.curveTo(point(), point(), point())
            else:
                pen.qCurveTo(*(point() for _ in range(whole(2, 4))))
        pen.closePath()


def font():
    """A font with random glyphs, and which of them are for characters."""
    is_compact = rnd() < .3
    names = [".notdef"] + [f"g{i}" for i in range(whole(3, 40))]
    build = FontBuilder(pick([1000, 1000, 2048, 256]), isTTF=not is_compact)
    build.setupGlyphOrder(names)
    letters = list("abcdehilnortux 1234中文一二三四五六七八九十第的字段落") + ["\U0001f600", "¤", "é"]
    build.setupCharacterMap({ord(c): pick(names) for c in random.sample(letters, whole(1, len(letters)))})
    glyphs = {}
    for name in names:
        width = whole(0, 1500)
        if is_compact:
            pen = T2CharStringPen(width, None)
        else:
            pen = TTGlyphPen(glyphs)
        if not is_compact and glyphs and rnd() < .2:
            for _ in range(whole(1, 3)):
                scale = pick([(1, 0, 0, 1), (.5, 0, 0, .5), (1.25, 0, 0, -.75), (0, 1, -1, 0), (.7, .3, -.2, 1.1)])
                pen.addComponent(pick(list(glyphs)), (*scale, whole(-300, 300), whole(-300, 300)))
        else:
            outline(pen, is_compact)
        glyphs[name] = pen.getCharString() if is_compact else pen.glyph()
    if is_compact:
        build.setupCFF("Made", {}, glyphs, {})
    else:
        build.setupGlyf(glyphs)
    build.setupHorizontalMetrics({name: (whole(0, 1500), whole(-200, 200)) for name in names})
    build.setupHorizontalHeader()
    build.setupPost(keepGlyphNames=rnd() < .5)
    made = build.font
    if rnd() < .3:
        table = CmapSubtable.newSubtable(pick([0, 6, 12, 13]))
        table.platformID, table.platEncID, table.language = pick([(1, 0), (3, 10), (0, 4)]) + (0,)
        if table.format in (12, 13):
            table.reserved = 0
        first = whole(30, 100)
        table.cmap = {first + i: pick(names[1:]) for i in range(whole(1, 100))}
        if table.format == 0:
            table.cmap = {i: table.cmap.get(i, ".notdef") for i in range(256)}
        made["cmap"].tables.insert(pick([0, 9]), table)
    if rnd() < .1:
        del made["cmap" if rnd() < .5 else "post"]
    if rnd() < .08:
        made.flavor = "woff"
    out = io.BytesIO()
    try:
        made.save(out)
    except Exception:
        return font()
    data = bytearray(out.getvalue())
    if rnd() < .1:
        for _ in range(whole(1, 3)):
            data[whole(0, len(data) - 1)] = whole(0, 255)
    if rnd() < .02:
        data = data[:whole(0, len(data))]
    return bytes(data), len(names)


FONTS = [font() for _ in range(400)]


def picture():
    size = whole(1, 60), whole(1, 40)
    mode = pick(["RGB", "RGB", "L", "RGBA", "LA", "P", "1", "CMYK"])
    image = Image.frombytes("RGBA", size, random.randbytes(size[0] * size[1] * 4))
    image = image.convert(mode) if mode != "CMYK" else image.convert("RGB").convert("CMYK")
    form = pick({"CMYK": ["JPEG", "TIFF"], "RGB": ["JPEG", "PNG", "BMP", "TIFF"], "L": ["JPEG", "PNG", "BMP"], "P": ["PNG", "GIF", "BMP"], "1": ["PNG", "BMP", "TIFF"]}.get(mode, ["PNG", "PNG", "TIFF"]))
    out = io.BytesIO()
    options = {"transparency": whole(0, 255)} if mode == "P" and form != "BMP" and rnd() < .5 else {}
    image.save(out, form, **options)
    data = out.getvalue()
    if rnd() < .04:
        data = pick([b"\x97JB2\r\n\x1a\n" + data, data[:len(data) // 2], b"", b"no picture"])
    return data


def box(x, y, w, h):
    return " ".join(map(number, (x, y, w, h)))


def matrix(wild=.3):
    if rnd() < wild:
        return " ".join(number(real(-2, 2)) for _ in range(6))
    turn = pick([0, 0, 90, 180, 270, whole(0, 359)]) if rnd() < .5 else 0
    scale = pick([1, 1, .5, 2])
    c, s = math.cos(math.radians(turn)) * scale, math.sin(math.radians(turn)) * scale
    return " ".join(f"{value:.6g}" for value in (c, s, -s, c, pick([0, 0, real(-9, 9)]), pick([0, 0, real(-9, 9)])))


def color(name):
    value = pick(["0 0 0", "255 0 0", "128", "0 50 100 20", "255 255 255", "12 200 90", "300 0 0", "1 2", None][:7 if rnd() < .97 else 9])
    inner = [xml("AxialShd", {"StartPoint": "0 0"})] if rnd() < .02 else []
    return xml(name, {"Value": value, "Alpha": pick([None, None, None, 128, 0]), "ColorSpace": 4 if rnd() < .02 else None}, *inner)


def look():
    """Attributes for how something is drawn."""
    choices = {
        "LineWidth": [.353, .1, 1, 2.5, 0, "x"], "Fill": ["true", "false", "1"], "Stroke": ["true", "false", "0"],
        "Alpha": [255, 128, 0, "80.5", 254], "Visible": ["true", "false"], "Cap": ["Butt", "Round", "Square", "Butt", "?"],
        "Join": ["Miter", "Round", "Bevel"], "MiterLimit": [3.528, 1, 8, .5], "DashPattern": ["1 1", "2 .5 1", "0 0", "3"], "DashOffset": [0, 1.5],
        "Rule": ["NonZero", "Even-Odd"], "Weight": [400, 700, 600], "Italic": ["true", "false", "TRUE"],
    }
    rare = {"Alpha", "Visible", "MiterLimit", "DashPattern", "Rule", "Italic", "Weight"}
    return {key: pick(values) for key, values in choices.items() if rnd() < (.05 if key in rare else .15)}


def path_data(w, h, simple=.5):
    x, y = lambda: number(real(0, w)), lambda: number(real(0, h))
    out = []
    for _ in range(whole(1, 3)):
        out.append(f"{pick('MMMS')} {x()} {y()}")
        for _ in range(whole(1, 5)):
            way = "L" if rnd() < simple else pick(["Q", "B", "A", "L", "CM"])
            out.append({
                "Q": f"Q {x()} {y()} {x()} {y()}", "B": f"B {x()} {y()} {x()} {y()} {x()} {y()}",
                "A": f"A {number(real(0, w))} {number(real(0, h))} {whole(0, 360)} {whole(0, 1)} {whole(0, 1)} {x()} {y()}",
            }.get(way, f"{way if way != 'CM' or rnd() < .3 else 'L'} {x()} {y()}"))
        if rnd() < .5:
            out.append("C")
    text = pick([" ", "  ", " , " if rnd() < .3 else " "]).join(out)
    return text if rnd() < .97 else pick([text + " 5", "L 1 1", "", text + " Z", "C " + text])


class Maker:
    def __init__(self):
        self.files, self.id = {}, 100
        self.fonts, self.media, self.styles, self.units = [], [], [], []

    def next(self):
        self.id += 1
        return self.id

    def text(self, x, y, text, size, **more):
        """A line of text whose base is at y."""
        width = size * (len(text) + 1)
        top = real(.85, 1.1) * size
        code = {"X": number(pick([0, 0, 0, .5])), "Y": number(top)}
        step = lambda: number(size * pick([.5, 1, 1, .55]))
        if len(text) > 1:
            code["DeltaX"] = pick([f"g {len(text) - 1} {step()}", " ".join(step() for _ in range(len(text) - 1)), step(), f"{step()} G {len(text)} {step()}"])
        if rnd() < .03:
            code["DeltaY"] = pick(["g 3 1", "0", "0 0 .5", "g x"])
        if rnd() < .02:
            del code[pick(["X", "Y"])]
        parts = [xml("FillColor", {"Value": "0 0 0"})] if rnd() < .3 else []
        if rnd() < .25:
            count = whole(1, len(text) + 1)
            ids = " ".join(str(whole(0, 45)) for _ in range(pick([count, count, 1, 0])))
            parts.append(xml("CGTransform", {"CodePosition": whole(0, 3), "CodeCount": count, "GlyphCount": count}, xml("Glyphs", {}, ids)))
        if rnd() < .05 and len(text) > 3:
            cut = whole(1, len(text) - 1)
            parts.append(xml("TextCode", code, escape(text[:cut])))
            text, code = text[cut:], pick([{}, {"X": number(cut * size)}, {"Y": number(2 * top)}, code])
        parts.append(xml("TextCode", code, escape(text)))
        attributes = {
            "ID": self.next(), "Boundary": box(x, y - top, width if rnd() < .9 else width / 2, size * pick([1.2, 1.2, 1.3, 2])),
            "Font": pick(self.fonts + [999]) if rnd() < .95 else None, "Size": number(size),
        }
        for key, share, values in ("HScale", .04, [.5, 1, 1.5]), ("ReadDirection", .02, [90, 180, 270]), ("CharDirection", .02, [90, 180, 270]), ("CTM", .04, [matrix()]):
            if rnd() < share:
                attributes[key] = pick(values)
        if rnd() < .1:
            attributes |= look()
        if self.styles and rnd() < .1:
            attributes["DrawParam"] = pick(self.styles)
        return xml("TextObject", attributes | more, *parts)

    def paragraph(self, x, y, w, size):
        out = []
        count = whole(1, 6)
        chars = max(3, int(w / size))
        text = pick(LONG)
        words = pick([lambda n: (text * 20)[:n], lambda n: "".join(pick(WORDS) for _ in range(n // 4 + 1))[:n]])
        for i in range(count):
            n = chars if i < count - 1 else whole(1, chars)
            left = x + (2 * size if i == 0 and rnd() < .5 else 0)
            if rnd() < .15 and n > 4:
                cut = whole(1, n - 1)
                gap = pick([0, .5, 1, 1.5, 3]) * size
                out.append(self.text(left, y, words(cut), size))
                out.append(self.text(left + cut * size + gap, y + pick([0, 0, .1 * size]), words(n - cut), size))
            else:
                out.append(self.text(left, y, words(n), size))
            y += size * pick([1.5, 1.5, 1.5, 1.5, 2.2])
        return out, y

    def line(self, x0, y0, x1, y1):
        """A line of a table."""
        if rnd() < .15:
            t = .2
            w, h = max(x1 - x0, t), max(y1 - y0, t)
            return xml("PathObject", {"ID": self.next(), "Boundary": box(x0, y0, w, h), "Fill": "true", "Stroke": "false"}, xml("AbbreviatedData", {}, f"M 0 0 L {w} 0 L {w} {h} L 0 {h} C"))
        w, h = max(x1 - x0, .5), max(y1 - y0, .5)
        data = f"M 0 0 L {x1 - x0:.3f} {y1 - y0:.3f}"
        return xml("PathObject", {"ID": self.next(), "Boundary": f"{x0} {y0} {w} {h}", "LineWidth": pick([.2, .353, .5])}, xml("AbbreviatedData", {}, data))

    def table(self, x, y, w, size):
        columns, rows = whole(1, 4), whole(1, 5)
        xs = [x + w * i / columns for i in range(columns + 1)]
        ys = [y]
        for _ in range(rows):
            ys.append(ys[-1] + size * pick([2, 2, 3.5]))
        out, gone = [], set()
        if rnd() < .4:
            row, column = whole(0, rows - 1), whole(0, columns - 1)
            gone |= {pick([("v", row, column + 1), ("h", row + 1, column)])}
        shift = lambda: real(-.3, .3) if rnd() < .2 else 0
        if rnd() < .3 and not gone:
            out += [self.line(xs[0] + shift(), at + shift(), xs[-1], at + 0) if rnd() > 2 else self.line(xs[0], at, xs[-1], at) for at in ys]
            out += [self.line(at, ys[0], at, ys[-1]) for at in xs]
        else:
            for r in range(rows + 1):
                for c in range(columns):
                    if ("h", r, c) not in gone or r in (0, rows):
                        out.append(self.line(xs[c] + shift(), ys[r], xs[c + 1], ys[r]))
            for r in range(rows):
                for c in range(columns + 1):
                    if ("v", r, c) not in gone or c in (0, columns):
                        out.append(self.line(xs[c], ys[r] + shift(), xs[c], ys[r + 1]))
        if rnd() < .08:
            out.pop(whole(0, len(out) - 1))
        for r in range(rows):
            for c in range(columns):
                if rnd() < .85:
                    n = max(1, int((xs[c + 1] - xs[c]) / size) - 2)
                    out.append(self.text(xs[c] + .5, ys[r] + size * 1.2, "".join(pick(WORDS) for _ in range(3))[:n], size))
                    if rnd() < .15:
                        out.append(self.text(xs[c] + .5, ys[r] + size * 2.4, pick(WORDS), size))
                elif rnd() < .4 and self.media:
                    out.append(self.image(xs[c] + 1, ys[r] + .5, 5, size))
        if rnd() < .2:
            random.shuffle(out)
        return out, ys[-1] + 2 * size

    def image(self, x, y, w, h):
        attributes = {"ID": self.next(), "Boundary": box(x, y, w, h), "CTM": pick([None, f"{w:.3f} 0 0 {h:.3f} 0 0", f"0 {w:.3f} -{h:.3f} 0 0 0", matrix(.1)])}
        attributes["ResouceID" if rnd() < .05 else "ResourceID"] = pick(self.media) if rnd() < .995 else 9999
        if rnd() < .15:
            attributes["Alpha"] = pick([255, 128, 0, "77.7", "x"])
        if rnd() < .01:
            attributes = {key: value for key, value in attributes.items() if not key.startswith("Resou")}
        return xml("ImageObject", attributes)

    def clips(self, w, h):
        area = lambda: xml("Area", {"CTM": pick([None, None, matrix()])}, xml("Path", {"Fill": "true" if rnd() < .97 else None, "Boundary": pick([None, box(0, 0, w, h)]), "Rule": pick([None, None, "Even-Odd"])}, xml("AbbreviatedData", {}, path_data(w, h))))
        return xml("Clips", {}, *(xml("Clip", {}, *(area() for _ in range(whole(1, 2)))) for _ in range(whole(1, 2))))

    def path(self, x, y, w, h):
        parts = [color(name) for name in ("FillColor", "StrokeColor") if rnd() < .4]
        if rnd() < .15:
            parts.append(self.clips(w, h))
        parts.append(xml("AbbreviatedData", {}, path_data(w, h, .4)))
        attributes = {"ID": self.next(), "Boundary": box(x, y, w, h), "CTM": matrix(.1) if rnd() < .2 else None} | look()
        if self.styles and rnd() < .2:
            attributes["DrawParam"] = pick(self.styles)
        return xml("PathObject", attributes, *parts)

    def group(self, inner):
        if rnd() < .5 and self.units:
            return xml("CompositeObject", {"ID": self.next(), "Boundary": pick([None, "10 10 150 200"]), "ResourceID": pick(self.units + [77]), "CTM": pick([None, matrix(.1)])}) + inner
        return xml("PageBlock", {"ID": self.next(), "Boundary": pick([None, None, "0 0 210 297", "5 5 190 150"]), "CTM": pick([None, None, matrix(.1)])} | (look() if rnd() < .2 else {}), inner)

    def page(self, w, h, header, size):
        """The objects on a page."""
        if rnd() < .15:
            return [self.path(real(0, w / 2), real(0, h / 2), real(5, w / 2), real(5, h / 2)) for _ in range(whole(1, 8))]
        out = []
        if rnd() < .7:
            out += [self.text(w / 3, h * pick([.05, .06]), header, size), self.text(w / 2, h * .96, pick(["1", "- 2 -", "iv", "12", header]), size)]
        y = .12 * h
        if rnd() < .3:
            out.append(self.text(w / 4, y, pick(["Title", "标题一"]), size * pick([1.5, 1.9, 2.5])))
            y += 4 * size
        while y < .8 * h:
            way = rnd()
            if way < .5:
                more, y = self.paragraph(.1 * w, y, .8 * w, size)
            elif way < .65:
                left, low = self.paragraph(.1 * w, y, .35 * w, size)
                more, y = self.paragraph(.55 * w, y, .35 * w, size)
                more, y = left + more, max(low, y)
            elif way < .85:
                more, y = self.table(.1 * w, y, .7 * w, size)
            elif way < .93 and self.media:
                more = [self.image(real(.1, .5) * w, y, real(5, 60), real(5, 30))]
                y += 32
            else:
                more = [self.path(.1 * w, y, .5 * w, 10)]
                y += 12
            y += size * pick([1, 2, 3])
            out += more
        if rnd() < .1:
            random.shuffle(out)
        if rnd() < .15:
            cut = whole(0, len(out))
            out = [self.group("".join(out[:cut])), *out[cut:]]
        return out

    def content(self, objects):
        layers = []
        while objects:
            cut = len(objects) if rnd() < .7 else whole(1, len(objects))
            attributes = {"ID": self.next(), "Type": pick([None, "Body", "Body", "Foreground", "Background"])}
            if rnd() < .05:
                attributes |= look() | ({"DrawParam": pick(self.styles)} if self.styles else {})
            comment = "<!-- c -->" if rnd() < .05 else ""
            clips = [self.clips(200, 250)] if rnd() < .02 else []
            layers.append(xml("Layer", attributes, *clips, comment, *objects[:cut]))
            objects = objects[cut:]
        return xml("Content", {}, *layers)

    def resources(self, folder):
        fonts, media, styles, units = [], [], [], []
        for _ in range(whole(1, 3)):
            identity = self.next()
            self.fonts.append(identity)
            name = f"font_{identity}.ttf"
            if rnd() < .7:
                self.files[f"{folder}/Res/{name}"] = pick(FONTS)[0]
            attributes = {"ID": identity, "FontName": "Made", "Bold": pick([None, None, "true", "false"]), "Italic": pick([None, None, None, "true"])}
            fonts.append(xml("Font", attributes, *([xml("FontFile", {}, pick([name, name, f"/{folder}/Res/{name}"]))] if rnd() < .9 else [])))
        for _ in range(pick([0, 1, 2, 3])):
            identity = self.next()
            self.media.append(identity)
            name = f"image {identity}.png"
            if rnd() < .995:
                self.files[f"{folder}/Res/{name}"] = picture()
            media.append(xml("MultiMedia", {"ID": identity, "Type": "Image"}, xml("MediaFile", {}, pick([name, name.replace(" ", "%20")]))))
        for _ in range(pick([0, 1, 2])):
            identity = self.next()
            relative = pick(self.styles + [None, None]) if rnd() < .99 else identity
            styles.append(xml("DrawParam", {"ID": identity, "Relative": relative} | look(), *(color(name) for name in ("FillColor", "StrokeColor") if rnd() < .3)))
            self.styles.append(identity)
        if rnd() < .3:
            identity = self.next()
            objects = [self.path(5, 5, 60, 40) for _ in range(whole(0, 2))] + [self.text(10, 20, pick(LONG)[:20], 4)] * whole(0, 1)
            if self.media and rnd() < .5:
                objects.append(self.image(1, 1, 30, 20))
            units.append(xml("CompositeGraphicUnit", {"ID": identity, "Width": 100, "Height": 100}, xml("Content", {}, *objects)))
            self.units.append(identity)
        return document("Res", xml("Fonts", {}, *fonts), xml("DrawParams", {}, *styles), xml("MultiMedias", {}, *media), xml("CompositeGraphicUnits", {}, *units), BaseLoc=pick(["Res", "Res", "/" + folder + "/Res", "./Res/"]))

    def area(self, name, w, h):
        inner = [xml("PhysicalBox", {}, f"{pick([0, 0, 0, 5])} 0 {w} {h}")]
        if rnd() < .3:
            inner.append(xml("ContentBox", {}, f"{w * .08:.2f} {h * .1:.2f} {w * .84:.2f} {h * .8:.2f}"))
        return xml(name, {}, *inner)

    def build(self):
        w, h = pick([(210, 297), (210, 297), (210, 140), (297, 210), (100, 100)])
        bodies = []
        for number in range(pick([1, 1, 1, 1, 1, 2])):
            folder = f"Doc_{number}"
            self.fonts, self.media, self.styles, self.units = [], [], [], []
            self.files[f"{folder}/PublicRes.xml"] = self.resources(folder)
            common = [xml("MaxUnitID", {}, "9999"), self.area("PageArea", w, h), xml("PublicRes", {}, "PublicRes.xml")]
            if rnd() < .3:
                self.files[f"{folder}/DocumentRes.xml"] = self.resources(folder)
                common.append(xml("DocumentRes", {}, f"/{folder}/DocumentRes.xml"))
            size = pick([3, 3.5, 4, 5])
            templates = []
            for i in range(pick([0, 0, 0, 1, 2])):
                identity = self.next()
                templates.append(identity)
                objects = [self.text(20, h * .04, "Template 3", size)] + ([self.path(5, 5, w - 10, 20)] if rnd() < .3 else [])
                self.files[f"{folder}/Tpls/{i}.xml"] = document("Page", self.content(objects))
                common.append(xml("TemplatePage", {"ID": identity, "BaseLoc": f"Tpls/{i}.xml"}))
            pages = []
            for i in range(pick([1, 1, 2, 3, 4])):
                parts = [self.area("Area", w, h)] if rnd() < .4 else []
                parts += [xml("Template", {"TemplateID": pick([identity, identity, 5]), "ZOrder": pick([None, "Background", "Foreground"])}) for identity in templates if rnd() < .8]
                if rnd() < .1:
                    self.files[f"{folder}/Pages/PageRes{i}.xml"] = self.resources(folder)
                    parts.append(xml("PageRes", {}, f"PageRes{i}.xml"))
                parts.append(self.content(self.page(w, h, "Header 12", size)))
                self.files[f"{folder}/Pages/{i}.xml"] = document("Page", *parts)
                pages.append(xml("Page", {"ID": self.next(), "BaseLoc": f"Pages/{i}.xml" if rnd() < .998 else "gone.xml"}))
            self.files[f"{folder}/Document.xml"] = document("Document", xml("CommonData", {}, *common), xml("Pages", {}, *pages))
            fields = {"DocID": "44cb", "Title": pick(["T 1", "中文", " "]), "Author": "A; B", "Subject": "s", "Abstract": "x\ny", "Creator": "Maker", "CreatorVersion": "1.0", "CreationDate": pick(["2020-01-02", "2020-01-02T03:04:05", "x"]), "ModDate": "2021-02-30"}
            info = [xml(name, {}, escape(value)) for name, value in fields.items() if rnd() < .5]
            if rnd() < .3:
                info.append(xml("Keywords", {}, *(pick([[xml("Keyword", {}, word) for word in ("a", "b", "a")], ["plain words"]]))))
            bodies.append(xml("DocBody", {}, xml("DocInfo", {}, *info), xml("DocRoot", {}, f"{folder}/Document.xml")))
        self.files["OFD.xml"] = document("OFD", *bodies, Version=pick(["1.0", "1.0", "1.1", "1.5"]) if rnd() < .998 else "2", DocType=pick(["OFD", "OFD", "OFD-A"]))
        out = io.BytesIO()
        with zipfile.ZipFile(out, "w") as package:
            for name, data in self.files.items():
                package.writestr(name, data, zipfile.ZIP_DEFLATED if rnd() < .9 else zipfile.ZIP_STORED)
        return out.getvalue()


target = pathlib.Path(sys.argv[1])
target.mkdir(parents=True, exist_ok=True)
for number_of in range(1500):
    (target / f"{number_of:04}.ofd").write_bytes(Maker().build())
