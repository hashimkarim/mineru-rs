"""Writes crates/codec/src/codepages.bin: what each code page that Python knows
by number makes of single bytes and pairs. Run it with the reference Python."""
import codecs, struct, sys, zlib

NONE, LEAD = 0xFFFF, 0xFFFE


def one(name, data):
    try:
        text = data.decode(name)
    except UnicodeDecodeError:
        return None
    assert len(text) == 1 and ord(text) < 0xFFFE, (name, data, text)
    return ord(text)


out, count = b"", 0
# Codecs without a number get one here; see `CodePage`.
NAMED = {65101: "shift_jis", 65102: "big5", 65103: "gb18030", 65104: "mac_roman", 65105: "euc_kr"}
for number in [*range(1, 65001), *NAMED]:
    name = NAMED.get(number, f"cp{number}")
    try:
        codecs.lookup(name)
    except LookupError:
        continue
    singles = [one(name, bytes([b])) for b in range(256)]
    pairs = {}
    for lead in range(256):
        if singles[lead] is None:
            row = []
            for b in range(256):
                try:
                    text = bytes([lead, b]).decode(name)
                    row.append(ord(text) if len(text) == 1 else None)
                except UnicodeDecodeError:
                    row.append(None)
            if any(v is not None for v in row):
                pairs[lead] = row
    singles = [LEAD if b in pairs else NONE if v is None else v for b, v in enumerate(singles)]
    out += struct.pack("<HB256H", number, len(pairs), *singles)
    for lead, row in pairs.items():
        out += struct.pack("<B256H", lead, *(NONE if v is None else v for v in row))
    count += 1
    print(number, codecs.lookup(name).name, len(pairs))
open(sys.argv[1], "wb").write(zlib.compress(out, 9)[2:-4])
print(count, len(out))
