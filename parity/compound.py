"""Writes compound files (OLE) with a few streams, for the made corpora."""
import struct

FREE, END, FAT = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD


def compound(streams):
    """A file with these streams, all in the main folder."""
    small, small_table, big, sectors = b"", [], [], []

    def chain(table, count):
        first = len(table)
        table.extend(range(first + 1, first + count))
        table.append(END)
        return first

    entries = []
    for name, data in sorted(streams.items(), key=lambda item: (len(item[0]), item[0].upper())):
        if not data:
            entries.append((name, END, 0))
        elif len(data) < 4096:
            entries.append((name, chain(small_table, -(-len(data) // 64)), len(data)))
            small += data + bytes(-len(data) % 64)
        else:
            entries.append((name, chain(big, -(-len(data) // 512)), len(data)))
            sectors.append(data + bytes(-len(data) % 512))

    def add(data):
        if not data:
            return END
        sectors.append(data + bytes(-len(data) % 512))
        return chain(big, -(-len(data) // 512))

    root = add(small)
    table = struct.pack(f"<{len(small_table)}I", *small_table)
    table += struct.pack("<I", FREE) * (-len(small_table) % 128)
    small_first = add(table)

    def entry(name, kind, child, right, first, size):
        text = name.encode("utf-16le")
        length = len(text) + 2 if name else 0
        return (text.ljust(64, b"\0") + struct.pack("<HBBIII", length, kind, 1, FREE, right, child) + bytes(36)
                + struct.pack("<IQ", first, size))

    folder = entry("Root Entry", 5, 1 if entries else FREE, FREE, root, len(small))
    for i, (name, first, size) in enumerate(entries):
        folder += entry(name, 2, FREE, i + 2 if i + 1 < len(entries) else FREE, first, size)
    while len(folder) % 512:
        folder += entry("", 0, FREE, FREE, 0, 0)
    folder_first = add(folder)
    count = 1
    while (len(big) + count) > count * 128:
        count += 1
    fats = list(range(len(big), len(big) + count))
    big += [FAT] * count
    fat = struct.pack(f"<{len(big)}I", *big) + struct.pack("<I", FREE) * (-len(big) % 128)
    head = (b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1" + bytes(16) + struct.pack("<HHHHH", 0x3E, 3, 0xFFFE, 9, 6) + bytes(6)
            + struct.pack("<IIIIIIIII", 0, count, folder_first, 0, 4096, small_first, len(table) // 512, END, 0))
    return head + struct.pack("<109I", *(fats + [FREE] * (109 - count))) + b"".join(sectors) + fat
