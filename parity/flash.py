"""Stage `flash`: what the program writes for a file with the tier `flash`:
the Markdown with its pictures, and the middle JSON."""
import json, logging, os, sys
os.environ["TQDM_DISABLE"] = "1"
from loguru import logger
from mineru.errors import MineruError
from mineru.parser import parse


def main(path, tier="flash"):
    # The parser sets up the log itself, for each file.
    logging.disable(logging.CRITICAL)
    try:
        result = parse(path, tier=tier)
    except MineruError as error:
        print(json.dumps({"file": path, "error": error.code}))
        return
    except Exception as error:
        print(f"{type(error).__name__}: {error}", file=sys.stderr)
        print(json.dumps({"file": path, "error": "parse_failed"}))
        return
    print(json.dumps({"file": path, "middle": json.loads(result.to_json())}, ensure_ascii=False))
    print(json.dumps({"file": path, "markdown": result.markdown()}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
