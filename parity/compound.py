"""Writes compound files (OLE) for the made corpora."""
import struct

FREE, END, FAT = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD


def compound(streams):
    """A file with these streams. A name like `a/b` is that of a stream in a
    storage."""
    small, small_table, big, sectors = b"", [], [], []

    def chain(table, count):
        first = len(table)
        table.extend(range(first + 1, first + count))
        table.append(END)
        return first

    # Each entry has a name, a kind, a child, a next one, a place and a size.
    entries = [["Root Entry", 5, FREE, FREE, END, 0]]

    def folder_of(parent, inside):
        nonlocal small
        last = None
        names = {name.split("/")[0] for name in inside}
        for name in sorted(names, key=lambda name: (len(name), name.upper())):
            index = len(entries)
            if last is None:
                entries[parent][2] = index
            else:
                entries[last][3] = index
            last = index
            if name not in inside:
                entries.append([name, 1, FREE, FREE, 0, 0])
                folder_of(index, {key[len(name) + 1:]: data for key, data in inside.items() if key.startswith(name + "/")})
                continue
            data = inside[name]
            if not data:
                first = END
            elif len(data) < 4096:
                first = chain(small_table, -(-len(data) // 64))
                small += data + bytes(-len(data) % 64)
            else:
                first = chain(big, -(-len(data) // 512))
                sectors.append(data + bytes(-len(data) % 512))
            entries.append([name, 2, FREE, FREE, first, len(data)])

    folder_of(0, streams)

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

    entries[0][4:] = root, len(small)
    folder = b"".join(entry(*item) for item in entries)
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
