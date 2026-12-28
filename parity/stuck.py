"""Stage `stuck`: whether the formula model is stopped after a row of tokens
because it writes the same again and again."""
import json, sys
import numpy as np
from mineru.model.mfr.onnx_draft import LIMIT, commit_block

SPACING = np.tile([[82, 2105], [2105, 82]], (1, 128))


def is_stopped(row):
    ids = np.ones((1, LIMIT + 1), dtype=np.int64)
    ids[0, :len(row) - 1] = row[:-1]
    active, cursor = np.ones(1, dtype=bool), np.array([len(row) - 2])
    main = np.array([[row[-1], 1, 1]])
    draft = np.array([[1, 1]])
    commit_block(ids, np.arange(1), cursor, active, np.zeros((1, 1), dtype=np.int64), draft, main, draft.copy(), SPACING)
    return not active[0]


for number, line in enumerate(open(sys.argv[1])):
    print(json.dumps({"row": number, "stopped": bool(is_stopped(json.loads(line)))}))
