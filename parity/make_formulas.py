"""Makes formulas at random for the stage `omml`: python make_formulas.py FOLDER

Half of them are well-formed, with every command that latex2mathml knows, half
are pieces in any order. Each file has 5,000, one in each line as JSON."""
import json, pathlib, random, sys
from latex2mathml import commands as c
from latex2mathml.symbols_parser import SYMBOLS

folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
symbols = [name for name in SYMBOLS if name.startswith("\\")]
frequent = r"\alpha \beta \sum \int \prod \lim \max \infty \leq \in \to \cdot \times \ldots \cdots \partial \nabla \, \; \! \quad \pi \gamma \det \gcd \sin \log \Pr \liminf \argmax \prime \{ \} \| \langle \rangle \lvert \rVert \LaTeX \strut \idotsint \space \surd \smallint \displaystyle \textstyle \Large \rm \bf \cal \it \limits \nolimits \not \hline \hfil \bmod \degree \dots".split()
letters = list("abcxyzABCNRi0123456789+-=*/<>,.;:!?()[]|'&~\"") + ["12", "3.14", "2 cm", "10", "é", "数", "α", "∑", "′", "٣"]
one = [name for name in c.COMMANDS_WITH_ONE_PARAMETER if name != c.UNICODE] + [name for name in c.LOCAL_FONTS]
two = list(c.COMMANDS_WITH_TWO_PARAMETERS)
texts = [c.TEXT, c.TEXTBF, c.TEXTIT, c.TEXTRM, c.TEXTSF, c.TEXTTT, c.MBOX, c.HBOX, c.FBOX, c.EMPH, c.LLAP, c.RLAP, c.CLAP, c.TAG, c.TAGSTAR, c.OPERATORNAME, c.OPERATORNAMESTAR, c.OPERATORNAMEWITHLIMITS]
words = ["if", "a b", "max", "x $y^2$ z", "for all", "3 cm", "%", "", " ", "ab*", "<b>", "&amp;", "$", "é", "a\nb", "&pi;", "<mi>q</mi>"]
matrices = [name[1:] for name in c.MATRICES] + ["aligned", "gathered", "equation", "align", "array", "cases", "pmatrix", "eqnarray", "eqnarray*"]
rare = [
    lambda r, d: r"\sqrt[" + formula(r, d) + "]{" + formula(r, d) + "}",
    lambda r, d: r"\root " + formula(r, d) + r"\of{" + formula(r, d) + "}",
    lambda r, d: r"\genfrac" + r.choice(["{}{}", "()", "[]", "{(}{)}", "..", r"\langle\rangle"]) + "{" + r.choice(["0pt", "1pt", ""]) + "}{" + r.choice(["", "0", "1", "2"]) + "}{" + formula(r, d) + "}{" + formula(r, d) + "}",
    lambda r, d: r"\sideset{_1^2}{_3}\sum" + formula(r, d),
    lambda r, d: r"\skew{" + r.choice("1234x") + r"}\hat{" + formula(r, d) + "}",
    lambda r, d: r.choice([r"\hspace", r"\kern", r"\hskip", r"\mspace"]) + r.choice(["{1em}", "2pt", "{3 mu}", "{-1em}", " "]),
    lambda r, d: r.choice([r"\raise", r"\lower", r"\moveleft", r"\moveright"]) + r.choice(["{1em}", "2pt"]) + "{" + formula(r, d) + "}",
    lambda r, d: r"\rule{1em}{2pt}",
    lambda r, d: r"\smash" + r.choice(["", "[b]", "[t]", "[x]"]) + "{" + formula(r, d) + "}",
    lambda r, d: r.choice([r"\textcolor{red}", r"\color{blue}", r"\class{k}", r"\style{color:red}", r"\href{u}"]) + "{" + formula(r, d) + "}",
    lambda r, d: r.choice([r"\colorbox{red}{a b}", r"\fcolorbox{red}{blue}{x}"]),
    lambda r, d: r"\mathchoice{" + "}{".join(formula(r, d) for _ in range(4)) + "}",
    lambda r, d: "{" + formula(r, d) + r.choice([r"\over", r"\atop", r"\choose", r"\brace", r"\brack", r"\above 2pt", r"\abovewithdelims()1pt", r"\atopwithdelims[]"]) + " " + formula(r, d) + "}",
    lambda r, d: r.choice(list(c.EXTENSIBLE_ARROWS)) + r.choice(["", "[" + formula(r, d) + "]"]) + "{" + formula(r, d) + "}",
    lambda r, d: r.choice(list(c.BIG_OPEN_CLOSE) + list(c.BIG)) + r.choice(["(", ")", "|", r"\{", "/", r"\langle"]),
    lambda r, d: r"\unicode{x" + r.choice(["263A", "41", "zz"]) + "}",
    lambda r, d: r"\verb|a\b c|",
    lambda r, d: r"\label{" + r.choice(["eq:1", "a_b", "a~b", ""]) + "}",
    lambda r, d: r"\overbrace{" + formula(r, d) + "}^{" + formula(r, d) + r"}\underbrace{" + formula(r, d) + "}_{" + formula(r, d) + "}",
    lambda r, d: "%" + r.choice(["", "x", "\n", "x\ny"]),
    lambda r, d: r.choice([r"\def\a{b}", r"\newcommand{\a}{b}\a", r"\uproot{2}", r"\leftroot{-1}"]),
    lambda r, d: r"\not" + r.choice(["=", r"\in", r"\equiv", r"\subset", "a", ""]),
    lambda r, d: r"\frac" + r.choice(["12", "1 2", "{1}2", " ab", "1{2}"]),
]


