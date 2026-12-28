"""Makes random WMF, EMF and EMF+ files for the corpus `drawings`, and changed
copies of real ones. make_drawings.py OUTPUT-DIR [REAL-FILES-DIR]"""
import io, math, pathlib, random, struct, sys

from PIL import Image

random.seed(5)
pick, rnd, whole = random.choice, random.random, random.randint
pack = struct.pack
TEXTS = ["Hello", "x + y = 10", "Ünïcode", "中文", "AV To", "a<b & \"c\"", "a\tb", "\x01x\n", "  ", "É 5%", "αβγ", "f'(x)"]
FONTS = ["Arial", "Times New Roman", "Courier New", "SimSun", "Symbol", "", "Calibri", "No Such Font"]
CODES = [0, 1, 2, 128, 129, 134, 136, 161, 162, 163, 177, 178, 186, 204, 222, 238, 255]
ROP2 = [13, 13, 13, 13, 13, *range(0, 18)]
ROP3 = [0x00CC0020, 0x00CC0020, 0x00CC0020, 0x008800C6, 0x00EE0086, 0x00660046, 0x00550009, 0x42, 0x00FF0062, 0x12345]


def color(): return whole(0, 0xFFFFFF)


def at(span=300): return whole(-20, span)


def dib(core=False):
    """A header with its colours, and the pixels."""
    w, h = whole(1, 24), whole(1, 24)
    depth = pick([1, 4, 8, 16, 24, 24, 32, 32])
    if core:
        depth = pick([1, 4, 8, 24])
    packing = pick([0, 0, 0, 3]) if depth in (16, 32) else 0
    line = (w * depth + 31) // 32 * 4
    bits = bytes(whole(0, 255) for _ in range(line * h)) if rnd() < .5 else bytes([whole(0, 255)]) * (line * h)
    if core:
        colors = b"".join(bytes(whole(0, 255) for _ in range(3)) for _ in range(1 << depth if depth <= 8 else 0))
        return pack("<IHHHH", 12, w, h, 1, depth) + colors, bits, w, h
    used = whole(0, 1 << depth) if depth <= 8 and rnd() < .4 else 0
    colors = b"".join(pack("<I", color()) for _ in range((used or 1 << depth) if depth <= 8 else 0))
    if packing == 3:
        colors = pack("<III", *((0xF800, 0x7E0, 0x1F) if depth == 16 else (0xFF0000, 0xFF00, 0xFF)))
    head = pack("<IiiHHIIiiII", 40, w, h if rnd() < .7 else -h, 1, depth, packing, 0, 0, 0, used, 0)
    return head + colors, bits, w, h


