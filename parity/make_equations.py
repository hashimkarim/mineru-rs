"""Makes the corpus `equations`: random formulas of Word and MathType with
random damage, and those of real files.
make_equations.py OUTPUT-DIR OFFICE-FOLDER..."""
import json, pathlib, random, re, struct, sys, zipfile
from xml.sax.saxutils import escape, quoteattr
from docvortex.analyzers.native.office.equation import latex_dict, mtef, mtef_v5

random.seed(5)
rnd, pick = random.random, random.choice
M = "http://schemas.openxmlformats.org/officeDocument/2006/math"
W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
WORD = "http://schemas.microsoft.com/office/word/2003/wordml"

# Everything that a table knows, and some characters that none does.
known = [k for t in (latex_dict.CHR, latex_dict.CHR_BO, latex_dict.T) for k in t if isinstance(k, str)]
CHARS = [*known, *map(chr, range(0x20, 0x7f)), *map(chr, range(0xa0, 0x600)), *map(chr, range(0x2000, 0x2c00)),
         *map(chr, range(0x1d400, 0x1d800)), "中", "😀", "\ufb01", "é", "\u0301"]
PLAIN = list("abcxyz0123456789+-=()[]{}|\\_^#&$%~ ,.'\"")
FUNCS = [k for k in latex_dict.FUNC]


def val(name, values):
    """A property that is there, empty, or missing."""
    kind = rnd()
    if kind < .2: return ""
    if kind < .25: return f"<m:{name}/>"
    return f"<m:{name} m:val={quoteattr(pick(values))}/>"


def run():
    kind = rnd()
    if kind < .15: text = pick(FUNCS)
    elif kind < .6: text = "".join(pick(PLAIN) for _ in range(random.randint(1, 5)))
    else: text = "".join(pick(CHARS) for _ in range(random.randint(0, 4)))
    pr = pick(["", "", "", "<m:rPr><m:sty m:val=\"p\"/></m:rPr>", "<m:rPr><m:nor/></m:rPr>", "<w:rPr><w:i/></w:rPr>", "<m:rPr><m:brk/></m:rPr>"])
    if rnd() < .05: pr += "<m:t/>"
    text = "".join(c for c in text if c == "\t" or c >= " ")
    return f"<m:r>{pr}<m:t xml:space=\"preserve\">{escape(text)}</m:t></m:r>"


def arg(tag, depth):
    if rnd() < .03: return ""
    if rnd() < .05: return f"<m:{tag}/>"
    pr = pick(["", "", "", "<m:argPr/>", "<m:ctrlPr/>"])
    return f"<m:{tag}>{pr}{content(depth + 1)}</m:{tag}>"


def pr(tag, inner):
    return "" if rnd() < .08 else f"<m:{tag}>{inner}{pick(['', '', '<m:ctrlPr><w:rPr/></m:ctrlPr>', '<m:brk/>'])}</m:{tag}>"


