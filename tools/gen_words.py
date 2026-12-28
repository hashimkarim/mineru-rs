"""Writes the words and letters that Chinese text is cut by, from jieba.

    python tools/gen_words.py crates/library/assets/words.zz
"""

import sys
import zlib

import jieba
from jieba.finalseg import prob_emit, prob_start, prob_trans

known, total = jieba.dt.gen_pfdict(jieba.dt.get_dict_file())
lines = [str(total), repr([prob_start.P[state] for state in "BMES"])[1:-1]]
lines += [repr([prob_trans.P[old].get(new, -3.14e100) for new in "BMES"])[1:-1] for old in "BMES"]
letters = sorted({letter for state in "BMES" for letter in prob_emit.P[state]})
lines.append(str(len(letters)))
for letter in letters:
    lines.append("\t".join([letter, *(repr(prob_emit.P[state].get(letter, "")) if letter in prob_emit.P[state] else "" for state in "BMES")]))
# Sorted, so that the words with the same start stand together.
lines += [f"{word}\t{count}" for word, count in sorted(known.items()) if count]
text = "\n".join(lines)
packed = zlib.compressobj(9, zlib.DEFLATED, -15)
data = text.encode()
with open(sys.argv[1], "wb") as out:
    out.write(len(data).to_bytes(4, "little") + packed.compress(data) + packed.flush())