def atom(r):
    kind = r.random()
    if kind < 0.55:
        return r.choice(letters)
    return r.choice(frequent if kind < 0.9 else symbols) + " "


def table(r, depth):
    name = r.choice(matrices)
    columns = r.choice(["", "", "{cc}", "{l|r}", "[rl]", "{|c|c|}", "{x}", "{lcr}"]) if name == "array" or r.random() < 0.1 else ""
    rows = [" & ".join(formula(r, depth) for _ in range(r.randint(1, 3))) for _ in range(r.randint(1, 3))]
    end = r.choice([r"\\", r"\\ \hline ", r"\nonumber\\", r"\cr", r"\\ \hdashline "])
    return f"\\begin{{{name}}}{columns}{end.join(rows)}{r.choice(['', '', end])}\\end{{{name}}}"


def part(r, depth):
    kind = r.random()
    if depth <= 0 or kind < 0.45:
        return atom(r)
    inner = lambda: formula(r, depth - 1)
    if kind < 0.6:
        return atom(r) + "".join(sign + r.choice([atom(r), "{" + inner() + "}"]) for sign in r.choice(["_", "^", "_^", "^_", "'", "''^"]) if sign != "'") + r.choice(["", "", "'"])
    if kind < 0.7:
        return r.choice(two) + "{" + inner() + "}{" + inner() + "}"
    if kind < 0.8:
        return r.choice(one) + "{" + inner() + "}"
    if kind < 0.86:
        opening, closing = r.choice(["()", "[]", "||", "..", ("\\{", "\\}"), ("\\langle ", "\\rangle "), "(]", ("\\|", "\\|"), "{}"])
        middle = r.choice(["", "", r"\middle|"])
        return f"\\left{opening}{inner()}{middle}{inner() if middle else ''}\\right{closing}"
    if kind < 0.9:
        return table(r, depth - 1)
    if kind < 0.94:
        return r.choice(texts) + "{" + r.choice(words) + "}"
    return r.choice(rare)(r, depth - 1)


def formula(r, depth):
    return "".join(part(r, depth) for _ in range(r.randint(0 if r.random() < 0.05 else 1, 3)))


def soup(r):
    pieces = [lambda: atom(r), lambda: r.choice("{}[]_^'&"), lambda: r.choice(one), lambda: r.choice(two), lambda: r.choice(texts) + "{" + r.choice(words) + "}", lambda: r.choice([r"\left(", r"\right)", r"\left.", r"\right|", r"\begin{matrix}", r"\end{matrix}", r"\over", r"\tag{1}", r"\sqrt", "|", "(", ")"]), lambda: r.choice(rare)(r, 0)]
    return "".join(r.choice(pieces)() for _ in range(r.randint(1, 8)))


for number in range(12):
    r = random.Random(number)
    with open(folder / f"{number}.jsonl", "w", encoding="utf-8") as out:
        for i in range(5000):
            text = formula(r, r.randint(1, 4)) if i % 2 else soup(r)
            if r.random() < 0.05:
                text += r.choice([r"\tag{1}", r" \tag {a_{2}} ", r"\\tag{1}"])
            print(json.dumps(text, ensure_ascii=False), file=out)
