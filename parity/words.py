"""Stage `words`: how text is divided for the search index, one text in each line."""
import json, sys
from mineru.doclib.core import fts


def main(path):
    for line in open(path, encoding="utf-8"):
        text = json.loads(line)
        query = fts._literal_query_tokens(fts.tokenize_for_query(text))
        print(json.dumps({"index": fts.tokenize_for_index(text), "query": query}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
