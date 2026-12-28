"""Writes 1500 random PPT files to a folder, to compare with Python what real
files seldom have: python3 parity/make_ppt.py OUTPUT-DIR"""
import pathlib, random, struct, sys, zlib

random.seed(4509)
import art, charts
from art import container, record
from compound import compound

rnd, pick, whole = random.random, random.choice, random.randint
pack = struct.pack

WORDS = ["one ", "two", " three ", "Fünf ", "a <b> & c", "  ", "tab\there", "long text goes on here. ", "\U0001f600", "日本語", "€", "7", "x\x0by", "l\ni", "so\x1fft", "\x07", "\u200b", "\xa0", "*", "$5", "# no", "1. ", "\0"]
LINKS = ["https://example.org/a?b=1&c=2", "javascript:x", "mailto:a@b.org", "../file.ppt", "ftp://x.org/a", "", "#a", "http://["]


def string(text):
    return record(4026, text.encode("utf-16le"))


def paragraph_look():
    mask, data = 0, b""
    if rnd() < .6:
        mask |= pick([1, 1, 1, 2, 3, 15])
        data += pack("<H", whole(0, 15))
    for bit, size in (128, 2), (16, 2), (64, 2), (32, 4), (2048, 2), (4096, 2), (8192, 2), (16384, 2), (256, 2), (1024, 2), (32768, 2):
        if rnd() < .12:
            mask |= bit
            data += bytes(size)
    if rnd() < .08:
        count = whole(0, 3)
        mask |= 1 << 20
        data += pack("<H", count) + bytes(4 * count)
    for bits in (65536,), (0x20000, 0x40000, 0x80000), (1 << 21,):
        if rnd() < .08:
            mask |= pick(bits)
            data += bytes(2)
    return pack("<I", mask) + data


def look():
    mask, data = 0, b""
    if rnd() < .7:
        mask |= pick([1, 2, 4, 256, 3, 7, 0x107, 0x3C00])
        data += pack("<H", pick([0, 1, 2, 4, 256, 3, 263]) | pick([0, 0, 0, 1, 2, 3, 15]) << 10)
    for bit, size in (65536, 2), (1 << 21, 2), (1 << 22, 2), (1 << 23, 2), (131072, 2), (262144, 4):
        if rnd() < .15:
            mask |= bit
            data += bytes(size)
    if rnd() < .25:
        mask |= 1 << 19
        data += pack("<h", pick([0, 0, 30, -25]))
    return pack("<I", mask) + data


def styles(length):
    """What the atom for the looks of a text has."""
    out = b""
    for part in (lambda: pack("<H", pick([0, 0, 0, 1, 1, 2, 3, 12])) + paragraph_look()), look:
        left = length + 1
        while left > 0:
            count = min(left, whole(1, 12)) if rnd() < .97 else pick([0, 500])
            out += pack("<I", count) + part()
            if not count:
                break
            left -= count
    return out if rnd() < .97 else out[:whole(0, len(out))]


