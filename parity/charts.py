"""Workbooks of embedded charts, for the made corpora."""
import os, pathlib, random, struct

import olefile

rnd, pick, whole = random.random, random.choice, random.randint
pack = struct.pack
BOOKS = sorted((pathlib.Path(os.environ["MINERU_RS_DATA"]) / "made/made-xls").glob("*.xls"))
TEXTS = ["North", "a <b> & c", "Größe", "", " two  ", "1st\r\nQtr", "日本", "x"]


def record(kind, data=b""):
    return pack("<HH", kind, len(data)) + data


def text(value, wide_count):
    wide = any(ord(c) > 255 for c in value) or rnd() < .3
    data = value.encode("utf-16le" if wide else "latin-1")
    return pack("<H" if wide_count else "<B", len(value)) + bytes([wide if rnd() < .98 else 7]) + data


def graph():
    """What Microsoft Graph saves."""
    out = record(0x809, pack("<HHHH", 1664, 5 if rnd() < .97 else 6, 0, 0))
    if rnd() < .1:
        out += record(34, b"\1\0")
    for number in range(whole(0, 3)):
        out += record(1054, pack("<H", 164 + number) + text(pick(["0.0", "#,##0", "yyyy-mm-dd", "0%", '0 "kg"', ""]), True))
    out += record(10)
    out += record(0x809, pack("<HHHH", 1664, 0x8000 if rnd() < .97 else 0x20, 0, 0))
    if rnd() < .97:
        out += record(4178)
    rows, columns = whole(1, 6), whole(1, 6)
    for kind, count in (4179, rows), (4180, columns):
        if rnd() < .4:
            ranges = [sorted((whole(0, count + 1), whole(0, count + 1))) for _ in range(whole(0, 2))]
            out += record(kind, b"".join(pack("<HH", *ends) for ends in ranges) + b"\0" * (rnd() < .05))
    for row in range(rows):
        for column in range(columns):
            place = pack("<HHBH", row if rnd() < .99 else 4000, column if rnd() < .99 else 256, 0, pick([0, 0, 1, 2, 10, 14, 164, 165, 166, 900]))
            kind = whole(0, 9)
            if kind < 4 or row == 0 or column == 0:
                out += record(516, place + text(pick(TEXTS), False))
            elif kind < 8:
                out += record(3, place + pack("<d", pick([0, 1, 2.5, -3.25, 1234.567, 40000.5, 1e20, .1])))
            elif kind < 9:
                out += record(1, place)
    out += record(10)
    return out if rnd() < .97 else out[:whole(0, len(out))]


def workbook():
    """The stream of a workbook."""
    if rnd() < .5:
        return graph()
    while True:
        with olefile.OleFileIO(pick(BOOKS)) as file:
            name = next((name for name in ("Workbook", "Book") if file.exists(name)), None)
            data = file.openstream(name).read() if name else b""
        if len(data) < 60_000:
            return data
