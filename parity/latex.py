"""Stage `latex`: how formulas are repaired; the file has one in each line."""
import json, sys
from mineru.model.mfr.post_process import post_process_formula


def main(path):
    for line in open(path, encoding="utf-8"):
        formula = json.loads(line)
        print(json.dumps({"formula": formula, "repaired": post_process_formula(formula)}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
