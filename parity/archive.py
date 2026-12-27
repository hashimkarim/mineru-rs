"""Stage `archive`: all that the program writes into an archive for a file with
the tier `flash`: once for the whole file, and once for some of its pages."""
import hashlib, json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from loguru import logger
from mineru.errors import MineruError
from mineru.parser import parse


class Writer:
    def __init__(self):
        self.files = {}

    def write(self, path, data):
        self.files[path] = {"size": len(data), "digest": hashlib.sha256(data).hexdigest()[:16]}

    def write_string(self, path, text):
        self.files[path] = json.loads(text) if path.endswith(".json") else text


def main(path, tier="flash"):
    logging.disable(logging.CRITICAL)
    for pages in ("all", "1,3-4,r2"):
        found = {"file": path, "pages": pages}
        try:
            writer = Writer()
            parse(path, tier=tier, page_range=pages).save(writer)
        except MineruError as error:
            print(json.dumps({**found, "error": error.code}))
            continue
        except Exception as error:
            print(f"{type(error).__name__}: {error}", file=sys.stderr)
            print(json.dumps({**found, "error": "parse_failed"}))
            continue
        for name, content in sorted(writer.files.items()):
            print(json.dumps({**found, "name": name, "content": content}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
