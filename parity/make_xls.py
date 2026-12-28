"""Writes 1500 random XLS files to a folder, to compare with Python what real
files seldom have: python3 parity/make_xls.py OUTPUT-DIR"""
import pathlib, random, struct, sys

random.seed(4507)
import art
from compound import compound

rnd, pick, whole = random.random, random.choice, random.randint
pack = struct.pack

WORDS = ["one", "two ", "Fünf", "a <b> & c", 'say "hi"', "  ", "x\r\ny", "tab\tend", "long text goes on here. " * 3, "\U0001f600 smile", "日本語", "€ 5", "\0end\0", "\1odd", '=DISPIMG("ID_1",1)', "x@y", "7"]
FORMATS = ["0", "0.00", "#,##0", "#,##0.00;[Red]-#,##0.00", '#,##0.00 "kg"', "0%", "0.0%", "# ?/?", "# ??/??", "?/?", "# ?/8", "0/0", "0.00E+00", "##0.0E+0", "0E-0", "E+0", "General", 'General" x"', "@", '"<"@">"',
           '0;-0;"zero";"t: "@', "yyyy-mm-dd", "d/m/yy h:mm", "h:mm:ss AM/PM", "mm:ss.0", "[h]:mm", "[mm]:ss", "mmm yy", "m", "[$€-407] #,##0.00", "[$-409]d-mmm-yy;@", "[>100]0.0;[<0]\"neg\"0;0", "[Blue]0", "[Color3]0.0", "[=1]\"yes\";[=0]\"no\";0",
           "_-* #,##0.00_-;-* #,##0.00_-;_-* \"-\"??_-;_-@_-", "0,", "0.0,,", "#,##0,\"k\"", "???", "0.0??", "0.###", "#.##", "#", "00000", "000-00-0000", "\\a0\\b", '"open', "0;0;0;0;0", "[x", "x]", "", "0.0.0", "(0)", "0 0", "s", "a/p", '"d"0', "Standard", "[h]", "%0", "0%%", "#,#", ".00", "0.", ";;;", ";", "0;;", "0.0000000000000000000000000000", "[$USD] 0", "0_)", "0*x", "[Red][<5]0;[Green]0.0", "[a]0"]
LINKS = ["https://example.org/a?b=1&c=2", "javascript:x", "mailto:a@b.org", "../file.xls", "/root", "ftp://x.org/y", "", "http://", "a b.htm", "file:///c:/x"]
NUMBERS = [0, 1, -1, 5, 12, 0.5, 0.125, 1.5, -2.75, 3.14159265358979, 1234.5, -1234.567, 1e6, 123456789.125, 1e15, 1e16, 1.5e20, 1e-5, 0.1 + 0.2, 2.5, 0.005, 1.005, 99.995, 999.5, 59, 60, 60.5, 61, 1.99999, 40000, 45000.75,
           45000.999995, 2958465, 2958466, 3e6, -0.5, 1e300, -1e-300, 0.3333333333, 0.66666, 100, 101, 1e22, 9.9999, 1 / 3, 7 / 8]


def record(kind, data=b""):
    out = b""
    first = True
    while first or data:
        limit = 8224
        out += pack("<HH", kind if first else 0x3C, len(data[:limit])) + data[:limit]
        data, first = data[limit:], False
    return out


