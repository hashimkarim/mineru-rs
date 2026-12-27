"""Stage `recover_made`: as `recover`, for the tables that DocVortex's own
tests are about and changed ones (parity/upstream/record_tables.py)."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from recover import attempt
from docvortex.analyzers.native.pdf._table_recovery.contracts import NativeTableInput, NativeTableRectangle, NativeTableRule

logging.disable(logging.CRITICAL)
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8"):
        t = json.loads(line)
        rules = tuple(NativeTableRule(tuple(b), w, o) for b, w, o in t["rules"])
        paths = tuple(NativeTableRectangle(tuple(b), n, f, s) for b, n, f, s in t["paths"])
        table = NativeTableInput(tuple(t["bbox"]), tuple(t["page"]), t["angle"], tuple(t["chars"]), rules, paths)
        print(json.dumps({"id": t["id"], **attempt(table)}, ensure_ascii=False))
