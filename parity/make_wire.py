"""make_wire.py FOLDER RESULTS…: pages that MinerU writes from files with
results, whole ones and ones with something changed that it never writes."""
import json, logging, os, random, re, sys

logging.disable(logging.CRITICAL)
from docvortex.export.files import materialize_middle, validate_materialized_assets
from docvortex.export.html import embed_html_images
from loguru import logger
from mineru.render.contracts import RenderMode
from mineru.render.html import render_html
from mineru.types import MiddleJson

logger.remove()
random.seed(6)
R, pick = random.random, random.choice
TAG = re.compile(r"<(/?)([a-z][a-z0-9]*)((?:\s[^<>]*)?)>")
ATTRIBUTE = re.compile(r'\s([a-z-]+)(?:="([^"<>]*)")?')
NAMES = "div p span ul ol li figure figcaption h1 h2 h3 pre code details summary nav a section hr table math img b".split()
KINDS = ("text ref_text doc_title paragraph_title header footer page_number aside_text page_footnote equation list index image table chart code "
         "algorithm image_body image_caption image_footnote table_body table_caption table_footnote chart_body chart_caption code_body code_caption "
         "code_footnote algorithm_body Text nothing").split()
CLASSES = ("docvortex-block docvortex-page docvortex-list docvortex-list--explicit docvortex-list--reference docvortex-list-content docvortex-list-marker "
           "docvortex-image docvortex-chart-image docvortex-table-image docvortex-equation-image docvortex-details docvortex-flowchart docvortex-index "
           "docvortex-flowchart-details docvortex-table-text docvortex-raw-fallback docvortex-algorithm docvortex-visual-body other").split()
VALUES = {
    "data-block-type": KINDS, "class": CLASSES, "data-block-sub-type": ["text", "ref_text", "code", "algorithm", "chart", "x y", ""],
    "data-page-idx": ["0", "1", " 2 ", "01", "-1", "x", "+1", "٣"], "data-block-index": ["0", "3", " 4", "007", "-0", "1_0", ""],
    "data-level": ["1", "2", " 3 ", "+4", "0_5", "6", "7", "0", "x", "٢"], "start": ["0", "5", "-3", "x", " 7 ", "03"],
    "data-anchor": ["a", "", " b ", "heading"], "id": ["a", " b ", ""], "href": ["#a", "#%61", "# b", "https://example.org/", "#"],
    "data-guess-lang": ["", "python", "txt"], "data-formula-display": ["block", "inline", "x"], "data-render-mode": ["default", "full", "Default", ""],
    "data-docvortex-html-version": ["1", " 1 ", "2", "", "1.0"],
}
PIECES = ["text", " ", "&nbsp;", "<!-- c -->", "<b>b</b>", "<p>p</p>", "<br>", "<hr>", '<img src="data:image/png;base64,iVBORw0KGgo=" alt="x">', "<sup>1</sup>",
          '<a href="#a">to a</a>', '<math display="block" data-block-type="equation" data-formula-display="block" data-docvortex-latex="x^2"></math>',
          '<math data-block-type="equation" data-formula-display="inline" data-docvortex-latex="y_1"></math>', "<math><mi>z</mi></math>", "<script>s()</script>",
          '<div class="docvortex-block">x</div>', "<span hidden>h</span>", '<li data-block-type="text"><span class="docvortex-list-content">item</span></li>',
          '<span class="docvortex-list-marker">7)</span>', "<table><tr><td>c</td></tr></table>", '<i style="color:red">i</i>', "&amp;lt;", "<svg><text>s</text></svg>"]


def changed_tag(match):
    close, name, attributes = match.groups()
    found = ATTRIBUTE.findall(attributes)
    way = R()
    if way < 0.15 or not found and way < 0.6: return ""
    if way < 0.25: return match[0] * 2
    if way < 0.35 or not found: return f"<{close}{pick(NAMES)}{attributes}>"
    at = random.randrange(len(found))
    key, value = found[at]
    if way < 0.5: del found[at]
    elif way < 0.56: found.append((pick(list(VALUES)), pick(pick(list(VALUES.values())))))
    elif key == "class" and way < 0.75: found[at] = (key, pick([f"{value} {pick(CLASSES)}", value.upper(), " ".join(value.split()[::-1]), value.split(" ")[0]]))
    elif key in VALUES: found[at] = (key, pick(VALUES[key]))
    else: found[at] = (key, pick(["", "x", f" {value} "]))
    return f"<{close}{name}" + "".join(f' {key}="{value}"' for key, value in found) + ">"


def change(html):
    """The page with something else in or around its article."""
    start, end = html.index("<article"), html.index("</article>") + 10
    before, inner, after = html[:start], html[start:end], html[end:]
    for _ in range(pick([1, 1, 1, 2, 3])):
        tags = list(TAG.finditer(inner))
        if not tags: break
        # The marks say more than the tags in tables.
        marked = [tag for tag in tags if "docvortex" in tag[0] or "data-" in tag[0]] if R() < 0.7 else tags
        tag = pick(marked or tags)
        way = R()
        if way < 0.6: inner = inner[: tag.start()] + changed_tag(tag) + inner[tag.end():]
        elif way < 0.85: inner = inner[: tag.end()] + pick(PIECES) + inner[tag.end():]
        elif way < 0.92:
            other = pick(tags)
            a, b = sorted((tag.start(), other.start()))
            if b - a < 3000: inner = inner[:a] + inner[b:]
        else:
            other = pick(tags)
            a, b = sorted((tag.start(), other.start()))
            if b - a < 3000: inner = inner[:b] + inner[a:b] + inner[b:]
    if R() < 0.05: before += pick(PIECES)
    if R() < 0.05: after = pick(PIECES) + after
    if R() < 0.05: before, after = before + "<main><div>", pick(["", " ", "x"]) + "</div></main>" + after
    return before + inner + after


def old_flowcharts(html):
    """Flowcharts as earlier versions wrote them."""
    form = re.compile(r'(?:<img class="docvortex-image"([^>]*)>)?(<details class="docvortex-details docvortex-flowchart-details">)<summary>[^<]*</summary>'
                      r'(<div class="docvortex-flowchart"[^>]*><div class="docvortex-flowchart-canvas"[^>]*></div>)</div>')
    return form.sub(lambda m: m[3] + (f'<img class="docvortex-flowchart-fallback"{m[1]}>' if m[1] else "") + f"</div>{m[2]}<summary>flowchart source</summary>", html)


def pages(middle):
    options = dict(mode=pick([RenderMode.DEFAULT, RenderMode.FULL]), include_source_map=R() < 0.7, standalone=R() < 0.9)
    if R() < 0.6:
        middle, assets = materialize_middle(middle)
        validate_materialized_assets(middle, assets)
        html = embed_html_images(render_html(middle, **options), assets)
    else:
        html = render_html(middle, asset_base_url=pick(["", "a b", "https://example.org/x"]), **options)
    if R() < 0.3: html = old_flowcharts(html)
    yield html
    for _ in range(2): yield change(html)


folder = sys.argv[1]
os.makedirs(folder, exist_ok=True)
count = 0
for path in sys.argv[2:]:
    for line in open(path, encoding="utf-8"):
        value = json.loads(line)
        if "middle" not in value: continue
        try:
            for html in pages(MiddleJson.from_dict(value["middle"])):
                if len(html) > 300_000: continue
                with open(f"{folder}/{count}.html", "w", encoding="utf-8", errors="replace") as file: file.write(html)
                count += 1
        except ValueError:
            pass
print(count)