class Book:
    def __init__(self):
        self.wide = rnd() < .85
        self.page = pick([1252, 1252, 1250, 1251, 932, 936, 949, 950, 1200, 0, 437, 10000])
        self.strings, self.blips = [], []
        self.fonts, self.styles = whole(1, 9), whole(1, 30)
        self.natives = {}

    def bytes(self, text):
        page = {932: "shift_jis", 936: "gbk", 949: "euc_kr", 950: "big5", 1200: "utf-16le", 1250: "cp1250", 1251: "cp1251"}.get(self.page, "cp1252")
        return text.encode(page, "replace")

    def text(self, text, short=False, rich=False):
        """A text as one block, and with runs if it may have them."""
        if not self.wide:
            data = self.bytes(text)[:255 if short else 9999]
            return pack("<B" if short else "<H", len(data)) + data
        text = text[:120] if short else text
        units = text.encode("utf-16le", "surrogatepass")
        narrow = all(ord(c) < 256 for c in text) and rnd() < .8
        data = text.encode("latin-1") if narrow else units
        flags = 0 if narrow else 1
        head = tail = b""
        if rich and rnd() < .4:
            runs = self.runs(len(units) // 2)
            flags |= 8
            head += pack("<H", len(runs) // 4)
            tail += runs
        if rich and rnd() < .1:
            flags |= 4
            head += pack("<I", 6)
            tail += b"\1\0\2\0\0\0"
        return pack("<B" if short else "<H", len(units) // 2) + bytes([flags]) + head + data + tail

    def runs(self, length):
        places = [whole(0, length + 1) for _ in range(whole(1, 4))]
        if rnd() < .8:
            places.sort()
        return b"".join(pack("<HH", at, whole(0, self.fonts + 2)) for at in places)

    def string_table(self):
        """The shared strings, cut into records at places where that is allowed."""
        parts, at = [pack("<II", len(self.strings) + 3, len(self.strings) + pick([0] * 9 + [2]))], 0
        for text in self.strings:
            data = self.text(text, rich=True)
            if rnd() < .1:
                parts.append(b"")
            if rnd() < .15 and len(text) > 4 and not data[2] & 12:
                # The rest of the text begins with flags of its own.
                width = 2 if data[2] & 1 else 1
                cut = 3 + width * whole(1, len(text) - 2)
                parts[-1] += data[:cut]
                rest = data[cut:]
                if width == 1 and rnd() < .5:
                    parts.append(b"\1" + b"".join(bytes([b, 0]) for b in rest))
                else:
                    parts.append(data[2:3] + rest)
            else:
                parts[-1] += data
        out = b""
        for i, part in enumerate(parts):
            out += pack("<HH", 0x3C if i else 0xFC, len(part[:8224])) + part[:8224]
        return out

    def font(self):
        script = pick([0, 0, 0, 1, 2, 3])
        look = pack("<HHHHHBBBB", 200, pick([0, 0, 2, 8, 10]), 8, pick([400, 400, 700, 0]), script, pick([0, 0, 0, 1, 33]), 0, 0, 0)
        name = self.text("Arial", short=True)
        return record(0x31, look + name if rnd() < .98 else look[:8])

    def front(self, sheets):
        """Everything before the first sheet; `sheets` are names, kinds, states and places."""
        out = record(0x809, pack("<HHHHII", 0x600 if self.wide else 0x500, 5, 0, 0, 0, 0)[:16 if self.wide else 8])
        if rnd() < .9:
            out += record(0x42, pack("<H", self.page))
        if self.dates:
            out += record(0x22, b"\1\0")
        if rnd() < .5:
            out += record(0x3D, pack("<9H", 0, 0, 0, 0, 0, self.active, 0, 1, 0))
        for data in self.own_fonts:
            out += data
        for i, code in enumerate(self.formats):
            text = self.text(code, short=not self.wide)
            out += record(0x41E, pack("<H", 164 + i) + text)
        for font, form in self.looks:
            out += record(0xE0, pack("<HH", font, form) + bytes(16))
        for name, kind, state, place in sheets:
            out += record(0x85, pack("<IBB", place, state, kind) + self.text(name, short=True))
        for part in self.books:
            out += part
        if self.blips:
            data = art.store(self.blips)
            out += record(0xEB, data) if rnd() < .8 else record(0xEB, data[:99]) + record(0xEB, data[99:])
        if self.wide and self.strings:
            out += self.table
        return out + record(0x0A)

    def cell(self, row, column, style):
        """The records of a cell."""
        kind = whole(0, 19)
        head = pack("<HHH", row, column, style)
        if kind < 6 and self.wide:
            if not self.strings or rnd() < .7:
                self.strings.append("".join(pick(WORDS) for _ in range(whole(0, 3))))
            return record(0xFD, head + pack("<I", whole(0, len(self.strings) + (rnd() < .05))))
        if kind < 8:
            text = "".join(pick(WORDS) for _ in range(whole(0, 3)))
            data = head + self.text(text)
            if rnd() < .4:
                runs = self.runs(len(text))
                return record(0xD6, data + pack("<H", len(runs) // 4) + runs)
            return record(0x204, data)
        value = pick(NUMBERS) if rnd() < .8 else round(random.uniform(-1e5, 1e5), whole(0, 6))
        if kind < 12:
            return record(0x203, head + pack("<d", value))
        if kind < 14:
            number = pick([whole(-9999, 99999) << 2 | 2, whole(0, 9999) << 2 | 3, struct.unpack("<Q", pack("<d", value))[0] >> 32 & ~3, struct.unpack("<Q", pack("<d", value))[0] >> 32 & ~3 | 1])
            return record(0x27E, head + pack("<I", number & 0xFFFFFFFF))
        if kind < 15:
            pairs = b"".join(pack("<HI", whole(0, self.styles), (whole(-99, 9999) << 2 | pick([2, 3])) & 0xFFFFFFFF) for _ in range(whole(1, 4)))
            return record(0xBD, pack("<HH", row, column) + pairs + pack("<H", column))
        if kind < 16:
            return record(0x205, head + bytes(pick([(0, 0), (1, 0), (7, 1), (42, 1), (5, 1), (3, 2)])))
        result = pick([pack("<d", value), b"\0\0\0\0\0\0\xff\xff", b"\1\0\1\0\0\0\xff\xff", b"\2\0\x17\0\0\0\xff\xff", b"\3\0\0\0\0\0\xff\xff", b"\2\0\x09\0\0\0\xff\xff"])
        out = record(6, head + result + bytes(8))
        if result[:1] == b"\0" and result[6:] == b"\xff\xff" or rnd() < .1:
            text = pick(WORDS + ['=dispimg("a",1)', ' =_xlfn.DISPIMG("a",1)'])
            out += (record(0x3C, b"x") if rnd() < .05 else b"") + record(0x207, self.text(text))
        return out

    def link(self, top, left):
        head = pack("<4H", top, top + pick([0, 0, 1, 3]), left, left + pick([0, 0, 2])) + bytes(16) + pack("<I", 2 if rnd() < .97 else 3)
        wide = lambda text: pack("<I", len(text) + 1) + (text + "\0").encode("utf-16le")
        flags, data = 0, b""
        if rnd() < .3:
            flags |= 0x14
            data += wide("shown")
        if rnd() < .1:
            flags |= 0x80
            data += wide("_blank")
        target = pick(LINKS)
        kind = rnd()
        if kind < .6:
            flags |= 3
            raw = (target + "\0").encode("utf-16le")
            data += bytes.fromhex("e0c9ea79f9bace118c8200aa004ba90b") + pack("<I", len(raw)) + raw
        elif kind < .7:
            flags |= 0x101
            data += wide(target)
        elif kind < .8:
            flags |= 1
            data += bytes.fromhex("0303000000000000c000000000000046") + pack("<HI", 1, 6) + b"a.xls\0" + bytes(24)
        elif kind < .85:
            flags |= 1
            data += bytes(16)
        if rnd() < .4:
            flags |= 8
            data += wide(pick(["Sheet1!A1", "place", ""]))
        out = head + pack("<I", flags) + data
        return record(0x1B8, out if rnd() < .97 else out[:whole(8, len(out))])

    def reference(self):
        """The formula of a chart for some cells."""
        top, left = whole(0, 9), whole(0, 6)
        bottom, right = top + whole(0, 6), left + whole(0, 3)
        kind = whole(0, 9)
        if kind < 3:
            return pack("<B4H", pick([0x25, 0x45, 0x65]), top, bottom, left | pick([0, 0xC000]), right)
        if kind < 4:
            return pack("<BHH", 0x24, top, left)
        if kind < 7:
            return pack("<B5H", 0x3B, whole(0, 3), bottom, top, right, left)
        if kind < 8:
            return pack("<BHHH", 0x5A, whole(0, 3), top, left)
        return pick([b"", b"\x17\1\0a", b"\x25\0", pack("<B4H", 0x25, 0, 3, 3, 1)])

    def chart(self):
        out = record(0x809, pack("<HHHHII", 0x600 if self.wide else 0x500, 0x20, 0, 0, 0, 0))
        same = self.reference() if rnd() < .5 else None
        for i in range(whole(0, 4)):
            formula = same or self.reference()
            out += record(0x1051, pack("<BBHHH", i, 2, 0, 0, len(formula) + (rnd() < .02)) + formula)
        if rnd() < .2:
            out += record(0x809, pack("<HH", 0x600, 0x20)) + record(0x0A)
        return out + record(0x0A)

    def objects(self):
        """Shapes and what they belong to."""
        drawing, others = [], []
        for number in range(whole(1, 6)):
            kind = pick([8, 8, 8, 5, 5, 6, 11, 2])
            row, column = whole(0, 14), whole(0, 8)
            anchor = art.record(0xF010, pack("<9H", 0, column, 0, row, 0, column + 2, 0, row + 3, 0)[:18 if rnd() < .97 else 12])
            picture = whole(0, len(self.blips) + 1) if kind == 8 or rnd() < .3 else None
            drawing.append(art.shape(number, picture, anchor if rnd() < .97 else None))
            obj = pack("<HHHHH", 21, 18, kind, number, 0) + bytes(12)
            obj += bytes(18 + 4 - len(obj))
            if kind == 11:
                obj += pack("<HHH", 18, 8, pick([0, 1, 2])) + bytes(6)
            if kind == 8 and rnd() < .4:
                place = whole(1, 5)
                obj += pack("<HHH", 8, 2, pick([0, 0, 0, 1, 2, 0x10, 0x80]))
                formula = pick([pack("<HI", 5, 0) + b"\2" + bytes(5), pack("<H", 5) + b"\2" + bytes(5), bytes(8)])
                obj += pack("<HH", 9, 2 + len(formula) + 4) + pack("<H", len(formula)) + formula + pack("<I", place)
                self.natives[f"MBD{place:08X}/Equation Native"] = art.native()
            obj += pack("<HH", 0, 0)
            out = record(0x5D, obj)
            if kind == 5 and rnd() < .9:
                out += self.chart()
            if kind in (6, 11) and rnd() < .9:
                text = pick(WORDS) + pick(WORDS)
                units = text.encode("utf-16le")
                runs = b"".join(self.runs(len(units) // 2)[i:i + 4] + bytes(4) for i in (0,)) + pack("<HH", len(units) // 2, 0) + bytes(4)
                out += pack("<HH", 0x1B6, 18) + pack("<5HHHI", 0, 0, 0, 0, 0, len(units) // 2, len(runs), 0)
                cut = whole(0, len(units) // 2) * 2 if rnd() < .3 else 0
                for part in [units[:cut], units[cut:]] if cut else [units]:
                    out += pack("<HH", 0x3C, len(part) + 1) + b"\1" + part
                out += pack("<HH", 0x3C, len(runs)) + runs
            others.append(out)
        if rnd() < .05:
            drawing.pop()
        data = art.container(0xF002, art.record(0xF008, bytes(8)), art.container(0xF003, art.container(0xF004, art.record(0xF009, bytes(16))), *drawing))
        return record(0xEC, data) + b"".join(others)

    def sheet(self):
        out = record(0x809, pack("<HHHHII", 0x600 if self.wide else 0x500, 0x10, 0, 0, 0, 0))
        shape = rnd()
        rows, columns = (whole(1, 14), whole(1, 7)) if shape < .9 else (1, 1)
        top, left = pick([0, 0, 0, 1, 3]), pick([0, 0, 0, 1, 2])
        share = pick([.95, .8, .4, .1, 0])
        for row in range(top, top + rows):
            if rnd() < .3:
                out += record(0x208, pack("<HHH", row, 0, 9) + bytes(10))
            for column in range(left, left + columns):
                if rnd() < share:
                    out += self.cell(row if rnd() < .995 else 65535, column if rnd() < .995 else pick([255, 256]), whole(0, self.styles))
        if rnd() < .3:
            areas, taken = [], set()
            for _ in range(whole(1, 4)):
                a, b = top + whole(0, rows), left + whole(0, columns)
                if (a, b) not in taken:
                    taken.add((a, b))
                    areas.append(pack("<4H", a, a + pick([0, 1, 2, 40]), b, b + pick([0, 1, 2])))
            out += record(0xE5, pack("<H", len(areas)) + b"".join(areas))
        for _ in range(pick([0, 0, 1, 3])):
            out += self.link(top + whole(0, rows), left + whole(0, columns))
        if rnd() < .4:
            out += self.objects()
        return out + record(0x0A)

    def build(self):
        self.dates, self.active = rnd() < .1, whole(0, 3)
        self.own_fonts = [self.font() for _ in range(self.fonts)]
        self.formats = [pick(FORMATS) for _ in range(whole(1, 20))]
        self.looks = [(whole(0, self.fonts), pick([0, whole(0, 60), 164 + whole(0, len(self.formats)), 164 + whole(0, len(self.formats))])) for _ in range(self.styles)]
        self.blips = [art.blip() for _ in range(whole(1, 4))] if rnd() < .4 else []
        self.books = []
        if rnd() < .7:
            self.books.append(record(0x1AE, pack("<HH", 3, 0x401 if rnd() < .9 else 0x3A01)))
            pairs = [(whole(0, 3),) * 2 if rnd() < .9 else (0, 1) for _ in range(whole(1, 4))]
            self.books.append(record(0x17, pack("<H", len(pairs)) + b"".join(pack("<HHH", 0, *pair) for pair in pairs)))
        kinds = [pick([0, 0, 0, 0, 0, 2, 2, 6]) for _ in range(whole(1, 4))]
        names = [pick(["Sheet1", "Sheet1", "Data", "data", "Two words", "Übersicht", "日本", "a/b" if rnd() < .1 else "x", "Sheet2", "Sheet"]) for _ in kinds]
        states = [pick([0, 0, 0, 0, 1, 2]) for _ in kinds]
        bodies = [self.chart() if kind == 2 else self.sheet() for kind in kinds]
        if self.strings:
            self.table = self.string_table()
        state = random.getstate()
        size = len(self.front([(*item, 0) for item in zip(names, kinds, states)]))
        random.setstate(state)
        places = []
        for body in bodies:
            places.append(size if rnd() < .97 else pick([0, size + 1, 9999999]))
            size += len(body)
        after = random.getstate()
        random.setstate(state)
        listed = list(zip(names, kinds, states, places))
        out = self.front(listed)
        random.setstate(after)
        out += b"".join(bodies) + pick([b"", bytes(40), b"\1"])
        if rnd() < .02:
            out = out[:whole(0, len(out))]
        return out




target = pathlib.Path(sys.argv[1])
target.mkdir(parents=True, exist_ok=True)
for number in range(1500):
    book = Book()
    data = book.build()
    streams = {"Workbook" if book.wide or rnd() < .3 else "Book": data, **book.natives}
    if rnd() < .3:
        streams["\5SummaryInformation"] = b"\xfe\xff\0\0" + bytes(20) + b"\1\0\0\0" + bytes(16) + pack("<I", 48) + pack("<IIII", 27, 1, 2, 16) + pack("<II", 30, 4) + b"Tit\0"
    (target / f"{number:04}.xls").write_bytes(compound(streams))
