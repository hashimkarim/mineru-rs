"""Writes 1500 random DOC files to a folder, to compare with Python what real
files seldom have: python3 parity/make_doc.py OUTPUT-DIR"""
import io, pathlib, random, struct, sys

from PIL import Image

random.seed(4508)
import art, charts
from compound import compound

rnd, pick, whole = random.random, random.choice, random.randint
pack = struct.pack

WORDS = ["one ", "two", " three ", "Fünf ", "a <b> & c", "  ", "tab\there", "long text goes on here. ", "\U0001f600", "日本語", "€", "7", "x\x0by", "co\x1eop", "so\x1fft", "\x07"[:0], "\x02", "\xa0", "\\frac", "$5", "*star* _x_", "# no", "1. "]
STYLES = [(0, "Normal"), (1, "heading 1"), (2, "heading 2"), (9, "heading 9"), (4094, "Heading  3"), (4094, "标题 2"), (4094, "Title"), (15, "Name"), (4094, "标题"), (19, "toc 1"), (20, "toc 2"), (4094, "TOC 4"), (4094, "目录 3"),
          (4094, "HTML Code"), (4094, "Preformatted Text"), (4094, "Body"), (4094, " Heading 12 "), (10, "x")]
FONTS = [("Symbol", 2), ("Wingdings", 2), ("Arial", 0), ("Webdings", 2), ("Symbol", 0), ("Wingdings 2", 2), ("日本", 128), ("", 2)]
LINKS = ["https://example.org/a?b=1&c=2", "javascript:x", "mailto:a@b.org", "../file.doc", "/root", "", "a b.htm", "http://["]


def prm(code, *values):
    """A change; its code says how long the value is."""
    size = {0: 1, 1: 1, 2: 2, 3: 4, 4: 2, 5: 2, 7: 3}.get(code >> 13)
    if size is None:
        data = b"".join(values)
        return pack("<HB", code, len(data)) + data
    return pack("<H", code) + (values[0] & (1 << size * 8) - 1).to_bytes(size, "little")


def plc(places, items=()):
    return b"".join(pack("<I", place) for place in places) + b"".join(items)


def toggle():
    return pick([0, 1, 1, 1, 1, 128, 129, 129, 7])


def look():
    """Changes to the look of characters."""
    if rnd() < .5:
        return b""
    out = b""
    for _ in range(pick([1, 1, 2, 3])):
        code = pick([0x835, 0x835, 0x836, 0x836, 0x837, 0x2A3E, 0x2A48, 0x2A48, 0x2A53, 0x2A54, 0x83C, 0x800, 0x802, 0x4A30, 0x4A43, 0xCA47, 0x6870])
        rare = code in (0x83C, 0x800, 0x802)
        if rare and rnd() < .6:
            continue
        value = {0x2A3E: whole(0, 6), 0x2A48: whole(0, 3), 0x4A30: whole(0, 21), 0x4A43: 24, 0x6870: 255}.get(code, toggle())
        out += prm(code, b"\0\0") if code == 0xCA47 else prm(code, value)
    return out


