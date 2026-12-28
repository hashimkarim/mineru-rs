"""Writes 1500 random RTF files to a folder, to compare with Python what real
files seldom have: python3 parity/make_rtf.py OUTPUT-DIR"""
import io, pathlib, random, sys

from PIL import Image

random.seed(4506)
rnd, pick = random.random, random.choice
whole = random.randint


def many(low, high, make):
    return "".join(make() for _ in range(whole(low, high)))


def picture_data(kind):
    out = io.BytesIO()
    image = Image.new(pick(["RGB", "L"] if kind == "jpegblip" else ["RGB", "L", "P"]), (whole(1, 9), whole(1, 9)), whole(0, 200))
    image.save(out, {"pngblip": "PNG", "jpegblip": "JPEG"}.get(kind, "BMP"))
    data = out.getvalue()
    return data[14:] if kind in ("dibitmap0", "wbitmap0") and rnd() < .8 else data


WORDS = ["one", "two ", " three", "Fünf", "7", "12", "a <b> & c", 'say "hi"', "  ", "x\r\ny", "end;", "long text goes on here. ", "\t"]
CHARACTERS = [r"\'e9", r"\'80", r"\'ff", r"\'", r"\'zz", r"\' 5", r"\'+5", r"\'83\'5c", r"\'b0\'a1", r"\u8364?", r"\u8364\'3f", r"\u-10179?\u-8704?", r"\u-10179?", r"\u-8704?", r"\u-10179?\u-10179?",
              r"\uc0\u960 ", r"\uc2\u960 ab", r"\u960", r"\u", r"\u65536?", r"\u0?", r"\~", r"\_", r"\-", r"\{", r"\}", "\\\\", r"\bullet ", r"\emdash", r"\endash ", r"\tab ", r"\line ", r"\lquote x\rquote ",
              r"\ldblquote x\rdblquote ", r"\emspace ", r"\page ", r"\column ", r"\lbr1 ", r"\chftn ", r"\unknown7 ", r"\:x", r"\|"]
LOOKS = [r"\b ", r"\b0 ", r"\i ", r"\i0 ", r"\b1 ", r"\ul ", r"\ul0 ", r"\ulnone ", r"\uldb ", r"\strike ", r"\striked1 ", r"\strike0 ", r"\super ", r"\sub ", r"\nosupersub ", r"\v ", r"\v0 ", r"\plain ", r"\B ", r"\cs5 "]
LINKS = ['HYPERLINK "https://example.org/a?b=1&c=2"', "HYPERLINK https://example.org", r'HYPERLINK \\l "place"', r'hyperlink \\l "#other"', 'HYPERLINK "javascript:x"', 'HYPERLINK ""', "PAGE", 'HYPERLINK "../a file.htm"',
         'HYPERLINK "/root"', r'HYPERLINK "place" \\o "tip"', "HYPERLINK", 'xHYPERLINK "https://no.org"', 'HYPERLINK "mailto:a@b.org"', r'HYPERLINK \\l missing']


