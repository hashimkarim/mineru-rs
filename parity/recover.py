"""Stage `recover`: every way to read a region as a table, one by one, and the
one that is chosen.

The regions are the tables that are found, the areas between long rules, and
runs of lines. Each is read with all rules, with the horizontal ones only,
and with none, so that code runs that no table of the corpora needs."""
import json, logging, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from docvortex.analyzers.native.pdf import pipeline, table_detection as detection
from docvortex.analyzers.native.pdf._table_recovery import (
    aligned_numeric, banded_numeric, banded_rowspan, body_tracks, centered_values, column_groups, collapsed_rows,
    engine, grouped_rule_band, hierarchical, row_groups, rule_band, ruled_bands, sparse_hybrid, sparse_multiline,
    text, text_grid, text_quality, vector)
from docvortex.analyzers.native.pdf._table_recovery.contracts import NativeTableInput
from docvortex.analyzers.native.pdf.form_roles import normalize_page_forms
from docvortex.document.pdf import PDFDocument

logging.disable(logging.CRITICAL)
MOST = int(os.environ.get("REGIONS", "16"))


def regions(source):
    """At most `MOST` areas between rules and `MOST` runs of lines."""
    width, height = source.page_size
    output = [t.core_bbox or t.bbox for t in detection._detect_table_candidates(source)]
    rails = sorted(r.bbox for r in source.drawing_lines if r.orientation == "horizontal" and r.bbox[2] - r.bbox[0] >= 80)
    rails.sort(key=lambda b: b[1])
    pairs = []
    for i, a in enumerate(rails):
        for b in rails[i + 2:i + 12]:
            if abs(a[0] - b[0]) <= 2 and abs(a[2] - b[2]) <= 2 and b[3] - a[1] >= 30:
                pairs.append((max(0.0, a[0] - 1), max(0.0, a[1] - 0.5), min(width, a[2] + 1), min(height, b[3] + 0.5)))
    step = max(1, -(-len(pairs) // MOST))
    output.extend(pairs[::step])
    boxes = sorted((l.bbox for l in source.lines), key=lambda b: (b[1], b[0]))
    runs = []
    for i in range(0, len(boxes), 8):
        run = boxes[i:i + 20]
        runs.append((max(0.0, min(b[0] for b in run) - 2), max(0.0, min(b[1] for b in run) - 2),
                     min(width, max(b[2] for b in run) + 2), min(height, max(b[3] for b in run) + 2)))
    step = max(1, -(-len(runs) // MOST))
    output.extend(runs[::step])
    return output


def show(c):
    """A candidate with those of its notes that the engine reads; the others
    are only for its log."""
    if c is None:
        return None
    issues = [i for i in c.issues if i.startswith("evidence=") or i == "ambiguous_separator_ratio=0.0000"]
    return [c.source, c.rows, c.cols, c.score, c.text_capture, c.structure_support, c.row_stability,
            c.column_stability, c.order_consistency, issues,
            [[x.row, x.col, x.rowspan, x.colspan, x.bbox, x.content, list(x.source_char_indices)] for x in c.cells]]


def read(table):
    t = text.build_native_table_text(table)
    if t is None:
        return None
    a = aligned_numeric.regroup_numeric_text(t)
    nested = hierarchical.find_nested_table_evidence(table, t)
    lists = {
        "vector": vector.build_vector_candidates(table, t), "hybrid": sparse_hybrid.build_sparse_hybrid_candidates(table, t),
        "rule_band": rule_band.build_rule_band_candidates(table, t),
        "multiline": sparse_multiline.build_sparse_multiline_candidates(table, t),
        "text": text_grid.build_text_candidates(table, t) if len(t.rows) >= 2 else [],
    }
    single = {
        "aligned": aligned_numeric.build_aligned_numeric_candidate(table, a),
        "banded": banded_numeric.build_banded_numeric_candidate(table, t, {}) if len(t.rows) >= 2 else None,
        "pairs": banded_rowspan.build_banded_rowspan_candidate(table, t, a),
        "body": body_tracks.build_body_track_candidate(table, t),
        "centered": centered_values.build_centered_value_candidate(table, t),
        "heads": column_groups.build_column_group_candidate(table, t, None),
        "row_groups": row_groups.build_row_group_candidate(table, t),
        "corridors": ruled_bands.build_ruled_interleaved_band_candidate(table, t),
        "nested": hierarchical.build_hierarchical_candidate(table, t, nested),
    }
    found = [c for name in lists for c in lists[name]] + [c for c in single.values() if c is not None]
    result = engine.recover_native_pdf_table(table)
    return {
        "rows": [[r.bbox, [k.text for k in r.tokens]] for r in t.rows], "size": [t.median_glyph_width, t.median_glyph_height],
        "garbled": text_quality.measure_table_input_quality(table).rejected,
        "regions": [[r.bbox, show(r.child)] for r in nested],
        "found": {k: [show(c) for c in v] for k, v in lists.items() if v}
                 | {k: [show(v)] for k, v in single.items() if v is not None},
        "refined": [show(banded_rowspan.refine_repeated_body_bands(table, t, c)) for c in found],
        "joined": [bool(collapsed_rows._collapsed_body_rows_reason(c, t)) for c in found],
        "grouped": [show(column_groups.build_column_group_candidate(table, t, c)) for c in found],
        "html": result and result.html,
    }


def attempt(table):
    """What is read, or that Python stopped: the port has no such line then."""
    try:
        return {"read": read(table)}
    except IndexError as error:
        return {"raised": repr(error)}


def main(path):
    try:
        document = PDFDocument(open(path, "rb").read())
        document.page_count
    except Exception:
        print(json.dumps({"file": path, "error": True}))
        return
    sources = pipeline._collect_document_sources(document).page_sources
    normalize_page_forms(sources)
    for i, source in enumerate(sources):
        rules = engine.coerce_native_table_rules(source.drawing_lines)
        paths = engine.coerce_native_table_rectangles(source.path_infos)
        for bbox in regions(source):
            for name, own in (("all", rules), ("across", tuple(r for r in rules if r.orientation == "horizontal")), ("none", ())):
                if name != "all" and len(own) == len(rules):
                    continue
                table = NativeTableInput(bbox, source.page_size, 0, tuple(source.chars), own, paths if name != "none" else ())
                print(json.dumps({"file": path, "page": i, "bbox": bbox, "rules": name, **attempt(table)}, ensure_ascii=False))


if __name__ == "__main__":
    for path in sys.argv[1:]:
        main(path)