class Text:
    """Characters with their changes, and paragraphs with theirs."""

    def __init__(self, doc):
        self.doc, self.units, self.ends = doc, [], []

    def add(self, text, changes=b""):
        data = text.encode("utf-16le")
        self.units += [(data[i:i + 2], changes) for i in range(0, len(data), 2)]

    def end(self, mark, style, changes=b"", look=b""):
        self.add(mark, look)
        self.ends.append((len(self.units), pack("<H", style) + changes))

    def words(self, count):
        for _ in range(count):
            self.add(pick(WORDS), look())

    def special(self, code, changes):
        self.add(code, changes + prm(0x855, 1) if rnd() < .97 else changes)

    def picture(self):
        self.special("\1", prm(0x6A03, self.doc.picture()))

    def field(self, depth=0):
        kind = pick(["link", "link", "link", "seq", "page", "chart", "chart", "equation", "equation", "form", "symbol"])
        self.special("\x13", b"")
        place = None
        link = pick(LINKS)
        if kind == "link":
            text = pick([f' HYPERLINK "{link}" ', f" hyperlink {link} ", f' HYPERLINK \\l "place" ', f' HYPERLINK "{link}" \\l "a \\"b\\"" \\o "tip"', f' HYPERLINK "{link}" \\n \\t "_blank"', " HYPERLINK ", ' HYPERLINK \\l \\o "x" y', f' "HYPERLINK" "{link}"'])
            cut = whole(0, len(text))
            self.add(text[:cut])
            self.add(text[cut:], prm(0x83C, 1) if rnd() < .3 else b"")
        elif kind == "seq":
            self.add(pick([" SEQ Figure \\* ARABIC ", " seq Table"]))
        elif kind == "chart":
            place = pick(self.doc.numbers)
            self.add(pick([" EMBED Excel.Chart.8 \\s ", " EMBED MSGraph.Chart.8", ' embed "Excel.Chart"', " EMBED Excel.Sheet.8", " LINK Excel.Chart.8"]))
        elif kind == "equation":
            place = pick(self.doc.numbers)
            self.add(" EMBED Equation.DSMT4 ")
        elif kind == "symbol":
            self.symbol()
        else:
            self.add({"page": " PAGE ", "form": " FORMTEXT "}[kind])
        if depth < 2 and rnd() < .1:
            self.field(depth + 1)
        if rnd() < .95:
            self.special("\x14", prm(0x6A03, place) if place is not None else b"")
            if kind in ("chart", "equation") and rnd() < .8:
                self.picture()
            else:
                self.words(whole(0, 3))
            if depth < 2 and rnd() < .15:
                self.field(depth + 1)
        if rnd() < .97:
            self.special("\x15", b"")

    def symbol(self):
        code = pick([0xF061, 0xF0B7, 0xF0E0, 0x41, 0xF04A, 0xF0A8, 0x2022, 0xF0FC, 0xD800])
        self.add("(", prm(0x6A09, whole(0, len(self.doc.fonts)) | code << 16) + prm(0x855, pick([1, 1, 1, 0])) * (rnd() < .5))

    def inline(self, plain=False):
        for _ in range(pick([0, 1, 1, 2, 3, 5])):
            kind = whole(0, 19)
            if kind < 11 or plain:
                self.words(whole(1, 3))
            elif kind < 14:
                self.field()
            elif kind < 16:
                self.picture()
            elif kind < 17:
                self.symbol()
            elif kind < 19 and self is self.doc.main:
                self.doc.notes[pick([0, 0, 1])].append(len(self.units))
                self.special("\2", b"")
            else:
                self.add("(")

    def changes(self):
        """Changes to a paragraph outside of tables."""
        out = b""
        if rnd() < self.doc.lists_share:
            out += prm(0x460B, pick(self.doc.overrides)) + prm(0x260A, pick([0, 0, 0, 1, 1, 2, 3, 8, 12])) * (rnd() < .8)
        if rnd() < .05:
            out += prm(0x2640, pick([0, 1, 5, 8, 9]))
        if rnd() < .05:
            out += prm(0x6646, self.doc.far_changes())
        return out

    def paragraph(self, plain=False):
        self.inline(plain)
        self.end(pick(["\r"] * 12 + ["\x0c", "\x0e"]), pick([0, 0, whole(0, len(self.doc.styles) + 1)]), self.changes())

    def contents(self):
        self.special("\x13", b"")
        self.add(' TOC \\o "1-3" \\h ')
        self.special("\x14", b"")
        toc = [i for i, (number, name) in enumerate(self.doc.styles) if "toc" in name.lower() or "目录" in name] + [0]
        for _ in range(whole(1, 6)):
            is_link = rnd() < .5
            if is_link:
                self.special("\x13", b"")
                self.add(f' HYPERLINK \\l "_Toc{whole(1, 4)}" ')
                self.special("\x14", b"")
            self.words(whole(0, 2))
            self.add(pick(["\t12", "\t \t3", "", " 4", "\tiv"]), look())
            if rnd() < .3:
                self.add(pick(["5", " 6 ", "7"]), look())
            if is_link:
                self.special("\x15", b"")
            if rnd() < .03:
                self.picture()
            self.end("\r", pick(toc), self.changes() if rnd() < .1 else b"")
        self.special("\x15", b"")
        self.end("\r", 0)

    def table(self, depth=1):
        columns = whole(1, 5)
        grid = [0]
        for _ in range(columns):
            grid.append(grid[-1] + pick([1000, 1000, 1500, 20]))
        nested = prm(0x6649, depth) if depth > 1 or rnd() < .6 else b""
        if rnd() < .05:
            nested = prm(0x664A, depth)
        base = prm(0x2416, 1) + nested
        for row in range(whole(1, 5)):
            inner = sorted(set([0, columns] + [i for i in range(1, columns) if rnd() < .8]))
            edges = [grid[i] for i in inner]
            for _ in edges[1:]:
                for i in range(pick([1, 1, 1, 2])):
                    if i:
                        self.end("\r", pick([0, whole(0, len(self.doc.styles))]), base + self.changes())
                    if depth < 3 and rnd() < .07:
                        self.table(depth + 1)
                    self.inline(plain=rnd() < .7)
                mark = "\7" if depth == 1 else "\r"
                self.end(mark, 0, base + (prm(0x244B, 1) if depth > 1 else b"") + (self.changes() if rnd() < .2 else b""))
            cells = b"".join(pack("<H", pick([0, 0, 0, 0, 0, 1, 2]) | pick([0, 0, 0, 0, 0x20, 0x60, 0x60, 0x40])) + bytes(18) for _ in edges[1:])
            if rnd() < .1:
                cells = cells[:whole(0, len(cells))]
            data = bytes([len(edges) - 1 if rnd() < .97 else pick([0, 64, 9])]) + b"".join(pack("<h", edge - 108) for edge in edges) + cells
            define = pack("<HH", 0xD608, len(data) + 1) + data if rnd() < .9 else b""
            header = prm(0x3404, pick([1, 1, 0])) if rnd() < .3 else b""
            merge = prm(0xD62B, bytes([whole(0, columns), pick([0, 1, 3])])) if rnd() < .2 else b""
            ends = prm(0x2417, 1) if depth == 1 else prm(0x244B, 1) + prm(0x244C, 1)
            if rnd() < .97:
                self.end("\7" if depth == 1 else "\r", 0, base + ends + pick([header + define, define + header]) + merge)


