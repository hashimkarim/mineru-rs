"""tools/gen_translations.py <site-packages>: MinerU's Chinese texts for its
programs, as crates/cli/assets/zh.json. Run it with the reference Python."""

import ast
import json
import sys
from pathlib import Path

source = Path(sys.argv[1], "mineru/utils/translations.py").read_text()
table = next(node for node in ast.parse(source).body if isinstance(node, ast.AnnAssign) and node.target.id == "ZH_MESSAGES")
texts = ast.literal_eval(table.value)
place = Path(__file__).parent.parent / "crates/cli/assets/zh.json"
place.write_text(json.dumps(texts, ensure_ascii=False, indent=0) + "\n")
print(len(texts), "texts")
