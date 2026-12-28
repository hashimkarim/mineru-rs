"""Makes the corpus `letters`: random texts in fonts of this machine.
make_letters.py OUTPUT-DIR"""
import json, pathlib, random, subprocess, sys

random.seed(11)
pick, rnd = random.choice, random.random
found = subprocess.run(["fc-list", ":", "file"], capture_output=True, text=True).stdout
stems = sorted({pathlib.Path(line.rstrip(": \n")).stem for line in found.splitlines()})
NAMES = ["Arial", "Calibri", "Cambria", "Times New Roman", "Courier New", "SimSun", "Microsoft YaHei", "宋体", "Symbol",
         "Helvetica", "MS Sans Serif", "Liberation Sans", "DejaVuSans", "Tahoma", ""]
WORDS = ["AVAWA To. LT fi ffl office", "Hello, World!", "x² + y² = z²", "10.5%", "Ünïcode é a\u0301 q\u0307",
         "שלום abc עולם", "مرحبا بالعالم 123", "(abc) \"def\" [שלום]", "中文字符", "日本語テスト", "한국어", "Привет", "αβγ Ω",
         "नमस्ते", "สวัสดี", "\u200bzero\u200dwidth", "a\tb", "  spaced  ", "□□□", "fi", "1", " ", "-", "Wj", "\uf0b7", "😀",
         "tab\u00ad-soft", "\u202eabc\u202c", "e\u0323\u0302"]
CHARS = [*map(chr, range(0x20, 0x7f)), *map(chr, range(0xa0, 0x250)), *map(chr, range(0x391, 0x460)),
         *map(chr, range(0x5d0, 0x5eb)), *map(chr, range(0x621, 0x64b)), *map(chr, range(0x4e00, 0x4e40)), *map(chr, range(0x300, 0x330))]


def line():
    text = pick(WORDS) if rnd() < .5 else "".join(pick(CHARS if rnd() < .3 else CHARS[:95]) for _ in range(random.randint(1, 12)))
    return {"name": pick(NAMES) if rnd() < .5 else pick(stems), "size": pick([1, 5, 8, 9, 10, 11, 12, 13, 16, 20, 24, 33, 47, 100]),
            "weight": pick([400, 400, 700]), "italic": rnd() < .25, "charset": pick([0, 0, 1, 2, 134, 128]), "text": text,
            "anchor": pick("lmr") + pick("asd"), "start": [pick([0, 0.25, 0.5, 0.984375, -0.5]), pick([0, 0.75, -0.25])]}


folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
for number in range(40):
    lines = [json.dumps(line(), ensure_ascii=False) for _ in range(500)]
    (folder / f"{number:02}.jsonl").write_text("\n".join(lines) + "\n", encoding="utf-8")