class Doc:
    def __init__(self):
        self.data = bytearray(bytes(4))
        self.numbers = [whole(1, 10 ** 9) for _ in range(3)]
        self.fonts = [pick(FONTS) for _ in range(whole(1, 5))] if rnd() < .9 else []
        self.styles = [(0, "Normal")] + [pick(STYLES) for _ in range(whole(1, 20))]
        self.own_lists = [whole(1, 2 ** 32 - 1) for _ in range(whole(1, 4))]
        self.overrides = [*range(1, whole(1, 4) + 1), pick([0, 99, 0xF801, 1])]
        self.lists_share = pick([0, .2, .5, .9])
        self.known = []
        self.notes = [[], []]

    def picture(self):
        """The place of a picture in the stream `Data`."""
        if self.known and rnd() < .3:
            return pick(self.known + [0, 10 ** 6])
        kind = whole(0, 9)
        if kind < 8:
            shape = art.container(0xF004, art.record(0xF00A, bytes(8), 75, 2), art.properties([(0x4104, 1)]))
            found = shape + (art.entry(art.blip()) if rnd() < .7 else art.blip())
        elif kind < 9:
            out = io.BytesIO()
            Image.new("RGB", (whole(1, 5), 3), (whole(0, 255), 9, 9)).save(out, pick(["PNG", "JPEG", "GIF", "BMP", "TIFF"]))
            found = bytes(whole(0, 9)) + out.getvalue()
        else:
            found = pick([b"", bytes(30), art.equation_picture(), b"\xd7\xcd\xc6\x9a" + bytes(18) + art.equation_picture()])
        header = pick([68, 68, 68, 6])
        place = len(self.data)
        size = header + len(found) if rnd() < .97 else pick([0, 5, 10 ** 7])
        self.data += pack("<IH", size, header) + bytes(header - 6) + found
        self.known.append(place)
        return place

    def far_changes(self):
        """The place of changes in the stream `Data`."""
        data = prm(0x2640, whole(0, 9)) + prm(0x460B, 1)
        place = len(self.data)
        self.data += pack("<H", len(data)) + data
        return place

    def style_sheet(self):
        out = pack("<HHHHHHHHHH", 18, len(self.styles), pick([10, 10, 18, 8]), 1, 91, 15, 0, 0, 0, 0)
        size = max(10, struct.unpack_from("<H", out, 4)[0])
        for number, (kind, name) in enumerate(self.styles):
            if number and rnd() < .05:
                out += pack("<H", 0)
                continue
            is_text = rnd() < .2 and number > 0
            base = pick([0xFFF, 0, 0, whole(0, len(self.styles))]) if number else 0xFFF
            parts = [look()] if is_text else [pack("<H", number) + (prm(0x2640, whole(0, 9)) if rnd() < .05 else b"") + (prm(0x460B, 1) if rnd() < .05 else b""), look()]
            data = pack("<HHH", kind | 0x1000, (2 if is_text else 1) | base << 4, len(parts) | number << 4).ljust(size, b"\0")
            data += pack("<H", len(name)) + name.encode("utf-16le") + bytes(2)
            for part in parts:
                data += bytes(len(data) % 2) + pack("<H", len(part)) + part
            out += pack("<H", len(data)) + data
        return out

    def level(self, own):
        ordered = rnd() < .7
        kind = pick([0, 0, 0, 1, 2, 3, 4, 5, 10, 11, 14, 22, 39, 57, 200]) if ordered else pick([23, 23, 255])
        text = pick(["\0.", "\0)", "(\0) ", "\0.\1", "\0.\1.\2.", "", "No. \0", "\x01", "x"]) if ordered else pick(["\uf0b7", "-", ""])
        places = [i + 1 for i, c in enumerate(text) if c < "\t"][:9]
        if rnd() < .1:
            places = places[:1]
        first, second = prm(0x4A43, 20) * whole(0, 1), prm(0x840F, 720) * whole(0, 2)
        head = pack("<IBB", pick([1, 1, 1, 0, 3, 27, 4000]), kind, pick([0, 0, 8])) + bytes(places).ljust(9, b"\0") + bytes(9)
        return head + pack("<BBBB", len(first), len(second), whole(0, 9), 0) + second + first + pack("<H", len(text)) + text.encode("utf-16le")

    def list_tables(self):
        simple = [rnd() < .3 for _ in self.own_lists]
        heads = pack("<H", len(self.own_lists)) + b"".join(pack("<II", number, 0) + bytes(18) + bytes([one, 0]) for number, one in zip(self.own_lists, simple))
        levels = b"".join(self.level(i) for one in simple for i in range(1 if one else 9))
        count = whole(1, 6)
        records = rest = b""
        for _ in range(count):
            changes = pick([0, 0, 0, 1, 2])
            records += pack("<III", pick(self.own_lists + [5]), 0, 0) + bytes([changes, 0, 0, 0])
            for _ in range(changes):
                flags = pick([0x10, 0x10, 0x20, 0x30])
                own = pick([0, 0, 1, 2, 10])
                rest += pack("<II", whole(1, 9), flags | own) + (self.level(own) if flags & 0x20 else b"")
        return heads, levels, pack("<I", count) + records + rest

    def build(self):
        self.main = Text(self)
        for _ in range(whole(1, 12)):
            kind = whole(0, 19)
            if kind < 15:
                self.main.paragraph()
            elif kind < 18:
                self.main.table()
            else:
                self.main.contents()
        if rnd() < .05:
            self.main.words(2)
        length = [len(self.main.units)]
        notes = []
        for marks in self.notes:
            text, places = Text(self), [0]
            for _ in marks:
                for _ in range(pick([1, 1, 1, 2, 0])):
                    text.special("\2", b"")
                    text.paragraph(rnd() < .8)
                places.append(len(text.units))
            if marks:
                text.end("\r", 0)
            notes.append((text, places))
        cuts = sorted(whole(0, length[0]) for _ in range(pick([0, 0, 1, 2]))) if rnd() < .95 else [length[0] + 5, 1]
        sections = [0, *cuts, length[0]]
        margins, places = Text(self), [0]
        if rnd() < .5:
            for i in range(6 * whole(1, len(sections) + 1)):
                if i >= 6 and rnd() < .4:
                    margins.paragraph(rnd() < .8)
                    if rnd() < .2:
                        margins.add(pick(["12", "same"]))
                        margins.end("\r", 0)
                    if rnd() < .05:
                        margins.table()
                places.append(len(margins.units) if rnd() < .995 else 0)
            places.append(len(margins.units) + 1)
        stories = [self.main, notes[0][0], margins, None, None, notes[1][0], None, None]
        sizes = [len(story.units) if story else 0 for story in stories]
        units, ends = [], []
        for story in stories:
            if story:
                ends += [(len(units) + end, changes) for end, changes in story.ends]
                units += story.units
        total = len(units)

        # The text in pieces, some of them with one byte for each character.
        document = bytearray(2048)
        cuts = sorted({0, total, *(whole(0, total) for _ in range(pick([0, 1, 4])))})
        spans, table = list(zip(cuts, cuts[1:])), bytearray(16)
        extra = [look() for _ in range(whole(0, 2))]
        entries, places_of = [], {}
        order = spans[:]
        if rnd() < .3:
            random.shuffle(order)
        owners = []
        at = 0
        for end, changes in ends:
            owners += [changes] * (end - at)
            at = end
        owners += [None] * (total - at)
        runs = []
        for start, end in order:
            part = units[start:end]
            narrow = all(unit[1] == 0 and not 128 <= unit[0] < 160 for unit, _ in part) and rnd() < .8
            if not narrow and rnd() < .5:
                document += bytes(len(document) % 2)
            places_of[start] = (len(document), narrow)
            for (unit, changes), owner in zip(part, owners[start:end]):
                runs.append((len(document), changes, owner))
                document += unit[:1] if narrow else unit
            runs.append((len(document), b"", None))
        for start, _ in spans:
            place, narrow = places_of[start]
            value = 0
            if extra and rnd() < .1:
                value = whole(0, len(extra)) << 1 | 1
            elif rnd() < .1:
                value = pick([85, 86, 87, 120, 12, 24, 5]) << 1 | pick([0, 1, 1, 3]) << 8
            entries.append(pack("<HIH", 0, place * 2 | 1 << 30 if narrow else place, value))
        first, last = 2048, len(document)

        def pages(which, item):
            """Pages with runs of one kind, and the table of them."""
            merged = []
            for place, *looks in runs:
                if not merged or merged[-1][1] != looks[which]:
                    merged.append((place, looks[which]))
            merged.append((last, None))
            firsts, numbers = [], []
            i = 0
            while i < len(merged) - 1:
                page, used, count, known = bytearray(512), 511, 0, {}
                while i + count < len(merged) - 1 and count < 100:
                    data = merged[i + count][1]
                    if which and data is not None:
                        data = data + bytes(1) if len(data) % 2 == 0 and rnd() < .5 else data
                        body = bytes([(len(data) + 1) // 2]) + data if len(data) % 2 else bytes([0, len(data) // 2]) + data
                    else:
                        body = bytes([len(data)]) + data if data else b""
                    size = len(body) + len(body) % 2
                    if len(body) > 400:
                        body, size = b"", 0
                    if known.get(body) is None and body:
                        place = (used - size) // 2 * 2
                    else:
                        place = known.get(body, 0) if body else 0
                    if (count + 2) * 4 + (count + 1) * item > (place if body and body not in known else used):
                        break
                    if body and body not in known:
                        page[place:place + len(body)] = body
                        used, known[body] = place, place
                    known[count] = place
                    count += 1
                for j in range(count + 1):
                    page[j * 4:j * 4 + 4] = pack("<I", merged[i + j][0])
                for j in range(count):
                    page[(count + 1) * 4 + j * item] = known[j] // 2
                page[511] = count
                document.extend(bytes(-len(document) % 512))
                firsts.append(merged[i][0])
                numbers.append(pack("<I", len(document) // 512))
                document.extend(page)
                i += count
            return plc([*firsts, last], numbers)

        parts = [(0, 0)] * 183

        def put(index, data, size=None):
            if rnd() < .002:
                data = data[:whole(0, len(data))]
            parts[index] = (len(table), len(data) if size is None else size)
            table.extend(data)

        put(12, pages(0, 1))
        put(13, pages(1, 13))
        put(1, self.style_sheet())
        for (marks, (_, places_in)), (one, two), size in zip(zip(self.notes, notes), ((2, 3), (46, 47)), sizes[1:6:4]):
            if marks:
                put(one, plc([*marks, length[0]], [b"\1\0"] * len(marks)))
                put(two, plc([*places_in, places_in[-1] + 1]))
        put(6, plc(sections, [bytes(12)] * (len(sections) - 1)))
        if len(places) > 1:
            put(11, plc(places))
        if self.fonts:
            data = pack("<HH", len(self.fonts), 0)
            for name, charset in self.fonts:
                entry = bytes(3) + bytes([charset]) + bytes(35) + (name + "\0" * whole(1, 3)).encode("utf-16le")
                data += bytes([len(entry)]) + entry
            put(15, data)
        put(33, b"".join(b"\1" + pack("<H", len(change)) + change for change in extra) + b"\2" + (lambda body: pack("<I", len(body)) + body)(plc(cuts, entries)))
        names = [pick(["_Toc1", "_Toc2", "_Toc3", "place", "_GoBack", "", "Ref 1", "ü"]) for _ in range(whole(0, 12))]
        if names:
            wide = rnd() < .8
            starts = sorted(whole(0, total) for _ in names)
            finish = [start + whole(0, 20) for start in starts]
            order = list(range(len(names)))
            random.shuffle(order)
            more = pick([0, 0, 0, 2])
            if wide:
                data = pack("<HHH", 0xFFFF, len(names), more) + b"".join(pack("<H", len(name)) + name.encode("utf-16le") + bytes(more) for name in names)
            else:
                data = pack("<HH", len(names), more) + b"".join(bytes([len(name)]) + name.encode("cp1252") + bytes(more) for name in names)
            put(21, data)
            put(22, plc([*starts, total + 2], [pack("<HH", order[i], 0) for i in range(len(names))]))
            put(23, plc([finish[order.index(i)] for i in range(len(names))] + [total + 2]))
        if rnd() < .3:
            self.shapes(put, document, length[0])
        if rnd() < .95:
            heads, levels, overrides = self.list_tables()
            put(73, heads + levels, len(heads))
            put(74, overrides)

        usual = rnd() < .7
        flags = (0x200 if usual else 0) | pick([0, 0, 4]) | pick([0, 0, 0x4000]) | (0x1000 if rnd() < .9 else 0)
        if rnd() < .01:
            flags |= pick([0x100, 0x8000])
        base = pack("<HHHHHH", 0xA5EC, 193 if rnd() < .995 else 101, 0, pick([1033, 1033, 1041, 2052, 1049]), 0, flags) + bytes(12) + pack("<II", first, last)
        words = [0] * 14
        words[13] = pick([0, 1041, 1033])
        longs = [0, 0, 0, *sizes] + [0] * 11
        front = base + pack("<H14HH22I", 14, *words, 22, *longs) + pack("<H", len(parts)) + b"".join(pack("<II", *part) for part in parts) + pack("<H", 0)
        document[:len(front)] = front
        streams = {"WordDocument": bytes(document), "1Table" if usual or rnd() < .3 else "0Table": bytes(table)}
        if rnd() < .97:
            streams["Data"] = bytes(self.data)
        for number in self.numbers:
            if rnd() < .4:
                streams[f"ObjectPool/_{number}/Equation Native"] = art.native()
            if rnd() < .5:
                streams[f"ObjectPool/_{number}/{pick(['Workbook', 'Workbook', 'Book'])}"] = charts.workbook()
        return streams

    def shapes(self, put, document, end):
        """Pictures over the text."""
        blips = [art.blip() for _ in range(whole(1, 4))]
        entries = []
        for blip in blips:
            if rnd() < .5:
                entries.append(art.entry(blip))
                continue
            # The picture is in the document, and here only its place.
            body = pack("<BB", 6, 6) + bytes(16) + pack("<HIIIBBBB", 255, len(blip), 1, len(document), 0, 0, 0, 0)
            entries.append(art.record(0xF007, body, 6, 2))
            document.extend(blip)
        group = art.container(0xF000, art.record(0xF006, bytes(16)), art.container(0xF001, *entries, instance=len(entries)))
        numbers = [whole(1000, 1012) for _ in range(whole(1, 5))]
        out = group
        for part in range(pick([1, 1, 2])):
            found = [art.shape(number, pick([None, *range(len(blips) + 2)]), None) for number in numbers]
            out += bytes([part]) + art.container(0xF002, art.container(0xF003, *found))
        put(50, out)
        anchors = [pick(numbers + [whole(1000, 1012)]) for _ in range(whole(1, 4))]
        put(40, plc(sorted(whole(0, end) for _ in range(len(anchors) + 1)), [pack("<I", number) + bytes(22) for number in anchors]))


target = pathlib.Path(sys.argv[1])
target.mkdir(parents=True, exist_ok=True)
for number in range(1500):
    (target / f"{number:04}.doc").write_bytes(compound(Doc().build()))