def thing(depth):
    if depth > 4 or rnd() < .45: return run()
    a = lambda tag: arg(tag, depth)
    marks = known + ["(", ")", "[", "", " ", "{", "‖", "∥", "⟨", "⟩", "|", "x", "xy"]
    match random.randrange(21):
        case 0: return f"<m:acc>{pr('accPr', val('chr', list(latex_dict.CHR) + ['x']))}{a('e')}</m:acc>"
        case 1: return f"<m:bar>{pr('barPr', val('pos', ['top', 'bot', 'x']))}{a('e')}</m:bar>"
        case 2 | 3: return f"<m:d>{pr('dPr', val('begChr', marks) + val('sepChr', marks) + val('endChr', marks))}{a('e')}{a('e') if rnd() < .3 else ''}</m:d>"
        case 4 | 5: return f"<m:f>{pr('fPr', val('type', ['bar', 'skw', 'noBar', 'lin', 'x']))}{a('num')}{a('den')}</m:f>"
        case 6: return f"<m:func>{pr('funcPr', '')}{a('fName')}{a('e')}</m:func>"
        case 7: return f"<m:groupChr>{pr('groupChrPr', val('chr', list(latex_dict.CHR) + ['x']) + val('pos', ['top']))}{a('e')}</m:groupChr>"
        case 8: return f"<m:rad>{pr('radPr', '')}{a('deg')}{a('e')}</m:rad>"
        case 9:
            tag = pick(["", "", "<m:r><m:t>#(1)</m:t></m:r>", "<m:r><m:t># (2.a) </m:t></m:r>"])
            return f"<m:eqArr>{pr('eqArrPr', '')}{''.join(a('e') for _ in range(random.randint(0, 3)))}{'<m:e>' + run() + tag + '</m:e>' if tag else ''}</m:eqArr>"
        case 10 | 11:
            t = pick(["limLow", "limUpp"])
            base = pick([a("e"), a("e"), f"<m:e><m:r><m:t>{pick(['lim', 'max', 'min', 'sup'])}</m:t></m:r></m:e>"])
            lim = pick([a("lim"), a("lim"), f"<m:lim><m:r><m:t>{escape(pick(list(latex_dict.CHR)))}</m:t></m:r></m:lim>"])
            return f"<m:{t}>{pr(t + 'Pr', '')}{base}{lim}</m:{t}>"
        case 12 | 13:
            rows = "".join(f"<m:mr>{''.join(a('e') for _ in range(random.randint(0, 3)))}</m:mr>" for _ in range(random.randint(0, 3)))
            return f"<m:m>{pr('mPr', '')}{rows}</m:m>"
        case 14 | 15: return f"<m:nary>{pr('naryPr', val('chr', list(latex_dict.CHR_BO) + ['x']) + val('limLoc', ['undOvr']))}{a('sub')}{a('sup')}{a('e')}</m:nary>"
        case 16: return f"<m:sSub>{pr('sSubPr', '')}{a('e')}{a('sub')}</m:sSub>"
        case 17: return f"<m:sSup>{pr('sSupPr', '')}{a('e')}{a('sup')}</m:sSup>"
        case 18: return f"<m:sSubSup>{pr('sSubSupPr', '')}{a('e')}{a('sub')}{a('sup')}</m:sSubSup>"
        case 19: return pick(["<m:sPre>{}</m:sPre>", "<m:box>{}</m:box>", "<m:borderBox>{}</m:borderBox>", "<m:phant>{}</m:phant>", "<w:ins>{}</w:ins>"]).format(a("e") + a("sub"))
        case 20: return pick(["<w:bookmarkStart/>", "<m:unknown/>", "text", "<!--c-->" if rnd() < .2 else "", "<m:t>a</m:t>"])


def content(depth):
    return "".join(thing(depth) for _ in range(pick([0, 1, 1, 1, 2, 2, 3])))


def omml():
    # Whole formulas are short enough that most of them can be read.
    return f'<m:oMath xmlns:m="{M}" xmlns:w="{W}">{content(pick([1, 2, 3, 4]))}{thing(3)}</m:oMath>'


def saved():
    p = f"<m:oMathPara>{'<m:oMathParaPr/>' if rnd() < .5 else ''}<m:oMath>{content(3)}{run()}</m:oMath></m:oMathPara>"
    match random.randrange(12):
        case 0: p += p
        case 1: p = p.replace("<m:oMathPara>", "").replace("</m:oMathPara>", "")
        case 2: p += f"</w:p><w:p>{'<w:r/>'}"
        case 3: p += "<w:pict/>"
        case 4: p += "<!-- -->"
        case 5: p = p.replace("</m:oMath>", "", 1)
    head = pick(['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<?mso-application progid="Word.Document"?>', "", "<!DOCTYPE a>" if rnd() < .3 else "", '<?xml version="1.0"?>'])
    root = "wordDocument" if rnd() < .95 else "document"
    return f'{head}<w:{root} xmlns:w="{WORD}" xmlns:m="{M}"><w:body><w:p>{p}</w:p></w:body></w:{root}>'


# MathType
def u8(*v): return bytes(v)
def u16(v): return struct.pack("<H", v & 0xffff)


