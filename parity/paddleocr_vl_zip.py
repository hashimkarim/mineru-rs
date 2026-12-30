"""paddleocr_vl_zip.py REFERENCE PORT KNOWN < files: see paddleocr_vl_zip.sh."""
import base64, collections, hashlib, html, json, os, re, sys

KINDS = {
    "text": "text", "vertical_text": "text", "abstract": "text", "figure_title": "text", "vision_footnote": "text",
    "doc_title": "doc_title", "paragraph_title": "paragraph_title", "reference_content": "ref_text", "content": "index",
    "algorithm": "code", "table": "table", "display_formula": "equation", "inline_formula": "equation", "image": "image",
    "chart": "chart", "seal": "image", "header": "header", "header_image": "header", "footer": "footer",
    "footer_image": "footer", "number": "page_number", "aside_text": "aside_text", "footnote": "page_footnote",
}
PICTURE = re.compile(r'(<img src=")([^"]*)')


def without_addresses(text):
    return PICTURE.sub(r"\1", text)


def letters(text):
    """Only what does not depend on how a text is marked up."""
    text = re.sub(r"</?[a-z][^<>]*>", "", html.unescape(text))
    return re.sub(r"[^\w]", "", re.sub(r"\\[()\[\]]", "", text))


def check(ref, port):
    """What is wrong with the archive of a file."""
    if "error" in port[0]:
        yield "error: " + port[0]["error"]
        return
    plain, files = port[0].get("markdown"), {line["name"]: line["content"] for line in port[1:]}
    if len(files) != len(port) - 1:
        yield "a file is there twice"
    if missing := {"markdown.md", "structured_content.json", "middle_json.json"} - files.keys():
        yield f"without {missing}"
        return
    markdown, pages = files["markdown.md"], files["structured_content.json"]["pages"]
    wanted = [line["markdown"] for line in ref if "markdown" in line][0]
    if not without_addresses(wanted) == without_addresses(markdown) == without_addresses(plain):
        yield "another Markdown"
    pictures = {name: content for name, content in files.items() if name.startswith("images/")}
    if len(pictures) != len(files) - 3:
        yield "a file that does not belong there"
    linked = [address for _, address in PICTURE.findall(markdown)]
    embedded = [address for _, address in PICTURE.findall(plain)]
    if set(linked) != set(pictures):
        yield f"pictures {sorted(set(linked) ^ set(pictures))}"
        return
    for address, data in zip(linked, embedded):
        data = base64.b64decode(data.removeprefix("data:image/jpeg;base64,"))
        if pictures[address] != {"size": len(data), "digest": hashlib.sha256(data).hexdigest()[: len(pictures[address]["digest"])]}:
            yield f"another picture: {address}"
    steps = {(line["page"], line["step"]): line["value"] for line in ref if "step" in line}
    if [page["page_idx"] for page in pages] != sorted({page for page, _ in steps}):
        yield "other pages"
        return
    drawn = [steps[page, "drawn"]["size"] for page in sorted({page for page, _ in steps})]
    for name in ("structured_content.json", "middle_json.json"):
        content = files[name]
        layout = content["extensions"]["docvortex_layout"]["pages"]
        if content["metadata"]["document"]["page_count"] != len(pages) or content["is_full_document"] is not True:
            yield f"{name}: another number of pages"
        if [page["page_idx"] for page in layout] != list(range(len(pages))) or any(
            abs(page[side] - pixels * 72 / 200) > 1
            for page, size in zip(layout, drawn)
            for side, pixels in zip(("width_pt", "height_pt"), size)
        ):
            yield f"{name}: pages of another size"
    middle = files["middle_json.json"]["pages"]
    if any(b["index"] != at for page in middle for at, b in enumerate(page["blocks"])) or [
        page["page_idx"] for page in middle
    ] != list(range(len(pages))):
        yield "middle_json.json: other numbers of blocks or pages"
    shown, places = [], [page["blocks"] for page in middle]
    for page, blocks in enumerate(places):
        if [(b["type"], b["bbox"], b.get("level")) for b in blocks] != [
            (b["type"], b["bbox"], b.get("level")) for b in pages[page]["blocks"]
        ]:
            yield f"page {page}: the two JSON files differ"
    for page in pages:
        number = page["page_idx"]
        width, height = steps[number, "drawn"]["size"]
        regions = [r for r in steps[number, "read"] if r["label"] != "formula_number"]
        blocks = page["blocks"]
        if [KINDS[r["label"]] for r in regions] != [b["type"] for b in blocks]:
            yield f"page {number}: other kinds or another order"
            continue
        for region, block in zip(regions, blocks):
            x0, y0, x1, y1 = block["bbox"]
            if not (0 <= x0 < x1 <= 1 and 0 <= y0 < y1 <= 1):
                yield f"page {number}: a block is not within its page: {block['bbox']}"
            size = (width, height, width, height)
            if any(abs(value - own / whole) > 0.0006 for value, own, whole in zip(block["bbox"], region["box"], size)):
                yield f"page {number}: {block['bbox']} is not {region['box']}"
            if letters(block["content"]) != letters(region["content"]) and block["type"] != "code":
                yield f"page {number}: another text: {block['content'][:80]!r} for {region['content'][:80]!r}"
            if block["type"] == "table" and "<table" in region["content"] and not block["content"].startswith("<table"):
                yield f"page {number}: a table that is not HTML"
            shown += [block["image_source"]] if "image_source" in block else [a for _, a in PICTURE.findall(block["content"])]
    if shown != linked:
        yield "the blocks show other pictures than the Markdown"


def main():
    ref, rs, known = sys.argv[1], sys.argv[2], int(sys.argv[3])
    counts, unanswered, wrong, files = collections.Counter(), [], [], 0
    for file in map(str.strip, sys.stdin):
        files += 1
        name = hashlib.md5(file.encode()).hexdigest()[:12] + ".jsonl"
        try:
            sides = [[json.loads(line) for line in open(os.path.join(folder, name), encoding="utf-8")] for folder in (ref, rs)]
            found = list(check(*sides)) if sides[1] else ["nothing was written"]
        except (OSError, ValueError, KeyError, IndexError, TypeError) as error:
            found = [f"{type(error).__name__}: {error}"]
        if found and "Python has no " in found[0]:
            unanswered.append(os.path.basename(file))
        elif found:
            wrong.append(f"{os.path.basename(file)}: {found[0][:300]}" + (f" and {len(found) - 1} more" if found[1:] else ""))
        else:
            for line in sides[1]:
                if line.get("name") == "structured_content.json":
                    counts += collections.Counter(b["type"] for page in line["content"]["pages"] for b in page["blocks"])
                    counts["pages"] += len(line["content"]["pages"])
                counts["pictures"] += line.get("name", "").startswith("images/")
    print("\n".join(wrong[:15]))
    print(f"{files - len(wrong) - len(unanswered)} of {files} files good, {len(unanswered)} without recorded answers: {unanswered}")
    print(", ".join(f"{count} {name}" for name, count in counts.most_common()))
    good = files and not wrong and len(unanswered) == known
    print("PASS" if good else "FAIL")
    sys.exit(not good)


main()
