"""Pictures and shapes as old Office files have them, for the made corpora."""
import io, os, pathlib, random, struct, zlib

from PIL import Image

rnd, pick, whole = random.random, random.choice, random.randint
pack = struct.pack
DRAWINGS = sorted((pathlib.Path(os.environ["MINERU_RS_DATA"]) / "made/drawings").rglob("*.?mf"))
# x/2 and x+ as MathType saves them.
OLD = bytes([3, 1, 1, 3, 0, 1, 3, 14, 0, 0, 1, 2, 131, 120, 0, 0, 1, 2, 136, 50, 0, 0, 0, 0, 0])
NEW = b"\x05\x01\x00\x06\x00DSMT6\x00\x00" + bytes([1, 0, 2, 0, 131, 120, 0, 2, 0, 130, 43, 0, 0, 0])


def native():
    """The stream `Equation Native`."""
    data = pick([OLD, NEW, NEW[:-1], b"\7\7"])
    out = pack("<HIHI", 28, 0x20000 if rnd() < .95 else 1, 0, len(data)) + bytes(16) + data
    return out if rnd() < .95 else out[:whole(0, len(out))]


def record(kind, data, instance=0, version=0, size=None):
    return pack("<HHI", version | instance << 4, kind, len(data) if size is None else size) + data


def container(kind, *parts, instance=0):
    return record(kind, b"".join(parts), instance, 15)


def drawing(suffix):
    for _ in range(50):
        path = pick(DRAWINGS)
        if path.suffix == suffix and path.stat().st_size < 30_000:
            return path.read_bytes()
    return b"\1\0\t\0" if suffix == ".wmf" else bytes(60)


def equation_picture():
    """A WMF file with a formula in its comments."""
    comment = b"AppsMFCC" + pack("<HII", 1, len(NEW), len(NEW)) + b"Design Science, Inc.\0" + NEW
    body = pack("<HHH", 0x626, 15, len(comment)) + comment
    body += bytes(len(body) % 2)
    records = pack("<I", len(body) // 2 + 2) + body + pack("<IH", 3, 0)
    return pack("<HHHIHIH", 1, 9, 0x300, 9 + len(records) // 2, 0, len(body) // 2 + 2, 0) + records


def blip():
    """The record of a picture."""
    kind = pick(["PNG", "PNG", "JPEG", "BMP", "TIFF", ".wmf", ".emf", "equation", "other"])
    sums = rnd() < .2
    if kind in ("PNG", "JPEG", "BMP", "TIFF"):
        out = io.BytesIO()
        mode = pick(["RGB", "L"] if kind == "JPEG" else ["RGB", "L", "P", "RGBA"] if kind == "PNG" else ["RGB", "L", "P"])
        image = Image.new(mode, (whole(1, 9), whole(1, 9)), tuple(whole(0, 255) for _ in mode) if len(mode) > 2 else whole(0, 255))
        image.save(out, kind)
        data = out.getvalue()
        if kind == "BMP" and rnd() < .8:
            data = data[14:]
        kinds = {"PNG": (0xF01E, 0x6E0, 0x6E1), "JPEG": (0xF01D, 0x46A, 0x46B), "BMP": (0xF01F, 0x7A8, 0x7A9), "TIFF": (0xF029, 0x6E4, 0x6E5)}
        number, one, two = kinds[kind]
        # Python reads some of these numbers differently.
        if number == 0xF01E and rnd() < .1:
            two = 1763
        return record(number, bytes(33 if sums else 17) + data, two if sums else one)
    if kind == "other":
        return record(pick([0xF01C, 0xF020, 0xF01E]), bytes(whole(0, 20)))
    data = equation_picture() if kind == "equation" else drawing(kind)
    number, one, two = (0xF01A, 0x3D4, 0x3D5) if kind == ".emf" else (0xF01B, 0x216, 0x217)
    way = whole(0, 9)
    packed = data if way == 0 else zlib.compress(data)[2:-4] if way == 1 else zlib.compress(data)
    if way == 2:
        packed = packed[:whole(0, len(packed))]
    size = pick([(whole(1, 90) * 20_000, whole(1, 90) * 20_000)] * 3 + [(0, 9), (-5, 5), (1, 1)])
    head = pack("<I4i2iIBB", len(data), 0, 0, 99, 99, *size, len(packed) if rnd() < .95 else len(packed) + 9, 0xFE if way == 0 else 0, 0xFE)
    return record(number, bytes(32 if sums else 16) + head + packed, two if sums else one)


def entry(data):
    """An entry of the store of pictures."""
    name = b"n\0a\0" if rnd() < .1 else b""
    body = pack("<BB", 6, 6) + bytes(16) + pack("<HIIIBBBB", 255, len(data), 1, 0xFFFFFFFF, 0, len(name), 0, 0) + name + data
    return record(0xF007, body if rnd() < .97 else body[:whole(0, 40)], 6, 2)


def store(blips):
    return container(0xF000, record(0xF006, bytes(16)), container(0xF001, *map(entry, blips), instance=len(blips)))


def properties(values):
    data = b"".join(pack("<HI", key, value) for key, value in values)
    return record(pick([0xF00B, 0xF00B, 0xF122]), data, len(values), 3)


def shape(number, picture, anchor, *more):
    """A shape; `anchor` is a whole record or None."""
    values = [(127, 5)] * (rnd() < .3)
    if picture is not None:
        values.append((260 | pick([0, 0x4000]), picture))
    if rnd() < .1:
        values.append((959, pick([0x20002, 2, 0x20000])))
    parts = [record(0xF00A, pack("<II", number, 0xA00), 75, 2)]
    if values:
        parts.append(properties(values))
    return container(0xF004, *parts, *([anchor] if anchor else []), *more)