class Document:
    def __init__(self):
        self.depth = 0

    def text(self):
        kind = rnd()
        if kind < .45:
            return pick(WORDS)
        if kind < .65:
            return pick(CHARACTERS)
        if kind < .85:
            return pick(LOOKS)
        return pick([r"\f0 ", r"\f1 ", r"\f2 ", r"\f3 ", r"\f4 ", r"\f9 ", r"\f "])

    def inline(self):
        kind = rnd()
        if kind < .72 or self.depth > 5:
            return self.text()
        self.depth += 1
        make = pick([self.group, self.group, self.field, self.field, self.note, self.bookmark, self.bookmark, self.picture, self.picture, self.math, self.math, self.choice, self.object, self.hidden, self.list_text])
        out = make()
        self.depth -= 1
        return out

    def inlines(self, low=0, high=5):
        return many(low, high, self.inline)

    def group(self):
        return "{" + self.inlines() + pick(["", r"\par ", "\\\n"]) * (rnd() < .2) + "}"

    def field(self):
        instruction = pick([r"\*\fldinst ", r"\fldinst ", r"\*\fldinst{", r"\fldinst{\b "])
        link = pick(LINKS)
        result = pick([self.inlines(1, 4), self.inlines(1, 3) + r"\par " + self.inlines()] + [self.inlines(1, 4)] * 4)
        return "{\\field{" + instruction + link + "}" * instruction.count("{") + "}{" + pick([r"\fldrslt ", r"\fldrslt{", r"\*\fldrslt "]).replace("{", "") + result + "}}"

    def note(self):
        return "{" + pick([r"\footnote ", r"\*\footnote ", r"\footnote\ftnalt ", r"\endnote ", r"\annotation ", r"\*\annotation "]) + pick([r"\pard ", ""]) + self.inlines(0, 3) + pick(["", r"\par "]) + "}"

    def bookmark(self):
        name = pick(["place", "other", " place ", "", "_Toc1"])
        return r"{\*\bkmkstart " + name + "}" + self.inlines(0, 1) + r"{\*\bkmkend " + name + "}"

    def picture(self):
        kind = pick(["pngblip", "pngblip", "jpegblip", "dibitmap0", "wbitmap0", "emfblip", "wmetafile8", "macpict"])
        data = picture_data(kind) if rnd() < .85 else pick([b"", b"no picture", b"\x28\0\0\0", b"\x28\0\0\0" + bytes(60)])
        digits = data.hex()
        if rnd() < .3:
            digits = digits.upper()
        if rnd() < .4:
            digits = "\r\n".join(digits[i:i + 64] for i in range(0, len(digits), 64))
        if rnd() < .1:
            digits += pick(["a", "zz", " ", "{x}", r"\'41"])
        if rnd() < .15:
            digits = f"\\bin{len(data)} " + data.decode("latin-1")
        inner = pick(["", r"{\*\blipuid 0123456789abcdef}", r"\picw10\pich10 ", r"{\*\picprop x}"])
        out = "{\\pict" + inner + "\\" + kind + pick([" ", "\n"]) + digits + "}"
        if rnd() < .3:
            return r"{\*\shppict" + out + r"}{\nonshppict" + out + "}"
        return out

    def math_part(self, depth=0):
        run = lambda: "{\\mr" + pick(["", r"\mscr1", r"\mscr3 ", r"\msty2", r"\mnor", r"{\mrPr\msty0}"]) + pick([" ", r"\cf0 ", "{\\f1 "][:2]) + pick(["x", "y=", "2", "sin", "+", r"\u960?", r"\u8721?", r"\'b1", "a b", r"\u1?" if rnd() < .1 else "z"]) + "}"
        if depth > 2 or rnd() < .4:
            return run()
        part = lambda name: "{\\m" + name + " " + many(0, 2, lambda: self.math_part(depth + 1)) + "}"
        return pick([
            lambda: r"{\mf" + pick(["", r"{\mfPr{\mtype lin}}", r"{\mfPr{\mtype noBar}}", r"{\mfPr{\mtype skw}}"]) + part("num") + part("den") + "}",
            lambda: r"{\msSup" + part("e") + part("sup") + "}",
            lambda: r"{\msSub" + part("e") + part("sub") + "}",
            lambda: r"{\msSubSup" + part("e") + part("sub") + part("sup") + "}",
            lambda: r"{\mrad{\mradPr{\mdegHide " + pick(["on", "1", ""]) + "}}" + part("deg") + part("e") + "}",
            lambda: r"{\mnary{\mnaryPr{\mchr " + pick([r"\u8721?", r"\u8747?", "x"]) + r"}{\mlimLoc undOvr}}" + part("sub") + part("sup") + part("e") + "}",
            lambda: r"{\md{\mdPr{\mbegChr " + pick(["[", "|", "", r"\{"]) + r"}{\mendChr " + pick(["]", ")", "", r"\}"]) + "}}" + part("e") + part("e") * (rnd() < .3) + "}",
            lambda: r"{\mfunc" + part("fName") + part("e") + "}",
            lambda: r"{\macc{\maccPr{\mchr " + pick([r"\u770?", r"\u8407?", ""]) + "}}" + part("e") + "}",
            lambda: r"{\mbar{\mbarPr{\mpos " + pick(["top", "bot"]) + "}}" + part("e") + "}",
            lambda: r"{\mm{\mmr" + part("e") + part("e") + r"}{\mmr" + part("e") + part("e") + "}}",
            lambda: r"{\meqArr" + part("e") + part("e") + "}",
            lambda: r"{\mlimLow" + part("e") + part("lim") + "}",
            lambda: r"{\mphant" + part("e") + "}",
        ])()

    def math(self):
        formula = "{\\*\\moMath" + pick(["", " "]) + many(0, 3, self.math_part) + "}"
        if rnd() < .3:
            formula = r"{\*\moMathPara{\*\moMathParaPr{\mjc left}}" + formula * whole(1, 2) + "}"
        fallback = self.picture() if rnd() < .2 else ""
        return r"{\mmath" + formula + "}" if rnd() < .8 else r"{\mmath" + pick([formula, "{\\*\\moMath}"]) + r"{\mmathPict " + fallback + "}}"

    def choice(self):
        return r"{\upr{" + self.inlines(0, 2) + "}{" + pick([r"\*\ud", r"\ud", ""]) + "{" + self.inlines(0, 3) + "}}}"

    def object(self):
        return r"{\object\objemb{\*\objdata 0102}" + self.inlines(0, 1) + r"{\result " + self.inlines(0, 3) + "}}"

    def hidden(self):
        return "{" + pick([r"\*\unknown ", r"\*\private{\b x}", r"\v ", r"\atnid ", r"\info ", r"\*\wgrffmtfilter "]) + self.inlines(0, 2) + "}"

    def list_text(self):
        return "{" + pick([r"\listtext", r"\*\pntext", r"\pntext"]) + pick([r"\'b7\tab ", " 1.\\tab ", " a)", r"\u61623?\tab ", " o\\tab ", " ", r"\bullet "]) + "}"

    def paragraph(self):
        start = pick([r"\pard ", r"\pard\plain ", "", "\\pard "])
        if rnd() < .35:
            start += f"\\s{pick([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 77])} "
        if rnd() < .1:
            start += f"\\outlinelevel{pick([0, 1, 5, 9, -1])} "
        if rnd() < .35:
            start += pick([f"\\ls{pick([1, 2, 3, 4, 5, 0, 9])}", f"\\ls{pick([1, 2])}\\ilvl{pick([0, 1, 2, 3, 12, -1])}", r"{\pn\pnlvlblt}", r"{\*\pn\pnlvlbody\pndec}", r"\pnlcltr", self.list_text(), self.list_text() + r"\ls1\ilvl1 "]) + " "
        if rnd() < .1:
            start += pick([r"\intbl ", r"\itap1 ", r"\itap2 ", r"\itap0 ", r"\intbl0 "])
        return start + self.inlines(0, 6) + pick([r"\par ", r"\par" + "\n", r"\par ", "\\\n", r"\sect ", ""])

    def row(self, depth=1):
        merge = lambda: pick(["", "", "", r"\clmgf", r"\clmrg", r"\clvmgf", r"\clvmrg", r"\clbrdrt"])
        end = "" if depth == 1 else "nest"
        count = whole(0, 4)
        rights, at = [], 0
        for _ in range(count):
            at += pick([1000, 1000, 1500, 500, 0])
            rights.append(at)
        definition = r"\trowd" + pick(["", "", r"\trhdr"]) + "".join(merge() + "\\cellx" + (str(right) if rnd() < .97 else "") for right in rights) + " "
        cells = ""
        for _ in range(max(0, count + pick([0, 0, 0, 0, 1, -1]))):
            paragraphs = many(0, 2, lambda: self.inlines(0, 3) + r"\par ") if rnd() < .4 else ""
            nested = r"\pard\intbl\itap" + f"{depth + 1} " + many(1, 3, lambda: self.row(depth + 1)) + pick([r"\pard\intbl ", r"\pard\intbl\itap" + f"{depth} "]) if depth < 3 and rnd() < .07 else ""
            cells += paragraphs + nested + self.inlines(0, 3) + pick([r"\ls1 x\par ", ""]) * (rnd() < .2) + f"\\{end}cell "
        start = r"\pard\intbl" + (f"\\itap{depth} " if depth > 1 else pick([" ", r"\itap1 "]))
        if depth > 1:
            return start + cells + r"{\*\nesttableprops" + definition + r"\nestrow}" + pick(["", r"{\nonesttables\par}"])
        return pick([definition + start + cells + r"\row ", start + cells + definition + r"\row ", definition + start + cells + definition + r"\row "])

    def table(self):
        return many(1, 4, self.row) + pick([r"\pard ", r"\pard\par ", ""])

    def tables(self):
        out = r"{\fonttbl{\f0\fnil\fcharset0 Arial;}{\f1\fcharset" + str(pick([128, 134, 129, 136, 130, 204, 77, 2, 99])) + r" F;}{\f2\cpg" + str(pick([1251, 932, 936, 99999, 65001, 1361])) + " G;}{\\f3 H;}}"
        styles = [r"{\s1\b\outlinelevel0 heading 1;}", r"{\s2\sbasedon1\i Sub;}", r"{\s3 Title;}", r"{\s4 Source Code;}", r"{\s5 Quote;}", r"{\s6 heading 3;}", r"{\s7\sbasedon4\b0 Mine;}", r"{\s8\sbasedon9\ul x;}",
                  r"{\s9\sbasedon8\strike\b1 y;}", r"{\*\cs5\b Strong;}", r"{\s10\sbasedon10 self;}", r"{\s11 Macro Text;}", r"{\s0 Normal;}", r"{\s12\outlinelevel7 Document title;}", r"{\s-1\i Odd;}"]
        out += r"{\stylesheet" + "".join(style for style in styles if rnd() < .85) + "}"
        level = lambda: r"{\listlevel\levelnfc" + str(pick([0, 1, 2, 3, 4, 23, 255, 5])) + pick(["", r"\levelstartat3", r"\levelstartat0", r"\levelstartat-2"]) + r"{\leveltext\'02\'00.;}}"
        out += r"{\*\listtable" + "".join(r"{\list" + many(0, 4, level) + f"\\listid{i}" + "}" for i in (11, 12, 13)) + "}"
        own = lambda: r"{\lfolevel" + pick(["", r"\listoverridestartat\levelstartat5", r"{\listlevel\levelnfc4\levelstartat2}"]) + "}"
        out += r"{\*\listoverridetable" + "".join(r"{\listoverride" + f"\\listid{list_}" + many(0, 2, own) * (rnd() < .4) + f"\\ls{i}" + "}" for i, list_ in ((1, 11), (2, 12), (3, 13), (4, 77))) + "}"
        time = lambda name: "{\\" + name + pick([r"\yr2020\mo2\dy3\hr4\min5\sec6", r"\yr2020\mo13", r"\yr2020", r"\mo1", r"\yr99\mo1\dy1", r"\yr2021\mo1\dy2\hr3"]) + "}"
        info = [r"{\title A title\'e9}", r"{\author Me}", r"{\*\subject S}", r"{\keywords a, b}", r"{\doccomm About\u8364?}", time("creatim"), time("revtim"), r"\nofpages12", r"{\*\company X}"]
        out += r"{\info" + "".join(part for part in info if rnd() < .7) + "}" if rnd() < .8 else ""
        return out + (r"{\*\generator Something 1.2;}" if rnd() < .5 else "")

    def margin(self):
        return "{\\" + pick(["header", "headerl", "headerf", "footer", "footerr", r"footerf"]) + " " + pick([self.inlines(0, 3), "Same", "12", self.table(), "a\\par Same"]) + pick(["", r"\par "]) + "}"

    def write(self, path):
        head = "{" + pick([r"\rtf1", r"\rtf", r"\rtf1", r"\rtf1", r"\RTF1"][:2] * 9 + [r"\RTF1"]).replace(r"\rtf", r"\rtf1").replace("11", "1")
        head += pick([r"\ansi", r"\ansi\ansicpg1252", r"\ansi\ansicpg1251", r"\ansi\ansicpg932", r"\ansi\ansicpg77777", r"\mac", r"\pc", r"\pca", r"\ansi\ansicpg65001"])
        head += pick(["", r"\deff0", r"\deff0\deflang1033", r"\deflang1031", r"\deflang4"])
        body = many(1, 9, lambda: pick([self.paragraph] * 7 + [self.table] * 2 + [self.margin])())
        out = head + "\n" + self.tables() + body + "}"
        data = out.encode("latin-1", "replace")
        change = rnd()
        if change < .04:
            data = data[:whole(len(data) // 2, len(data))]
        elif change < .08:
            at = whole(20, len(data) - 1)
            data = data[:at] + pick([b"}", b"{", b"\\", b"\\bin5", b"}}}"]) + data[at:]
        elif change < .1:
            data = b"\xef\xbb\xbf \n" + data
        path.write_bytes(data)


folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
for i in range(1500):
    Document().write(folder / f"{i:04}.rtf")
