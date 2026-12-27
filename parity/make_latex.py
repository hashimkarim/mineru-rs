"""Makes the corpus `latex`: formulas from the readings of the stage `mfr`,
with random damage, and pieces that the repairs look for.
make_latex.py READINGS-DIR OUTPUT-DIR"""
import json, pathlib, random, re, sys
from mineru.model.mfr import utils

random.seed(4)
read = set()
for path in pathlib.Path(sys.argv[1]).rglob("*.jsonl"):
    for line in path.read_text(encoding="utf-8").splitlines():
        read.update(f for f in json.loads(line).get("read", []) if f)
read = sorted(read)
source = pathlib.Path(utils.__file__).read_text(encoding="utf-8")
WORDS = sorted(set(re.findall(r"\\+([A-Za-z]{2,})", source)))
PIECES = [
    *(f"\\{w}" for w in WORDS), *(f"\\{w} " for w in WORDS),
    *(f"\\begin{{{e}}}" for e in utils.ENV_TYPES), *(f"\\end{{{e}}}" for e in utils.ENV_TYPES),
    *(f"\\{side}{sign}" for side in ("left", "right", "middle") for sign in ["(", ")", ".", "[", "]", "|", " (", "", r"\{", r"\}", r"\langle ", r"\|", " .", "\n."]),
    *(f"\\{side}{sign}" for side in ("left", "right") for sign in ["(", ")", "."] for _ in range(4)),
    *"{}{}{}{}()[]&&^^__''%$.,;=+-|<>\\\"“”‘é中文公式ｘ１ﬁ\u00a0\u3000\n\t ", "\\\\", "\\\\", " ", " ", "x", "AB", "dx", "12", "^{2}", "_{i}", "_ {i}", "^ {T}",
    r"\frac{a}{b}", r"\frac{a}", r"\dfrac {x} ", r"\stackrel{a}", r"\text{中文 a}", r"\text { 公式 }", r"\text{2 \times 10^{3}}", r"\textcircled{1}", r"\circled{ A }",
    r"\textcircled{33}", r"\textcircled{c}", r"\textrm{ \alpha }", r"\textbf{a_{1}}", r"\text{a \acute{e} b}", r"\\[3pt]", r"\\[a_1]", r"\\[0,1]", r"\\ [x]_",
    r"\bigl( a \atop b \bigr)", r"\atop", r"\big \wedge", r"\hspace* \text{a}", r"\kern - \nulldelimiterspace", r"\mathring \mathrm{A}", r"\xleftrightarrow{a}",
    r"\textsuperscript{a}", r"\aftergroup \egroup \right", r"\mathclose \bgroup \left", r"\hline a_", r"\B }", r"\^{a}_{b}", r"\upalpha", r"\Updelta", r"\upd", r"\quadXY",
    r"\inR", r"\piab", r"\left\rightarrows", r"&amp;", r"&lt;", "Ã©", r"\substack", r"\verb", r"\def", r"\substack{a \\ b}", "x_{a}_{b}", r"x^2^{\alpha}", r"x_a^b_c",
]


def damage(text):
    for _ in range(random.choice([0, 1, 1, 2, 3, 5])):
        i = random.randrange(len(text) + 1)
        match random.randrange(5):
            case 0: text = text[:i] + random.choice(PIECES) + text[i:]
            case 1: text = text[:i] + text[i + random.randint(1, 8):]
            case 2: text = text[:i] + random.choice(PIECES) + text[i:]
            case 3:
                j = random.randrange(len(text) + 1)
                text = text[:i] + text[j:j + random.randint(1, 30)] + text[i:]
            case 4:
                braces = [m.start() for m in re.finditer(r"[{}&]|\\(?:left|right|begin|end)", text)]
                if braces:
                    at = random.choice(braces)
                    text = text[:at] + text[at + 1:]
    return text


out = pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for part in range(8):
    with open(out / f"{part}.jsonl", "w", encoding="utf-8") as file:
        for i in range(10000):
            if i % 2:
                text = damage(random.choice(read))
            else:
                text = "".join(random.choice(PIECES) for _ in range(random.randint(1, 14)))
            file.write(json.dumps(text[:1500], ensure_ascii=False) + "\n")
