"""compare.py REFERENCE PORT < files: compares the JSON lines of both sides.

Every value has to be equal, numbers bit by bit, and of the same kind, with the
names of an object in the same order. NUMBERS=1 takes 1 and 1.0 as equal, for
stages whose numbers are not written into any file as they are. Prints where the first
differences are. PNG files inside of texts are compared by their mode, size and
every pixel, because the two sides pack them with other libraries. SVG files
inside of texts are compared letter by letter, but for the PNG files in them.

Where Python itself stopped with an error there is nothing to compare with. Such
lines are only passed over if `python_stops.txt` names them, and never counted as equal.

Files that both sides refuse are equal too. `errors/stages.txt` says how many there have to
be in each corpus and why, so that a mistake in the setup, with which nothing can be read,
is no success. MEANT=write writes the numbers of this corpus into it.
"""
import base64, collections, fcntl, hashlib, io, json, os, re, sys

SHOWN = int(os.environ.get("SHOWN", "15"))
NUMBERS = os.environ.get("NUMBERS") == "1"


PNG = re.compile(r"(iVBORw0KGgo[A-Za-z0-9+/=]+)")
SVG = re.compile(r"data:image/svg\+xml;base64,([A-Za-z0-9+/=]+)")


def drawing(found):
    try:
        return "svg:" + PNG.sub(pixels, base64.b64decode(found[1], validate=True).decode())
    except ValueError:
        return found[0]


def pixels(found):
    """The picture as a text that says what it shows, not how it is packed."""
    from PIL import Image

    try:
        with Image.open(io.BytesIO(base64.b64decode(found[1], validate=True))) as image:
            image.load()
            palette = bytes(image.getpalette("RGBA") or b"") if image.mode == "P" else b""
            seen = hashlib.sha256(image.tobytes() + palette).hexdigest()
            return f"png:{image.mode}:{image.size}:{image.info.get('dpi')}:{seen}"
    except Exception:
        return found[0]


def differences(a, b, path=""):
    if type(a) is not type(b):
        if NUMBERS and {type(a), type(b)} == {int, float} and a == b:
            return
        yield path, a, b
    elif isinstance(a, float) and repr(a) != repr(b):
        yield path, a, b
    elif isinstance(a, dict):
        if a.keys() == b.keys() and list(a) != list(b):
            yield f"{path}.order", list(a), list(b)
        for key in list(a) + [k for k in b if k not in a]:
            if key not in a or key not in b:
                yield f"{path}.{key}", a.get(key, "(missing)"), b.get(key, "(missing)")
            else:
                yield from differences(a[key], b[key], f"{path}.{key}")
    elif isinstance(a, list):
        if len(a) != len(b):
            yield f"{path}.length", len(a), len(b)
        for i, (x, y) in enumerate(zip(a, b)):
            yield from differences(x, y, f"{path}[{i}]")
    elif a != b:
        if isinstance(a, str):
            # Drawings first, as they hold pictures themselves.
            a, b = (PNG.sub(pixels, SVG.sub(drawing, text)) for text in (a, b))
        if a != b:
            yield path, a, b


def stops(reference):
    """The lines of this stage and corpus at which Python is known to stop."""
    place = "/".join(os.path.abspath(reference).split("/")[-2:])
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "python_stops.txt")) as known:
        words = [line.split() for line in known if not line.startswith("#")]
    return {(name, int(number)) for at, name, *numbers in words if at == place for number in numbers}


def refused(line):
    """Why a file was not read, if the line says that."""
    if '"error"' not in line[:4000] or len(line) > 1_000_000:
        return None
    value = json.loads(line)
    return json.dumps(value["error"])[:60] if isinstance(value, dict) and value.get("error") else None


def meant(place, found):
    """Whether as many files are refused as `errors/stages.txt` says."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "errors/stages.txt")
    own = sorted(f"{place}\t{why}\t{count}\n" for why, count in found.items())
    with open(path, "a+") as file:
        fcntl.flock(file, fcntl.LOCK_EX)
        file.seek(0)
        listed = file.readlines()
        if os.environ.get("MEANT") == "write":
            listed = sorted([line for line in listed if line.split("\t")[0] != place] + own)
            file.truncate(0)
            file.writelines(listed)
    listed = sorted(line for line in listed if line.split("\t")[0] == place)
    if own != listed:
        print(f"files that both sides refuse: {[line.split(chr(9), 1)[1].strip() for line in own]}, but errors/stages.txt has {[line.split(chr(9), 1)[1].strip() for line in listed]}")
    return own == listed


def main():
    reference, port = sys.argv[1:]
    known, unknown, differing = stops(reference), 0, 0
    lines = equal = shown = missing = raised = 0
    kinds, refusals = collections.Counter(), collections.Counter()
    files = [line.rstrip("\n") for line in sys.stdin]
    for file in files:
        name = hashlib.md5(file.encode()).hexdigest()[:12] + ".jsonl"
        try:
            sides = [open(os.path.join(d, name), encoding="utf-8", newline="").read().split("\n") for d in (reference, port)]
            # each line ends with a break; there can be none
            sides = [side[:-1] if side[-1] == "" else side for side in sides]
        except FileNotFoundError as error:
            print("no result:", file, "in", os.path.dirname(error.filename))
            missing += 1
            continue
        if len(sides[0]) != len(sides[1]):
            print("lines:", file, len(sides[0]), len(sides[1]))
            missing += 1
        for number, (a, b) in enumerate(zip(*sides)):
            lines += 1
            if why := refused(a):
                refusals[why] += 1
            if a == b:
                equal += 1
                continue
            if '"raised"' in a and "raised" in json.loads(a):
                raised += 1
                if (os.path.basename(file), number) not in known:
                    unknown += 1
                    print(f"{os.path.basename(file)} line {number}: Python stopped here, which python_stops.txt does not say")
                continue
            found = list(differences(json.loads(a), json.loads(b)))
            if not found:
                equal += 1
                continue
            differing += 1
            for path, _, _ in found:
                kinds["".join(c for c in path if not c.isdigit())] += 1
            if shown < SHOWN:
                shown += 1
                print(f"{os.path.basename(file)} line {number}: {len(found)} differences")
                for path, x, y in found[: int(os.environ.get("DEEP", "3"))]:
                    print(f"   {path}\n      python {str(x)[:200]}\n      port   {str(y)[:200]}")
    for kind, count in kinds.most_common(12):
        print(f"{count:8} {kind}")
    if differing > shown:
        print(f"{differing - shown} more lines differ, which are not shown (SHOWN={SHOWN})")
    stopped = f", {raised} not compared as Python stopped there" if raised else ""
    print(f"{equal} of {lines} lines equal{stopped}, in {len(files)} files, {missing} files incomplete")
    is_meant = meant("/".join(os.path.abspath(reference).split("/")[-2:]), refusals)
    if refusals:
        print(f"{refusals.total()} of them say that the file cannot be read, {'as' if is_meant else 'NOT as'} errors/stages.txt has it")
    sys.exit(0 if is_meant and equal + raised == lines and not unknown and not missing and files else 1)


main()