# --- WMF
def wmf():
    body = []

    def add(kind, data=b""):
        data += b"\0" * (len(data) % 2)
        body.append(pack("<IH", 3 + len(data) // 2, kind) + data)

    def shorts(*values): return pack(f"<{len(values)}h", *values)
    objects = 0
    if rnd() < .7:
        add(0x103, shorts(pick([1, 8, 8, 7, 2, 4])))
        add(0x20B, shorts(at(20), at(20)))
        add(0x20C, shorts(whole(50, 400) * pick([1, 1, 1, -1]), whole(50, 400)))
    for _ in range(whole(3, 40)):
        kind = whole(0, 29)
        if kind < 5:
            made = whole(0, 2)
            if made == 0:
                add(0x2FA, pack("<HhhI", pick([0, 0, 0, 1, 2, 3, 4, 5, 6]), whole(0, 9), 0, color()))
            elif made == 1:
                add(0x2FC, pack("<HIH", pick([0, 0, 0, 1, 2, 3]), color(), whole(0, 6)))
            else:
                name = pick(FONTS).encode("latin-1") + b"\0"
                add(0x2FB, pack("<5h8B", pick([-12, -20, 14, 0, -31]), pick([0, 0, 0, 9]), pick([0, 0, 0, 300, 900, -450]), 0,
                                pick([400, 700]), whole(0, 1), whole(0, 1), whole(0, 1), pick(CODES), 0, 0, 0, 0) + name)
            if rnd() < .9:
                add(0x12D, pack("<H", objects))
            objects += 1
        elif kind == 5 and objects:
            add(pick([0x12D, 0x1F0]), pack("<H", whole(0, objects - 1)))
        elif kind == 6:
            add(0x104, pack("<H", pick(ROP2)))
        elif kind == 7:
            add(pick([0x102, 0x106, 0x107]), pack("<H", whole(1, 4)))
        elif kind == 8:
            add(0x12E, pack("<H", pick([0, 1, 2, 6, 8, 24, 25, 30, 7])))
        elif kind == 9:
            add(pick([0x201, 0x209]), pack("<I", color()))
        elif kind == 10:
            add(0x1E)
        elif kind == 11:
            add(0x127, shorts(pick([-1, -1, 1, -2])))
        elif kind == 12:
            add(0x214, shorts(at(), at()))
        elif kind in (13, 14):
            add(0x213, shorts(at(), at()))
        elif kind in (15, 16):
            count = whole(2, 9)
            add(pick([0x324, 0x325]), shorts(count, *(at() for _ in range(count * 2))))
        elif kind == 17:
            counts = [whole(2, 6) for _ in range(whole(1, 4))]
            add(0x538, shorts(len(counts), *counts, *(at() for _ in range(sum(counts) * 2))))
        elif kind == 18:
            add(pick([0x418, 0x41B, 0x415, 0x416]), shorts(at(), at(), at(), at()))
        elif kind == 19:
            add(pick([0x418, 0x41B]), shorts(at(), at(), at(), at()))
        elif kind == 20:
            add(0x61C, shorts(whole(-5, 60), whole(0, 60), at(), at(), at(), at()))
        elif kind == 21:
            add(pick([0x817, 0x81A, 0x830]), shorts(*(at() for _ in range(8))))
        elif kind == 22:
            add(0x41F, pack("<Ihh", color(), at(), at()))
        elif kind == 23:
            text = pick(TEXTS).encode(pick(["utf-8", "gb18030"]))
            text += b"\0" * (len(text) % 2)
            add(0x521, pack("<H", len(text)) + text + shorts(at(), at()))
        elif kind in (24, 25, 26):
            text = pick(TEXTS).encode(pick(["utf-8", "gb18030"]))
            options = pick([0, 0, 2, 4, 6])
            data = pack("<hhHH", at(), at(), len(text), options)
            if options:
                data += shorts(at(), at(), at(), at())
            data += text + b"\0" * (len(text) % 2)
            if rnd() < .5:
                data += shorts(*(whole(2, 20) for _ in text))
            add(0xA32, data)
        elif kind in (27, 28):
            head, bits, w, h = dib(rnd() < .2)
            source = (h, w, 0, 0) if rnd() < .6 else (whole(-h, h + 4), whole(-w, w + 4), whole(-3, h), whole(-3, w))
            add(0xF43, pack("<IH", pick(ROP3), 0) + shorts(*source, whole(-80, 200), whole(-80, 200), at(), at()) + head + bits)
        else:
            add(pick([0x20D, 0x20E, 0x20F, 0x211, 0x35, 0x999]), shorts(at(60), at(60)))
    body.append(pack("<IH", 3, 0))
    data = b"".join(body)
    head = pack("<HHHIHIH", 1, 9, 0x300, (18 + len(data)) // 2, objects, max(map(len, body)) // 2, 0)
    if rnd() < .8:
        place = pack("<IHhhhhHI", 0x9AC6CDD7, 0, at(20), at(20), whole(100, 700), whole(100, 700), pick([96, 144, 576, 300]), 0)
        total = 0
        for (v,) in struct.iter_unpack("<H", place):
            total ^= v
        head = place + pack("<H", total) + head
    return head + data


# --- EMF
class Emf:
    def __init__(self):
        self.records, self.objects = [], 0

    def add(self, kind, data=b""):
        data += b"\0" * (-len(data) % 4)
        self.records.append(pack("<II", kind, 8 + len(data)) + data)

    def ints(self, kind, *values): self.add(kind, pack(f"<{len(values)}i", *values))

    def step(self):
        add, ints, kind = self.add, self.ints, whole(0, 37)
        box = lambda: (at(), at(), at(), at())
        if kind < 5:
            self.objects += 1
            number, made = self.objects, whole(0, 3)
            if made == 0:
                add(38, pack("<IIiiI", number, pick([0, 0, 1, 2, 3, 4, 5]), whole(0, 9), 0, color()))
            elif made == 1:
                add(39, pack("<IIII", number, pick([0, 0, 0, 1, 2, 3]), color(), whole(0, 6)))
            elif made == 2:
                name = pick(FONTS).encode("utf-16-le")
                add(82, pack("<I5i8B", number, pick([-12, -20, 14, 0, -31]), pick([0, 0, 0, 9]), pick([0, 0, 0, 300, 900]), 0,
                             pick([400, 700]), whole(0, 1), whole(0, 1), whole(0, 1), pick(CODES), 0, 0, 0, 0) + name.ljust(64, b"\0"))
            else:
                style = pick([0, 0x10000]) | pick([0, 0x100, 0x200]) | pick([0, 0x1000, 0x2000]) | pick([0, 1, 2, 7, 7])
                dashes = [whole(0, 12) for _ in range(whole(1, 4))] if style & 15 == 7 else []
                add(95, pack("<IIIIIIIIIII", number, 0, 0, 0, 0, style, whole(0, 20), 0, color(), 0, len(dashes)) + pack(f"<{len(dashes)}I", *dashes))
            ints(37, number)
        elif kind == 5:
            ints(37, pick([-2147483648 + whole(0, 20), whole(1, max(self.objects, 1))]))
        elif kind == 6:
            ints(pick([20, 40]), pick(ROP2))
        elif kind == 7:
            ints(pick([18, 19, 21, 57]), whole(1, 4))
        elif kind == 8:
            ints(22, pick([0, 1, 2, 6, 8, 24, 25, 30, 7]))
        elif kind == 9:
            ints(pick([24, 25, 120, 121]), color())
        elif kind == 10:
            ints(33) if rnd() < .6 else ints(34, pick([-1, -1, 1]))
        elif kind == 11:
            ints(27, at(), at())
        elif kind in (12, 13):
            ints(54, at(), at())
        elif kind in (14, 15):
            curve = pick([2, 5])
            count = whole(1, 4) * 3 + (curve == 2) if rnd() < .4 else whole(2, 8)
            which = curve if count % 3 == (curve == 2) and rnd() < .7 else pick([3, 4, 6])
            short = rnd() < .5
            data = pack("<4iI", 0, 0, 0, 0, count) + b"".join(pack("<hh" if short else "<ii", at(), at()) for _ in range(count))
            add(which + 83 if short else which, data)
        elif kind == 16:
            counts, short = [whole(2, 6) for _ in range(whole(1, 4))], rnd() < .5
            data = pack("<4iII", 0, 0, 0, 0, len(counts), sum(counts)) + pack(f"<{len(counts)}I", *counts)
            add(pick([7, 8]) + 83 * short, data + b"".join(pack("<hh" if short else "<ii", at(), at()) for _ in range(sum(counts))))
        elif kind in (17, 18):
            ints(pick([42, 43]), *box())
        elif kind == 19:
            ints(44, *box(), whole(0, 60), whole(0, 60))
        elif kind == 20:
            ints(pick([45, 46, 47, 55]), *box(), *box())
        elif kind == 21:
            add(41, pack("<iiIff", at(), at(), whole(1, 90), whole(-400, 400), whole(-400, 400)))
        elif kind == 22:
            ints(15, at(), at(), color())
        elif kind == 23:
            ints(pick([29, 30]), *box())
        elif kind == 24:
            count = whole(1, 4)
            rects = b"".join(pack("<4i", *box()) for _ in range(count))
            add(75, pack("<II", 32 + len(rects), whole(1, 5)) + pack("<IIII4i", 32, 1, count, len(rects), 0, 0, 0, 0) + rects)
        elif kind == 25:
            ints(26, 0, 0) if rnd() < .3 else ints(28)
        elif kind in (26, 27):
            turn, size = rnd() * 6.28, pick([1, 1, 0.5, 2.25])
            values = [size * math.cos(turn), size * math.sin(turn), -size * math.sin(turn), size * math.cos(turn), at(90), at(90)]
            if rnd() < .5:
                values = [size, 0, 0, pick([1, -1, 1.5]), at(50), at(50)]
            data = pack("<6f", *values)
            add(35, data) if rnd() < .5 else add(36, data + pack("<I", whole(1, 4)))
        elif kind == 28:
            ints(59)
            for _ in range(whole(1, 5)):
                pick([lambda: ints(27, at(), at()), lambda: ints(54, at(), at()), lambda: ints(61), lambda: ints(43, *box()), lambda: ints(42, *box())])()
            ints(60)
            ints(67, whole(1, 5)) if rnd() < .3 else ints(pick([62, 63, 64]), 0, 0, 0, 0)
        elif kind in (29, 30, 31):
            wide, text = rnd() < .7, pick(TEXTS)
            raw = text.encode("utf-16-le") if wide else text.encode("latin-1", "replace")
            count = len(raw) // 2 if wide else len(raw)
            options = pick([0, 0, 0, 2, 4, 6, 0x10, 0x2000])
            padded = raw + b"\0" * (-len(raw) % 4)
            steps = pack(f"<{count * (2 if options & 0x2000 else 1)}i", *(whole(-2, 20) for _ in range(count * (2 if options & 0x2000 else 1))))
            has_steps = rnd() < .6
            data = pack("<4iIff", 0, 0, 0, 0, 1, 1, 1) + pack("<iiIII4iI", at(), at(), count, 76, options, *box(), 76 + len(padded) if has_steps else 0)
            add(84 if wide else 83, data + padded + (steps if has_steps else b""))
        elif kind in (32, 33, 34):
            head, bits, w, h = dib()
            which = pick([76, 77, 80, 81, 114])
            source = (0, 0, w, h) if rnd() < .6 else (whole(-3, w), whole(-3, h), whole(-w, w + 4), whole(-h, h + 4))
            to = (at(), at(), whole(-80, 200), whole(-80, 200))
            if which == 80:
                fixed = pack("<4i", 0, 0, 0, 0) + pack("<6i", *to[:2], *source) + pack("<IIIIIII", 76, len(head), 76 + len(head), len(bits), 0, 0, 0)
            elif which == 81:
                fixed = pack("<4i", 0, 0, 0, 0) + pack("<6i", *to[:2], *source) + pack("<IIIIIIii", 80, len(head), 80 + len(head), len(bits), 0, pick(ROP3), *to[2:])
            else:
                rop = pack("<BBBB", 0, 0, pick([255, 255, 100]), whole(0, 1)) if which == 114 else pack("<I", pick(ROP3))
                start = 100 if which == 76 else 108
                fixed = pack("<4i4i", 0, 0, 0, 0, *to) + rop + pack("<ii6fII", *source[:2], 1, 0, 0, 1, 0, 0, 0, 0)
                fixed += pack("<IIII", start, len(head), start + len(head), len(bits)) + (b"" if which == 76 else pack("<ii", *source[2:]))
            add(which, fixed + head + bits)
        elif kind == 35:
            ints(17, pick([1, 1, 8, 8, 7, 2]))
        elif kind == 36:
            ints(pick([9, 11]), whole(50, 400), whole(50, 400))
            ints(pick([10, 12]), at(30), at(30))
        else:
            ints(pick([31, 32]), whole(1, 3), whole(1, 3), whole(1, 3), whole(1, 3)) if rnd() < .5 else ints(pick([58, 53, 105]), 3)

    def build(self):
        self.ints(14, 0, 0, 20)
        body = b"".join(self.records)
        head = pack("<II4i4iIIIIHHIII4i", 1, 88, *pick([(0, 0, 300, 300), (0, 0, 0, 0), (-10, 5, 250, 220)]), 0, 0, pick([0, 5000, 9000]), pick([4000, 7000]),
                    0x464D4520, 0x10000, 88 + len(body), len(self.records) + 1, self.objects + 1, 0, 0, 0, 0, 1920, 1080, 508, 286)
        return head + body


def emf():
    out = Emf()
    if rnd() < .5:
        out.ints(17, 8), out.ints(9, whole(100, 600), whole(100, 600)), out.ints(11, whole(100, 400), whole(100, 400))
    for _ in range(whole(3, 40)):
        out.step()
    return out.build()


# --- EMF+
VERSION = pack("<I", 0xDBC01002)


def plus():
    out, items, known = Emf(), [], {}

    def item(kind, flags=0, data=b""):
        size = len(data)
        data += b"\0" * (-size % 4)
        items.append(pack("<HHII", kind, flags, 12 + len(data), size) + data)

    def close():
        if items:
            out.add(70, pack("<I", 4 + sum(map(len, items))) + b"EMF+" + b"".join(items))
            items.clear()

    def argb(): return pick([0xFF, 0xFF, 0xFF, 0x80, 0]) << 24 | color()

    def brush():
        kind = pick([0, 0, 0, 0, 1, 3, 4, 2])
        rest = {0: pack("<I", argb()), 1: pack("<III", 3, argb(), argb()), 3: pack("<IiIffI", 0, 0, argb(), 1, 2, 1) + pack("<I", argb()),
                4: pack("<II4fIIII", 0, 0, 0, 0, 9, 9, argb(), argb(), 0, 0), 2: b""}[kind]
        return VERSION + pack("<I", kind) + rest

    def pen():
        flags, rest = 0, b""
        for bit, make in ((1, lambda: pack("<I", whole(0, 3))), (2, lambda: pack("<I", whole(0, 3))), (3, lambda: pack("<I", whole(0, 3))),
                          (4, lambda: pack("<f", whole(0, 12))), (5, lambda: pack("<I", whole(0, 5))),
                          (8, lambda: pack("<Iff", 2, whole(1, 6), whole(1, 4))), (9, lambda: pack("<I", 0))):
            if rnd() < .25:
                flags |= 1 << bit
                rest += make()
        return VERSION + pack("<IIIf", 0, flags, pick([0, 1, 2, 2, 3]), pick([0, 1, 2.5, 9])) + rest + brush()

    def points(count, flags):
        if flags & 0x4000:
            return b"".join(pack("<hh", at(), at()) for _ in range(count))
        return b"".join(pack("<ff", at() + rnd(), at() + rnd()) for _ in range(count))

    def path():
        kinds = []
        for _ in range(whole(1, 3)):
            kinds.append(0)
            for _ in range(whole(1, 4)):
                kinds += [1] if rnd() < .6 else [3, 3, 3]
            if rnd() < .7:
                kinds[-1] |= 128
        flags = pick([0, 0x4000])
        return VERSION + pack("<II", len(kinds), flags) + points(len(kinds), flags) + bytes(kinds)

    def picture():
        w, h = whole(1, 20), whole(1, 20)
        if rnd() < .4:
            mode = pick(["RGB", "RGBA", "L", "P", "LA", "1"])
            size = (w * h + 7) // 8 if mode == "1" else w * h * len(Image.new(mode, (1, 1)).getbands())
            image = Image.new(mode, (w, h))
            if mode != "1":
                image = Image.frombytes(mode, (w, h), bytes(whole(0, 255) for _ in range(size)))
            if mode == "P":
                image.putpalette(bytes(whole(0, 255) for _ in range(768)))
            file = io.BytesIO()
            image.save(file, pick(["PNG", "PNG", "JPEG"]) if mode in ("RGB", "L") else "PNG")
            return VERSION + pack("<IiiiII", 1, w, h, 0, 0, 1) + file.getvalue()
        form, size = pick([(0x21808, 3), (0x22009, 4), (0x26200A, 4), (0xE200B, 4)])
        line = (w * size + 3) // 4 * 4
        return VERSION + pack("<IiiiII", 1, w, h, line, form, 0) + bytes(whole(0, 255) for _ in range(line * h))

    def font():
        name = pick(FONTS)
        return VERSION + pack("<fIIII", pick([10, 14.5, 24]), pick([0, 2, 2, 3]), whole(0, 15), 0, len(name)) + name.encode("utf-16-le")

    def form():
        return VERSION + pack("<IIII", pick([0, 0x4000, 0x4000, 2]), 0, whole(0, 2), whole(0, 2)) + b"\0" * 16 + pack("<fffIII", 0, 0, 1, 0, 0, 0)

    def define(kind):
        place = whole(0, 5) + kind * 6
        known.setdefault(kind, []).append(place)
        data = {1: brush, 2: pen, 3: path, 5: picture, 6: font, 7: form}[kind]()
        if rnd() < .1 and len(data) > 8:
            half = len(data) // 8 * 4
            item(0x4008, 0x8000 | kind << 8 | place, pack("<I", len(data)) + data[:half])
            item(0x4008, kind << 8 | place, data[half:])
        else:
            item(0x4008, kind << 8 | place, data)
        return place

    def use(kind): return pick(known[kind]) if kind in known and rnd() < .6 else define(kind)

    def ink():
        if rnd() < .5:
            return 0x8000, pack("<I", argb())
        return 0, pack("<I", use(1))

    item(0x4001, 0, VERSION + pack("<III", 1, pick([96, 96, 200]), pick([96, 96, 200])))
    saved = []
    for _ in range(whole(3, 30)):
        kind = whole(0, 24)
        short = pick([0, 0x4000])
        rect = lambda: pack("<4h", at(), at(), whole(-20, 120), whole(-20, 120)) if short else pack("<4f", at() + .5, at(), whole(-20, 120), whole(1, 120))
        if kind == 0:
            flags, data = ink()
            count = whole(1, 3)
            item(0x400A, flags | short, data + pack("<I", count) + b"".join(rect() for _ in range(count)))
        elif kind == 1:
            count = whole(1, 3)
            item(0x400B, use(2) | short, pack("<I", count) + b"".join(rect() for _ in range(count)))
        elif kind == 2:
            flags, data = ink()
            count = whole(3, 7)
            item(0x400C, flags | short, data + pack("<I", count) + points(count, short))
        elif kind == 3:
            count = whole(2, 7)
            item(0x400D, use(2) | short | pick([0, 0x2000]), pack("<I", count) + points(count, short))
        elif kind == 4:
            flags, data = ink()
            item(0x400E, flags | short, data + rect())
        elif kind == 5:
            item(0x400F, use(2) | short, rect())
        elif kind == 6:
            flags, data = ink()
            item(0x4010, flags | short, data + pack("<ff", whole(-400, 400), whole(-400, 400)) + rect())
        elif kind == 7:
            item(pick([0x4011, 0x4012]), use(2) | short, pack("<ff", whole(-400, 400), whole(-400, 400)) + rect())
        elif kind in (8, 9):
            place = use(3)
            flags, data = ink()
            item(0x4014, flags | place, data)
        elif kind in (10, 11):
            item(0x4015, use(3), pack("<I", use(2)))
        elif kind == 12:
            count = whole(1, 3) * 3 + 1
            item(0x4019, use(2) | short, pack("<I", count) + points(count, short))
        elif kind in (13, 14):
            place = use(5)
            source = pack("<4f", 0, 0, 20, 20) if rnd() < .5 else pack("<4f", whole(-3, 5) + .3, whole(-3, 5), whole(-9, 20), whole(1, 20))
            if rnd() < .5:
                item(0x401A, place | short, pack("<iI", -1, 2) + source + rect())
            else:
                item(0x401B, place | short, pack("<iI", -1, 2) + source + pack("<I", 3) + points(3, short))
        elif kind in (15, 16):
            place, layout = use(6), use(7) if rnd() < .7 else 0xFFFFFFFF
            flags, data = ink()
            text = pick([*TEXTS, "two\r\nlines", "a\nb\nc"])
            box = pack("<4f", at(), at(), pick([0, 100, 200]), pick([0, 50, 90]))
            item(0x401C, flags | place, data + pack("<II", layout, len(text)) + box + text.encode("utf-16-le"))
        elif kind == 17:
            place = use(6)
            flags, data = ink()
            text, options, turned = pick(TEXTS), pick([1, 1, 5, 5, 0, 3]), whole(0, 1)
            data += pack("<III", options, turned, len(text)) + text.encode("utf-16-le")
            data += points(1 if options & 4 else len(text), 0) + (pack("<6f", 1, .5, -.5, 1, 3, 4) if turned else b"")
            item(0x4036, flags | place, data)
        elif kind == 18:
            pick([lambda: item(0x402B), lambda: item(0x402D, pick([0, 0x2000]), pack("<ff", at(60), at(60))),
                  lambda: item(0x402E, pick([0, 0x2000]), pack("<ff", pick([.5, 1.5, -1]), pick([.75, 2]))),
                  lambda: item(0x402F, pick([0, 0x2000]), pack("<f", whole(-180, 180))),
                  lambda: item(0x402A, 0, pack("<6f", 1, .2, -.1, .9, 10, 5)), lambda: item(0x402C, 0, pack("<6f", 1, 0, .3, 1, 0, 0))])()
        elif kind == 19:
            item(0x4030, pick([1, 2, 2, 3, 6]), pack("<f", pick([1, 1, .5])))
        elif kind == 20:
            index = whole(1, 9)
            if saved and rnd() < .5:
                which, index = saved.pop()
                item(which, 0, pack("<I", index))
            elif rnd() < .5:
                item(0x4025, 0, pack("<I", index)), saved.append((0x4026, index))
            elif rnd() < .5:
                item(0x4028, 0, pack("<I", index)), saved.append((0x4029, index))
            else:
                item(0x4027, 2, pack("<8fI", 10, 10, 200, 150, 0, 0, 100, pick([100, 150]), index)), saved.append((0x4029, index))
        elif kind == 21:
            mode = pick([0, 1, 1, 2, 3, 4, 5]) << 8
            pick([lambda: item(0x4031), lambda: item(0x4032, mode, pack("<4f", at(100), at(100), 150, 150)),
                  lambda: item(0x4033, mode | use(3)), lambda: item(0x4035, 0, pack("<ff", at(20), at(20)))])()
        elif kind == 22 and rnd() < .3:
            item(0x4009, 0, pack("<I", argb()))
        elif kind == 23:
            item(0x4004), close()
            for _ in range(whole(1, 6)):
                out.step()
        else:
            item(pick([0x401E, 0x401F, 0x4020, 0x4021, 0x4022, 0x4003]), 1)
        if rnd() < .2:
            close()
    item(0x4002), close()
    return out.build()


folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
for number in range(1200):
    kind, make = (("wmf", wmf), ("emf", emf), ("emf", plus))[number % 3]
    (folder / f"made-{number:04}.{kind}").write_bytes(make())
for path in sorted(pathlib.Path(sys.argv[2]).iterdir()) if len(sys.argv) > 2 else []:
    data = path.read_bytes()
    if len(data) > 200_000:
        continue
    for number in range(4):
        changed = bytearray(data)
        for _ in range(whole(1, 12)):
            place = whole(40, len(changed) - 1)
            changed[place] = pick([0, 1, 255, whole(0, 255), changed[place] ^ 1 << whole(0, 7)])
        (folder / f"{path.stem}-{number}{path.suffix}").write_bytes(changed[: whole(100, len(changed))] if number == 3 else changed)
