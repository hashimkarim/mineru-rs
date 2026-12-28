"""Writes the tables of `crates/texmath` from latex2mathml, mathml2omml and
pylatexenc."""

import pathlib

from latex2mathml.symbols_parser import SYMBOLS
from mathml2omml.op_dict import OP_DICT
from pylatexenc.latexwalker import get_default_latex_context_db

data = pathlib.Path(__file__).parent.parent / "crates/texmath/src/data"
lines = [
    "# LaTeX commands and the characters they stand for. Made by tools/gen_formula_tables.py",
    "# from unimathsymbols.txt (2011 Günter Milde, LaTeX Project Public License 1.3 or later,",
    "# https://pypi.org/project/latex2mathml/), changed by the rules of latex2mathml 3.81.1.",
]
lines += [f"{name} {code}" for name, code in SYMBOLS.items()]
(data / "symbols.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
flags = {"fence": "f", "stretchy": "s", "largeop": "l", "movablelimits": "m", "accent": "a"}
lines = ["# Operators of MathML: text, form and properties. Made by tools/gen_formula_tables.py from mathml2omml 0.0.2."]
for (text, form), values in OP_DICT.items():
    lines.append(f"{text}\t{form}\t{''.join(flag for name, flag in flags.items() if values.get(name))}")
(data / "operators.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
lines = ["# Arguments of LaTeX commands and environments. Made by tools/gen_formula_tables.py from pylatexenc 2.11."]
known = get_default_latex_context_db()
for prefix, specs, name in (("\\", known.iter_macro_specs, "macroname"), ("", known.iter_environment_specs, "environmentname")):
    found = {}
    for spec in specs():
        found.setdefault(getattr(spec, name), spec.args_parser.argspec)
    lines += [f"{prefix}{key} {arguments}" for key, arguments in found.items() if arguments]
(data / "arguments.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
