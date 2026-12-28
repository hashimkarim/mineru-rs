"""make_csv.py FOLDER: random CSV files: delimiters, quotes, encodings, signs."""
import os, random, sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
random.seed(7)
WORDS = ["a", "Name", "42", "-1.5", "3,5", "price $", "x|y", "", " ", "  two  words ", "né", "日本語", "数据", "<b>&amp;</b>",
         "=SUM(A1)", "2024-01-02", "*star*", "_u_", "a\nb", "a\r\nb", 'say "hi"', "'", "\t", "\u200b", "\x07", "$x^2$", "#", "—", "\u00a0", "sep=;"]
CODES = ["utf-8", "utf-8", "utf-8-sig", "utf-16", "utf-16-le", "utf-16-be", "gb18030", "cp1252", "latin-1", "utf-32", "shift_jis"]
for n in range(400):
    delimiter = random.choice([",", ",", ";", "\t", "|", ":"])
    newline = random.choice(["\n", "\r\n", "\r"])
    width, height = random.randint(1, 7), random.choice([0, 1, 2, 5, 20])
    lines = []
    for _ in range(height):
        fields = []
        for _ in range(width if random.random() < 0.9 else random.randint(0, 9)):
            word = random.choice(WORDS)
            is_quoted = any(c in word for c in delimiter + '"\r\n') or random.random() < 0.1
            if is_quoted and random.random() < 0.97:
                word = '"' + word.replace('"', '""') + '"'
            fields.append(word)
        lines.append(delimiter.join(fields))
    text = newline.join(lines) + random.choice(["", newline, newline * 2])
    if random.random() < 0.1:
        text = "sep=" + delimiter + newline + text
    code = random.choice(CODES)
    data = text.encode(code, "replace")
    if random.random() < 0.05:
        data = data[: random.randint(0, len(data))]
    with open(os.path.join(out, f"{n}.{'tsv' if delimiter == chr(9) and n % 2 else 'csv'}"), "wb") as f:
        f.write(data)