CODES = [ord(c) for c in known if len(c) == 1 and ord(c) < 0xffff] + list(range(0x20, 0x180)) + [ord(c) for c in mtef._CHAR_LATEX if ord(c[0]) < 0xffff] + list(range(0x2100, 0x2300))
PRIVATE = list(mtef_v5._MTCODE_PUA_TO_LATEX) + [0xF000 + i for i in (0, 25, 26, 51, 52, 0x80, 0x99, 0x9a, 0x100, 0x119)] + [0xE000]
def nudge(): return pick([u8(3, 4), u8(0x80, 0x80) + u16(3) + u16(4)])


class Old:
    """Version 3."""
    def char(s):
        embell = u8(*(b for _ in range(random.randint(0, 2)) for b in (6, random.randint(0, 20))), 0) if rnd() < .15 else b""
        face = 128 + random.randint(1, 12) if rnd() < .95 else random.randint(0, 255)
        return u8(2 | (0x20 if embell else 0)) + u8(face) + u16(pick(CODES if rnd() < .4 else range(48, 123))) + embell
    def line(s, depth):
        if rnd() < .1: return u8(0x11)
        return u8(1) + s.items(depth + 1) + u8(0)
    def items(s, depth):
        return b"".join(s.item(depth) for _ in range(pick([0, 1, 1, 2, 3])))
    def meta(s):
        return pick([u8(8, 1, 0) + b"Times\0", u8(9, 100, 1) + u16(3), u8(9, 101) + u16(3), u8(9, 3, 4), u8(10), u8(12), u8(7, 1, 0) + u16(5)])
    def item(s, depth):
        if depth > 4 or rnd() < .5: return s.char()
        match random.randrange(8):
            case 0: return s.meta()
            case 1: return u8(4, 1, 1) + b"".join(s.line(depth) for _ in range(random.randint(0, 3))) + u8(0)
            case 2:
                rows, cols = random.randint(1, 3), random.randint(1, 3)
                bits = bytes((2 * (rows + 1) + 7) // 8 + (2 * (cols + 1) + 7) // 8)
                return u8(5, 1, 1, 1, rows, cols) + bits + b"".join(s.line(depth) for _ in range(rows * cols)) + (u8(0) if rnd() < .9 else b"")
            case 3: return s.line(depth)
            case _:
                slots = b"".join(s.line(depth) if rnd() < .9 else s.char() for _ in range(pick([1, 2, 2, 3, 3, 4])))
                return u8(3, random.randint(0, 49 if rnd() < .95 else 255), pick([0, 0, 0, 1, 1, 2, 3]), 0) + slots + u8(0)
    def formula(s):
        return u8(3, 1, 1, 3, 0) + (s.meta() if rnd() < .5 else b"") + u8(1) + s.items(0) + s.char() + u8(0, 0)


class New(Old):
    """Version 5."""
    VARIATIONS = {**{i: (0, 1, 2, 3) for i in range(9)}, 9: (0, 1, 2, 3, 0x10, 0x20, 0x31), 10: (0, 1), 11: range(8), 14: range(64),
                  **{i: range(0, 0x120, 7) for i in range(15, 23)}, 30: range(4), 31: range(16), 36: range(8), 37: (0, 0x1e)}
    def char(s):
        options, tail = 0, b""
        if rnd() < .15:
            options |= 1; tail = b"".join(u8(6, 0, random.randint(2, 37)) for _ in range(random.randint(0, 2))) + u8(0)
        if rnd() < .1: options |= 2
        face = u8(128 + pick([1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 22, 23, 24, 25, 1, 2])) if rnd() < .97 else u8(random.randint(120, 140))
        if rnd() < .15:
            options |= 0x20
            if rnd() < .7: options |= 4; body = u8(random.randint(0x20, 0xff))
            else: options |= 0x10; body = u16(pick(CODES))
        else:
            body = u16(pick(PRIVATE) if rnd() < .05 else pick(CODES if rnd() < .4 else range(48, 123)))
        move = b""
        if rnd() < .05: options |= 8; move = nudge()
        return u8(2, options) + move + face + body + tail
    def line(s, depth):
        if rnd() < .1: return u8(1, 1)
        return u8(1, 0) + s.items(depth + 1) + u8(0)
    def meta(s):
        return pick([u8(9, 100, 1) + u16(3), u8(9, 101) + u16(3), u8(9, 3, 4), u8(10), u8(12), u8(7, 1, 0) + u16(5), u8(15, 1), u8(100, 2, 1, 1)])
    def item(s, depth):
        if depth > 4 or rnd() < .5:
            if rnd() < .1:
                face, start = pick([(1, 0), (12, 0), (2, 2)]), 0
                return b"".join(u8(2, face[1] if i == 0 else 0, 128 + face[0]) + u16(pick([*b"sincolmaxargdet {}\\_#"])) for i in range(random.randint(1, 5)))
            return s.char()
        match random.randrange(8):
            case 0: return s.meta()
            case 1: return u8(4, 0, random.randint(1, 5), random.randint(0, 4)) + b"".join(s.line(depth) for _ in range(random.randint(0, 3))) + u8(0)
            case 2:
                rows, cols = random.randint(1, 3), random.randint(1, 3)
                bits = bytes((2 * (rows + 1) + 7) // 8 + (2 * (cols + 1) + 7) // 8)
                return u8(5, 0, 1, 1, 1, rows, cols) + bits + b"".join(s.line(depth) for _ in range(rows * cols)) + u8(0)
            case 3: return s.line(depth)
            case _:
                selector = random.randint(0, 37)
                slots = b"".join(s.line(depth) for _ in range(pick([1, 2, 2, 3, 3, 4, 5])))
                variation = pick(s.VARIATIONS.get(selector, (0, 1)))
                code = u8(variation & 0x7f | 0x80, variation >> 7) if variation > 127 else u8(variation)
                return u8(3, 0, selector) + code + u8(pick([0] * 9 + [1])) + slots + u8(0)
    def formula(s):
        head = u8(5, 1, 0, 6, 0) + b"DSMT6\0" + u8(pick([0, 1]))
        head += u8(19) + b"WinAllCodePages\0" if rnd() < .3 else b""
        encodings = [1, 2, 3, 4] + ([5] if rnd() < .1 else [])
        fonts = random.randint(1, 3)
        head += b"".join(u8(17, pick(encodings)) + b"Times New Roman\0" for _ in range(fonts))
        head += b"".join(u8(8, random.randint(1, fonts), random.randint(0, 3)) for _ in range(random.randint(0, 3)))
        if rnd() < .7:
            count = random.randint(0, 12)
            styles = b"".join(u8(f, *([random.randint(0, 3)] if f else [])) for f in (random.randint(0, fonts) for _ in range(count)))
            head += u8(18, 0, 2, 0x21, 0x2f, 0x2a, 0x4f, 1, 0x01, 0xf0, count) + styles
        if rnd() < .3: head += u8(16, 0) + u16(3) + u16(1000) + u16(0)
        return head + u8(1, 0) + s.items(0) + s.char() + u8(0, 0)


def damage(data):
    data = bytearray(data)
    for _ in range(random.randint(1, 2)):
        at = random.randrange(len(data))
        match random.randrange(4):
            case 0: data[at] = random.randrange(256)
            case 1: del data[at]
            case 2: data.insert(at, random.randrange(20))
            case 3: del data[at:]
        data = data or bytearray(b"\5")
    return bytes(data)


def comments(formula):
    """The comments that hold a formula, in the old or the new form."""
    if rnd() < .3: return [b"MathType" + u16(0x5555) + u16(len(formula)) + formula + pick([b"", b"\0"])]
    name = pick([b"Design Science, Inc.", b"design science", b"WIRIS", b"Design Science/MTEF/x", b"a\\/b/mtef", b"Other", b"Other/x"])
    size = pick([len(formula), max(1, len(formula) // 2), 9])
    pieces = [formula[at:at + size] for at in range(0, len(formula), size)]
    if rnd() < .1: pieces.pop()
    if rnd() < .1: pieces.append(b"extra")
    return [b"AppsMFCC" + u16(1) + struct.pack("<II", len(formula), len(p)) + name + b"\0" + p for p in pieces]


def wmf(formulas):
    records = b""
    for formula in formulas:
        for comment in comments(formula):
            body = u16(0x0626) + u16(0x0f if rnd() < .97 else 3) + u16(len(comment)) + comment
            body += b"\0" * (len(body) % 2)
            records += struct.pack("<I", len(body) // 2 + 2) + body
            if rnd() < .2: records += struct.pack("<IHH", 4, 0x0103, 8)
    records += struct.pack("<IH", 3, 0)
    head = pick([b"", b"\xd7\xcd\xc6\x9a" + bytes(18)])
    return head + struct.pack("<HHHIHIH", 1, 9, 0x300, 9 + len(records) // 2, 0, 50, 0) + records + pick([b"", b"\0\0"])


def gif(formulas):
    colors = rnd() < .5
    out = b"GIF89a" + u16(1) + u16(1) + u8(0x80 if colors else 0, 0, 0) + (bytes(6) if colors else b"")
    blocks = lambda data: b"".join(u8(len(data[i:i + 255])) + data[i:i + 255] for i in range(0, len(data), 255)) + u8(0)
    for formula in formulas:
        out += u8(0x21, 0xff, 11) + pick([b"MathType001"] * 5 + [b"MathType002"]) + blocks(formula)
        if rnd() < .3: out += u8(0x21, 0xf9, 4, 0, 0, 0, 0, 0)
    out += u8(0x2c) + bytes(8) + u8(0, 2) + blocks(b"\x44\x01")
    return out + pick([u8(0x3b)] * 9 + [b""]) + pick([b"", b"\0"])


def mathtype():
    out = pick([Old, New])().formula()
    return damage(out) if rnd() < .2 else out


def native():
    formula = mathtype()
    return struct.pack("<HIHI", pick([28] * 9 + [27]), 0x20000, 5, len(formula) + (rnd() < .05)) + bytes(16) + formula


def picture():
    formula = mathtype()
    formulas = [formula] + pick([[], [], [formula], [mathtype()]])
    out = pick([wmf, gif])(formulas)
    return damage(out) if rnd() < .1 else out


def real(folder):
    """The formulas of the files of a folder."""
    for path in sorted(pathlib.Path(folder).rglob("*.[dpx][olp][ct]x")):
        try:
            with zipfile.ZipFile(path) as file:
                for name in file.namelist():
                    if name.endswith(".xml") and re.search("document|slides/|header|footer|drawings/", name):
                        text = file.read(name).decode("utf-8", "replace")
                        for part in re.findall(r"<m:oMath>.*?</m:oMath>|<m:oMath .*?</m:oMath>", text, re.S)[:200]:
                            names = "".join(f' xmlns:{p}="urn:{p}"' for p in {*re.findall(r"[< /](\w+):\w+", part)} - {"m", "xml", "xmlns"})
                            yield "omml", re.sub("<m:oMath", f'<m:oMath xmlns:m="{M}"{names}', part, count=1).encode()
                        for part in re.findall(r'equationxml="([^"]*)"', text)[:200]:
                            yield "saved", part.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", '"').replace("&amp;", "&").encode()
                    elif re.search(r"embeddings/.*\.bin$", name) and file.getinfo(name).file_size < 300_000:
                        yield "object", file.read(name)
                    elif re.search(r"media/.*\.(wmf|gif)$", name) and file.getinfo(name).file_size < 300_000:
                        yield "picture", file.read(name)
        except Exception as error:
            print(path, error, file=sys.stderr)


out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
def put(name, lines):
    with open(out / f"{name}.jsonl", "w", encoding="utf-8") as file:
        for form, data in lines:
            file.write(json.dumps([form, data.hex()]) + "\n")
for part in range(8):
    makers = [("omml", lambda: omml().encode())] * 3 + [("saved", lambda: saved().encode()), ("mtef", mathtype), ("mtef", mathtype), ("native", native), ("picture", picture)]
    put(part, ((form, make()) for form, make in (makers[i % len(makers)] for i in range(10000))))
put("real", {pair: None for folder in sys.argv[2:] for pair in real(folder)})
