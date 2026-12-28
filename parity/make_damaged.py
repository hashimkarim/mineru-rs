"""parity/make_damaged.py FOLDER SEED COUNT FILES...: PDF files with bytes that
were changed, cut out, doubled or lost, with passwords, turned pages, odd page
sizes, and pages in another order or many times."""
import io, random, sys
from pathlib import Path
from pypdf import PdfReader, PdfWriter
from pypdf.generic import FloatObject, NameObject, RectangleObject

folder, seed, count, files = Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]
folder.mkdir(parents=True, exist_ok=True)
r = random.Random(seed)


def flip(data):
    data = bytearray(data)
    for _ in range(r.choice([1, 3, 10, 50, 300])):
        data[r.randrange(len(data))] = r.randrange(256)
    return bytes(data)


def cut(data):
    return data[:r.randrange(len(data) // 3, len(data))]


def lose(data):
    at = r.randrange(len(data))
    return data[:at] + data[at + r.choice([1, 20, 300, 5000]):]


def double(data):
    at = r.randrange(len(data))
    return data[:at] + data[at:at + r.choice([1, 20, 300, 5000])] + data[at:]


def lead(data):
    return r.choice([b"\n", b"\0" * 40, b"HTTP/1.1 200 OK\r\n\r\n", b"%PDF-1.4\n" * 3, b"x" * 1100]) + data + r.choice([b"", b"\0" * 2000, b"garbage"])


def words(data):
    """Names and numbers that say how the file is built, changed."""
    old, new = r.choice([
        (b"/Length", b"/Lengtx"), (b"/FlateDecode", b"/LZWDecode"), (b"/Type", b"/Tipe"), (b"/Font", b"/Fent"),
        (b"/ToUnicode", b"/ToUnicodx"), (b"/MediaBox", b"/MediaBix"), (b"endobj", b"endobx"), (b"startxref", b"startxrex"),
        (b"/Widths", b"/Widthz"), (b"/Kids", b"/Kidz"), (b" 0 R", b" 1 R"), (b"/Encoding", b"/Encodinx"), (b"/Subtype", b"/Subtipe"),
    ])
    return data.replace(old, new, r.choice([1, 2, 5, -1]))


def rebuilt(change):
    def make(data):
        writer = PdfWriter(clone_from=PdfReader(io.BytesIO(data)))
        change(writer)
        out = io.BytesIO()
        writer.write(out)
        return out.getvalue()
    return make


def lock(writer):
    user = r.choice(["", "", "", "secret"])
    writer.encrypt(user, "owner", algorithm=r.choice(["RC4-40", "RC4-128", "AES-128", "AES-256"]))


def turn(writer):
    for page in writer.pages:
        page.rotate(r.choice([0, 90, 180, 270]))


def resize(writer):
    for page in writer.pages:
        x, y, w, h = [float(v) for v in (*page.mediabox.lower_left, page.mediabox.width, page.mediabox.height)]
        kind = r.randrange(6)
        if kind == 0:
            page.cropbox = RectangleObject([x + w * 0.2, y + h * 0.3, x + w * 0.9, y + h * 0.8])
        elif kind == 1:
            page.mediabox = RectangleObject([x - 100, y - 50, x + w + 300, y + h + 10])
        elif kind == 2:
            page.mediabox = RectangleObject([x, y, x + w, y + h * r.choice([4, 9])])
        elif kind == 3:
            page[NameObject("/UserUnit")] = FloatObject(r.choice([0.5, 2, 10]))
        elif kind == 4:
            page.scale_by(r.choice([0.1, 0.4, 3]))
        else:
            page.mediabox = RectangleObject([x + w, y + h, x, y])


def shuffle(writer):
    order = [r.randrange(len(writer.pages)) for _ in range(r.choice([1, 3, 8]))]
    for i in order:
        writer.add_page(writer.pages[i])


KINDS = [flip, flip, cut, lose, double, lead, words, words, rebuilt(lock), rebuilt(turn), rebuilt(resize), rebuilt(shuffle)]
NAMES = ["flip", "flip", "cut", "lose", "double", "lead", "words", "words", "lock", "turn", "resize", "shuffle"]
made = 0
while made < count:
    file, kind = Path(r.choice(files)), r.randrange(len(KINDS))
    try:
        data = KINDS[kind](file.read_bytes())
    except Exception as error:
        print(NAMES[kind], file.name, type(error).__name__, file=sys.stderr)
        continue
    (folder / f"{made:04}-{NAMES[kind]}.pdf").write_bytes(data)
    made += 1
