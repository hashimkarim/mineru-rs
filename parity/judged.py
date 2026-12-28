"""Stage `judged`: what is taken from the answers of a language model about the
levels of titles and the cells of tables."""
import json, sys
import json_repair
from mineru.backend.postprocess.table_merge.llm_cell_merge import _validate_cell_merge
from mineru.backend.postprocess.title_leveling import _validate_title_levels


def main(path):
    for line in open(path, encoding="utf-8"):
        case = json.loads(line)
        try:
            value = json_repair.loads(case["text"].strip())
        except Exception:
            value = None
        if case["kind"] == "titles":
            levels = _validate_title_levels(value, case["count"])
            out = levels and [levels[i] for i in range(case["count"])]
        else:
            out = _validate_cell_merge(value, case["count"])
        print(json.dumps({"text": case["text"], "taken": out}, ensure_ascii=False))


if __name__ == "__main__":
    main(sys.argv[1])