def text(links, paragraphs=None):
    """The records of a text."""
    out = record(3999, pack("<I", pick([0, 1, 1, 2, 4, 4, 5, 6, 6, 7, 8]))) if rnd() < .9 else b""
    value = "\r".join("".join(pick(WORDS) for _ in range(whole(0, 4))) for _ in range(paragraphs or whole(1, 5)))
    units = value.encode("utf-16le")
    if rnd() < .4:
        out += record(4008, value.encode("cp1252", "replace"))
    else:
        out += record(4000, units if rnd() < .98 else units + pick([b"\0\xd8", b"a", b"\0\xdcx\0"]))
    if rnd() < .85:
        out += record(4001, styles(len(units) // 2))
    for _ in range(pick([0, 0, 0, 1, 2])):
        start = whole(0, len(units) // 2 + 1)
        action = record(4083, pack("<II", 0, pick(links + [99])) + bytes(8))
        out += container(4082, action) if rnd() < .9 else action
        if rnd() < .95:
            out += record(4063, pack("<II", start, start + whole(0, 9)))
    return out


def numbering():
    out = b""
    for _ in range(whole(1, 5)):
        mask, data = 0, b""
        if rnd() < .2:
            mask |= 0x800000
            data += bytes(2)
        if rnd() < .8:
            mask |= 0x2000000
            data += pack("<h", pick([1, 1, 1, 0]))
        if rnd() < .7:
            mask |= 0x1000000
            data += pack("<HH", 3, pick([1, 1, 2, 7, 0]))
        more = pick([0, 0, 0, 1, 2, 4, 32, 64, 103, 512])
        data += pack("<I", 0 if rnd() < .97 else 1) + pack("<I", more) + b"".join(bytes(size) for bit, size in ((1, 2), (2, 2), (4, 2), (32, 4), (64, 2)) if more & bit)
        out += pack("<I", mask) + data
    return container(5002, string("___PPT9" if rnd() < .95 else "___PPT10"), record(5003, record(4012, out)))


def rect(space=None):
    if space:
        left, top, right, bottom = space
        a, b = whole(left, right), whole(top, bottom)
        return a, b, a + whole(0, (right - left) // 2 + 1), b + whole(0, (bottom - top) // 2 + 1)
    a, b = whole(0, 5000), pick([whole(0, 4000), whole(0, 500)])
    return a, b, a + pick([whole(1, 5000), whole(1, 400)]), b + pick([whole(1, 3000), whole(1, 400)])


def child_anchor(box):
    return record(0xF00F, pack("<4i", *box))


def client_anchor(box):
    left, top, right, bottom = box
    return record(0xF010, pack("<4h", top, left, right, bottom))


class Show:
    def __init__(self):
        self.objects = [whole(1, 50) for _ in range(whole(1, 4))]
        self.blips = [art.blip() for _ in range(whole(1, 5))]
        self.links = [1, 2, 3]
        self.pictures = b""
        self.data = b""
        self.places = {}

    def part(self, data):
        """Adds a record to the stream, and gives its number."""
        number = len(self.places) + 1
        self.places[number] = len(self.data)
        self.data += data
        return number

    def shape(self, anchor, form=None, inside=None, outline=0):
        form = pick([1, 1, 75, 202, 0, 20]) if form is None else form
        parts = [record(0xF00A, pack("<II", 9, pick([0xA00] * 15 + [0xC00])), form, 2)]
        values = []
        if rnd() < .3:
            values.append((260 | 0x4000, whole(0, len(self.blips) + 1)))
        if rnd() < .2:
            values.append((127, 5))
        if values:
            parts.append(art.properties(values))
        parts.append(anchor)
        client = b""
        if rnd() < .2:
            client += record(3009, pack("<I", pick(self.objects + [0])))
        if rnd() < .4:
            client += record(3011, bytes(8))
        if rnd() < .25:
            client += container(5000, numbering())
        if client:
            parts.append(record(0xF011, client, 0, 15 if rnd() < .9 else 0))
        if inside is None:
            inside = pick([b"", b"", *[text(self.links) for _ in range(3)], text(self.links) + text(self.links)])
            if outline and rnd() < .4:
                inside = record(3998, pack("<I", whole(0, outline)))
        if inside:
            parts.append(container(0xF00D, inside))
        if rnd() < .02:
            parts.remove(anchor)
        return container(0xF004, *parts)

    def group(self, depth, outline, around=None):
        inner = pick([(0, 0, 1000, 1000), (100, 200, 5000, 4000), (0, 0, 10 ** 6, 10 ** 6), (5, 5, 5, 9)])
        box = rect(around)
        own = [record(0xF009, pack("<4i", *inner), 0, 1), record(0xF00A, pack("<II", 1, 0x201), 0, 2), child_anchor(box) if around else client_anchor(box)]
        if rnd() < .05:
            own.pop()
        space = inner if inner[2] > inner[0] else (0, 0, 1000, 1000)
        children = [self.shape(child_anchor(rect(space)), outline=outline) if depth > 2 or rnd() < .8 else self.group(depth + 1, outline, space) for _ in range(whole(1, 4))]
        return container(0xF003, container(0xF004, *own), *children)

    def table(self):
        """A group of cells and lines."""
        columns, rows = whole(1, 5), whole(1, 5)
        xs, ys = [0], [0]
        for _ in range(columns):
            xs.append(xs[-1] + whole(20, 900))
        for _ in range(rows):
            ys.append(ys[-1] + whole(20, 500))
        taken, children = set(), []
        for row in range(rows):
            for column in range(columns):
                if (row, column) in taken:
                    continue
                wide, high = pick([1, 1, 1, 1, 2]), pick([1, 1, 1, 1, 2])
                area = {(a, b) for a in range(row, min(rows, row + high)) for b in range(column, min(columns, column + wide))}
                if area & taken:
                    area = {(row, column)}
                taken |= area
                last = max(area)
                shift = lambda: pick([0, 0, 0, whole(-7, 7)])
                box = xs[column] + shift(), ys[row] + shift(), xs[last[1] + 1] + shift(), ys[last[0] + 1] + shift()
                if rnd() < .985:
                    children.append(self.shape(child_anchor(box), pick([1] * 60 + [202]), pick([b"", text(self.links, whole(1, 3))])))
        for _ in range(whole(0, 5)):
            x, y = pick(xs), pick(ys)
            box = pick([(x, 0, x, ys[-1]), (0, y, xs[-1], y), (x, 0, x + 1, ys[-1]), (0, y, xs[-1], y + 2)])
            children.append(self.shape(child_anchor(box), 20, b""))
        random.shuffle(children)
        left, top = whole(0, 2000), whole(0, 2000)
        own = [record(0xF009, pack("<4i", 0, 0, xs[-1], ys[-1]), 0, 1), record(0xF00A, pack("<II", 1, 0x201), 0, 2)]
        if rnd() < .8:
            own.append(art.record(0xF122, pack("<HI", 927, pick([1, 1, 1, 0])), 1, 3))
        own.append(client_anchor((left, top, left + xs[-1], top + ys[-1])))
        return container(0xF003, container(0xF004, *own), *children)

    def drawing(self, outline):
        shapes = []
        for _ in range(whole(0, 7)):
            kind = whole(0, 19)
            if kind < 15:
                box = rect()
                if rnd() < .05:
                    box = tuple(value * 1588 for value in box)
                    shapes.append(self.shape(child_anchor(box), outline=outline))
                else:
                    shapes.append(self.shape(pick([client_anchor, client_anchor, child_anchor])(box), outline=outline))
            elif kind < 17:
                shapes.append(self.group(0, outline))
            else:
                shapes.append(self.table())
        root = container(0xF003, container(0xF004, record(0xF009, bytes(16), 0, 1), record(0xF00A, pack("<II", 1, 5), 0, 2)), *shapes)
        return container(1036, container(0xF002, record(0xF008, bytes(8)), root))

    def master(self):
        parts = []
        for kind in range(9):
            if rnd() < .6:
                count = whole(1, 5)
                body = pack("<H", count) + b"".join((bytes(2) if kind >= 5 else b"") + paragraph_look() + look() for _ in range(count))
                parts.append(record(4003, body, kind))
        return container(1016, record(1007, bytes(24)), *parts)

    def embedded(self):
        """The records of embedded objects."""
        out = []
        for number in self.objects:
            program = pick([4, 6, 14, 14, 4, 6, 2])
            streams = {"Equation Native": art.native()} if program == 6 else {pick(["Workbook", "Workbook", "Book"]): charts.workbook()}
            data = compound(streams) if rnd() < .97 else b"nothing"
            way = whole(0, 9)
            if way < 4:
                stored = record(4113, data)
            else:
                packed = zlib.compress(data)
                if way == 4:
                    packer = zlib.compressobj()
                    packed = packer.compress(data) + packer.flush(zlib.Z_SYNC_FLUSH)
                if way == 5:
                    packed = pick([packed + b"x", packed[:-5], b"\0" + packed, packed[:-4] + b"\0\0\xff\xff"])
                stored = record(4113, pack("<I", len(data) + (rnd() < .03)) + packed, 1)
            place = self.part(stored) if rnd() < .97 else 999
            atom = record(4035, pack("<6I", 0, 0 if rnd() < .97 else 1, number, program, place, 0))
            out.append(container(4044, atom, string("x")))
        return out

    def build(self):
        self.data = bytes(8) if rnd() < .05 else b""
        self.data = record(4000, b"") if self.data else b""
        masters = [(self.part(self.master()), whole(1, 5)) for _ in range(whole(0, 3))]
        slides, notes, listed = [], [], []
        for number in range(whole(1, 4)):
            identity = 256 + number if rnd() < .97 else 0
            outline = b"".join(text(self.links) for _ in range(pick([0, 0, 1, 2, 3])))
            atom = record(1007, bytes(12) + pack("<I", pick([0, 1, 2, 3, 4, 5])) + bytes(8))
            tail = [text(self.links)] if rnd() < .05 else []
            slide = container(1006, atom, self.drawing(outline.count(b"\xa0\x0f") + outline.count(b"\xa8\x0f")), *tail)
            place = self.part(slide) if rnd() < .97 else 900
            listed.append(record(1011, pack("<5I", place, 0, 0, identity, 0)) + outline)
            if rnd() < .5:
                body = self.drawing(0) if rnd() < .8 else text(self.links)
                note = container(1008, record(1009, pack("<II", identity if rnd() < .7 else 0, 0)), body)
                notes.append(record(1011, pack("<5I", self.part(note), 0, 0, 1, 0)))
        if rnd() < .05:
            listed.append(listed[0])
        parts = [record(1001, pack("<II", *pick([(5760, 4320), (5760, 4320), (7680, 4320), (0, 9), (200000, 9)])) + bytes(32), 0, 1)]
        links = [container(4055, record(4051, pack("<I", number)), string("name"), string(pick(LINKS))) for number in self.links]
        parts.append(container(1033, record(1034, bytes(4)), *links, *self.embedded()))
        entries = []
        for blip in self.blips:
            way = whole(0, 5)
            place = len(self.pictures)
            if way < 3:
                self.pictures += blip
            elif way == 3:
                self.pictures += art.entry(blip)
            else:
                place = 0xFFFFFFFF
            inner = blip if way > 3 and rnd() < .9 else b""
            entries.append(record(0xF007, bytes(20) + pack("<III", len(blip), 1, place) + bytes(4) + inner, 6, 2))
        parts.append(container(1035, container(0xF000, record(0xF006, bytes(16)), container(0xF001, *entries, instance=len(entries)))))
        if masters:
            parts.append(container(4080, *(record(1011, pack("<5I", place, 0, 0, identity, 0)) for place, identity in masters), instance=1))
        parts.append(container(4080, *listed, instance=0) if rnd() < .98 else b"")
        if notes:
            parts.append(container(4080, *notes, instance=2))
        if rnd() < .005:
            parts.append(container(12052, b""))
        document = self.part(container(1000, *parts))
        if rnd() < .5:
            random.shuffle(parts)
        edit = 0
        numbers = list(self.places)
        cut = whole(0, len(numbers) - 1) if rnd() < .3 else 0
        for group in filter(None, (numbers[:cut], numbers[cut:])):
            directory = len(self.data)
            entries = b"".join(pack("<II", number | 1 << 20, self.places[number]) for number in group)
            if rnd() < .7 and group == list(range(group[0], group[0] + len(group))):
                entries = pack("<I", group[0] | len(group) << 20) + b"".join(pack("<I", self.places[number]) for number in group)
            self.data += record(6002, entries if rnd() < .98 else entries[:-2])
            before, edit = edit, len(self.data)
            self.data += record(4085, pack("<IIIIIII", 256, 0, before, directory, document, 0, 0))
        user = record(4086, pack("<III", 20, 0xE391C05F if rnd() < .995 else 0xF3D1C4DF, edit if rnd() < .97 else pick([0, 7, 10 ** 8])) + bytes(12))
        streams = {"PowerPoint Document": self.data if rnd() < .98 else self.data[:whole(0, len(self.data))]}
        if rnd() < .97:
            streams["Current User"] = user
        if rnd() < .95:
            streams["Pictures"] = self.pictures
        return streams


target = pathlib.Path(sys.argv[1])
target.mkdir(parents=True, exist_ok=True)
for number in range(1500):
    (target / f"{number:04}.ppt").write_bytes(compound(Show().build()))
