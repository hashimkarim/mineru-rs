"""parity/make_answers.py <folder> [<count>]: answers of a language model about
titles and cells, right, damaged and between other words, one in each line."""
import json, os, random, sys

BEFORE = ["", "", "", "Here is the JSON:\n", "```json\n", "```\n", "输出：", "Sure! (as asked)\n", "Answer: ", "### Result\n", "The levels are [see below]:\n", "json\n", "//\n"]
AFTER = ["", "", "", "\n```", "\n\nI hope that helps.", "\n```\nTitle 0 is a chapter.", "。", "\n(all checked)", ",", ";", "\n\n# Notes\n- none"]


def titles(rng):
    count = rng.randint(1, 8)
    value = {str(i): rng.choice([1, 2, 2, 3, 3, 4, 5, 6]) for i in range(count)}
    if rng.random() < 0.15:
        value[str(rng.randint(0, 9))] = rng.choice([0, 7, "2", 2.0, None, True, [2], {"level": 2}])
    return count, value


def cells(rng):
    count = rng.randint(1, 7)
    value = [rng.randint(0, 1) for _ in range(count)]
    if rng.random() < 0.15:
        value[rng.randrange(count)] = rng.choice([2, "1", 1.0, None, True, [1]])
    return count, value


def damage(rng, text):
    kind = rng.randrange(16)
    if kind == 0:
        return text.replace('"', "'")
    if kind == 1:
        return text.replace('"', "")
    if kind == 2:
        return text[: rng.randint(1, len(text))]
    if kind == 3:
        return text[rng.randint(0, 3):]
    if kind == 4:
        at = rng.randrange(len(text))
        return text[:at] + text[at + 1:]
    if kind == 5:
        return text[:-1] + "," + text[-1]
    if kind == 6:
        return text.replace(",", rng.choice(["", ";", ",,", " ,", "，", "\n"]))
    if kind == 7:
        return text.replace(":", rng.choice(["=", "", "：", " :", "::"]))
    if kind == 8:
        return text.replace(",", rng.choice([", // next\n", " # same\n,", ", /* x */"]))
    if kind == 9:
        return text.replace('"', "“", 1).replace('"', "”", 1)
    if kind == 10:
        at = rng.randrange(len(text))
        return text[:at] + rng.choice(['"', "{", "}", "[", "]", ",", ":", "\\", "...", "x", " ", "(", ")", "`"]) + text[at:]
    if kind == 11:
        return text + "\n" + text
    if kind == 12:
        return text.replace("{", "(").replace("}", ")").replace("[", "(").replace("]", ")")
    if kind == 13:
        return "{" + text.strip("[]{}") + "}"
    if kind == 14:
        return text.replace("2", rng.choice(["2级", "H2", "+2", "02", "2.", "2 "]))
    return text + rng.choice([" or ", "\n", ", "]) + json.dumps(rng.choice([titles, cells])(rng)[1])


def main(folder, count=40000):
    rng = random.Random(7)
    os.makedirs(folder, exist_ok=True)
    for part in range(10):
        with open(os.path.join(folder, f"answers-{part}.jsonl"), "w") as file:
            for _ in range(int(count) // 10):
                kind = rng.choice(["titles", "cells"])
                size, value = (titles if kind == "titles" else cells)(rng)
                text = json.dumps(value, indent=rng.choice([None, None, 2]), separators=rng.choice([None, (",", ":")]))
                for _ in range(rng.choice([0, 1, 1, 1, 2])):
                    text = damage(rng, text) or text
                text = rng.choice(BEFORE) + text + rng.choice(AFTER)
                file.write(json.dumps({"kind": kind, "count": size, "text": text}) + "\n")


main(*sys.argv[1:])
