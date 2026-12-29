"""parity/planes.py <parity of the port> [<file>…] (or a list as input): TIFF files that Pillow itself reads wrongly
or not at all, as docs/PORT.md says: with a plane for each colour, or with packed 32 bit
numbers whose higher byte comes first. Each is written again in the usual order without
packing, sample by sample, which both programs can read. What the port draws from the file
has to be what Python draws from the new one."""
import json, os, struct, subprocess, sys, tempfile, zlib
from pathlib import Path

HERE = Path(__file__).parent
SIZES = {1: "B", 3: "H", 4: "I"}
W, H, BITS, PACKING, OFFSETS, SAMPLES, ROWS, LENGTHS, PLANAR = 256, 257, 258, 259, 273, 277, 278, 279, 284
DROPPED = (PACKING, OFFSETS, ROWS, LENGTHS, PLANAR, 322, 323, 324, 325)


def directory(data):
    order = "<" if data[:2] == b"II" else ">"
    at, = struct.unpack_from(order + "I", data, 4)
    count, = struct.unpack_from(order + "H", data, at)
    tags = {}
    for number in range(count):
        tag, kind, length = struct.unpack_from(order + "HHI", data, at + 2 + 12 * number)
        if kind not in SIZES:
            continue
        form = f"{order}{length}{SIZES[kind]}"
        place = at + 10 + 12 * number
        if struct.calcsize(form) > 4:
            place, = struct.unpack_from(order + "I", data, place)
        tags[tag] = struct.unpack_from(form, data, place)
    return order, tags


def usual(data):
    order, tags = directory(data)
    one = lambda tag, usual: tags.get(tag, (usual,))[0]
    w, h, count, bits = one(W, 0), one(H, 0), one(SAMPLES, 1), one(BITS, 1)
    assert 317 not in tags and one(PACKING, 1) in (1, 8) and len(set(tags[BITS])) == 1 and bits % 8 == 0
    parts = [data[at:at + length] for at, length in zip(tags[OFFSETS], tags[LENGTHS])]
    samples = b"".join(zlib.decompress(part) if one(PACKING, 1) == 8 else part for part in parts)
    size = bits // 8
    assert len(samples) == w * h * count * size
    if one(PLANAR, 1) == 2:
        plane = w * h * size
        samples = b"".join(samples[at * plane + i:at * plane + i + size] for i in range(0, plane, size) for at in range(count))
    if order == ">":
        samples = b"".join(samples[i:i + size][::-1] for i in range(0, len(samples), size))
    kept = {tag: values for tag, values in tags.items() if tag not in DROPPED and tag < 700}
    kept |= {PACKING: (1,), OFFSETS: (8,), ROWS: (h,), LENGTHS: (len(samples),)}
    more, entries, end = b"", b"", 8 + len(samples) + 2 + 12 * len(kept) + 4
    for tag, values in sorted(kept.items()):
        packed = struct.pack(f"<{len(values)}I", *values)
        if len(packed) > 4:
            packed, more = struct.pack("<I", end + len(more)), more + packed
        entries += struct.pack("<HHI", tag, 4, len(values)) + packed
    return b"II*\0" + struct.pack("<I", 8 + len(samples)) + samples + struct.pack("<H", len(kept)) + entries + bytes(4) + more


def drawn(lines):
    """The pages without the name of the file and what only tells how it was packed."""
    found = [json.loads(line) for line in lines.splitlines()]
    for line in found:
        for key in [key for key in line.get("plan") or () if key.endswith("sha256")]:
            del line["plan"][key]
    return [[line.get(key) for key in ("options", "error", "plan", "pages", "page", "size", "shape", "digest")] for line in found if "kind" not in line]


def main(program, *files):
    files, equal = files or sys.stdin.read().split("\n")[:-1], 0
    with tempfile.TemporaryDirectory() as folder:
        for file in files:
            new = Path(folder, Path(file).name)
            new.write_bytes(usual(Path(file).read_bytes()))
            port = subprocess.run([program, "image", file], capture_output=True, text=True)
            python = subprocess.run([sys.executable, "-I", HERE / "run_stage.py", "image", folder, new], capture_output=True, text=True)
            results = list(Path(folder).glob("*.jsonl"))
            sides = [drawn(results[0].read_text()) if results else python.stderr, drawn(port.stdout)]
            for path in results:
                path.unlink()
            is_equal = bool(results) and port.returncode == 0 and len(sides[0]) > 1 and sides[0] == sides[1]
            equal += is_equal
            if not is_equal:
                print("DIFFERS", Path(file).name, *(f"\n   {str(side)[:400]}" for side in sides))
    print(f"{equal} of {len(files)} files equal")
    return equal != len(files) or not files


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
