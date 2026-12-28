"""make_documents.py FOLDER DRAWINGS [SEED]: random documents as MinerU's JSON, 100 per file,
that use every type of block and piece of text. Those that Python refuses are
left out."""
import base64, glob, io, json, os, random, sys

from docvortex.schema import MiddleJson
from metafile_render import render_metafile
from PIL import Image

out, drawings = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
random.seed(int(sys.argv[3]) if len(sys.argv) > 3 else 29)
pick, chance = random.choice, lambda share: random.random() < share

WORDS = ("a I the of and Figure word long-word co-operation 12 3.5 2024 $5 100% # * _x_ ** ` ~~ ~ ^ | \\ / < > & &amp; &lt;b&gt; <b> </b> <br> <!--x--> \" ' “q” ‘q’ — – … · • "
         "é ü ß ñ Ω α β ∑ ∫ ≤ → ° ² ﬁ 中文 数据 模型。 表格，（括号） ：； 日本語 テスト カタカナ 한국어 русский ελληνικά עברית العربية हिन्दी ไทย 😀 👩‍💻 𝑥 𝔸 e\u0301 \u00a0 \u200b \u2028 \x01 \x7f "
         "{ } [ ] ( ) [1] [a](b) ![x](y) \\alpha \\% #{1} ~a "
         "www.example.org http://a.org/x?y=1&z=2 https://b.com/(c). a.b@c.com x..y@z.org main.rs t.cn/x ftp://a.b example.com:80/path, http://1.2.3.4/ http://1.2.3.999 "
         "javascript:alert(1) C:\\dir\\file.txt \\begin{document} \\end{verbatim} -- --- ''").split(" ")
SPACES = [" "] * 12 + ["", "  ", "\t", "\n", "\r\n", "\r", "   \n "]
LATEX = ["x^2", "\\frac{a}{b}", "\\alpha + \\beta_1 = 3", "E = mc^2", "\\sum_{i=1}^{n} i", "\\int_0^1 f(x)\\,dx", "\\sqrt[3]{x}", "\\begin{array}{cc} a & b \\\\ c & d \\end{array}",
         "\\begin{aligned} a &= b \\\\ &= c \\tag{1} \\end{aligned}", "\\left( \\frac{1}{2} \\right]", "\\mathbf{R}^{n}", "\\text{if } x > 0", "a < b & c", "\\unknown{x}", "x\\]", "\\) y", "{", "}", "\\\\", "%", "$x$", " x ",
         "\\hat{x}", "\\overline{AB}", "\\mathrm{d}x", "\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix}", "\\begin{cases} 1 & x>0 \\\\ 0 & \\text{else} \\end{cases}", "x \\label{eq:1}", "\\newcommand{\\a}{b}\\a", "中文 x", "\\lim_{x \\to 0} \\sin x",
         "\\begin{eqnarray} a &=& b \\end{eqnarray}", "\\underbrace{a+b}_{c}", "\\binom{n}{k}", "a'", "\\cal{L}", "\\vec{v} \\cdot \\vec{w}", "\\boldsymbol{\\theta}", "\\operatorname{arg\\,max}", "\\xrightarrow{f}", "\\not=", "\\substack{a\\\\b}"]
STYLES = ["bold", "italic", "underline", "emphasis", "strikethrough", "superscript", "subscript"]
URLS = ["http://a.org/x y", "https://b.com/?a=1&b=\"c\"", "mailto:a@b.c", "tel:+1 2", "#one", "#two%20words", "#nowhere", "#Ü", "file.html#x", "ftp://a.b/c", "../up.pdf", "a%2e%2e/b", "http://中文.com/路径", "https://x.org/{a}~b%", "http://[::1]/", "?q"]
ANCHORS = ["one", "two words", "Ü", "a<b\"c", "one", " three ", "_Toc123", "x\x01y", "two-words", ""]


def picture(form, size=None):
    size = size or (random.randint(1, 40), random.randint(1, 40))
    image = Image.new(pick(["RGB", "RGB", "RGBA", "L", "1", "P"]) if form in ("png", "tiff") else "RGB", size)
    image.paste(random.randint(0, 200) if image.mode in "LP" else 1 if image.mode == "1" else tuple(random.randint(0, 255) for _ in image.getbands()), (0, 0, size[0] // 2 + 1, size[1]))
    data = io.BytesIO()
    image.save(data, form, **({"dpi": (random.choice([72, 96, 200, 300]),) * 2} if form in ("png", "jpeg") and chance(0.4) else {}))
    return f"data:image/{form};base64,{base64.b64encode(data.getvalue()).decode()}"


def vectors():
    found = []
    for path in sorted(glob.glob(os.path.join(drawings, "**", "*.[we]mf"), recursive=True)):
        if os.path.getsize(path) > 3000:
            continue
        try:
            data = render_metafile(open(path, "rb").read(), output_format="svg", dpi=200, size_hint=None).data
        except Exception:
            continue
        if len(data) < 20000:
            found.append("data:image/svg+xml;base64," + base64.b64encode(data).decode())
        if len(found) == 40:
            return found
    return found


PICTURES = [picture(form) for form in ("png", "jpeg", "webp", "gif", "bmp", "tiff") for _ in range(6)] + [picture("png", (1200, 40)), picture("jpeg", (300, 900)), picture("webp", (900, 700))] + vectors()
WRONG = ["data:image/png;base64,AAAA", "data:image/svg+xml;base64," + base64.b64encode(b"<svg xmlns='http://www.w3.org/2000/svg'/>").decode(), "data:image/heic;base64,AAAA"]


def words(most=12):
    text = pick(["", "", "", " ", "\t"])
    for _ in range(pick([1, 1, 2, 3, 5, most])):
        text += pick(WORDS) + pick(SPACES)
    return text if text else "x"


def spans(most=5, links=True):
    found = []
    for _ in range(pick([0, 1, 1, 1, 2, 3, most]) if links else random.randint(1, 3)):
        kind = random.random()
        if kind < 0.7:
            span = {"type": "text", "content": words()}
            if chance(0.35):
                span["styles"] = [style for style in random.sample(STYLES, random.randint(1, 3))]
                if {"superscript", "subscript"} <= set(span["styles"]):
                    span["styles"].remove("subscript")
        elif kind < 0.82:
            span = {"type": "equation_inline", "content": pick(LATEX)}
        elif kind < 0.88 or not links:
            span = {"type": "code_inline", "content": pick(["x = 1", "a`b", "``", " ", "<b>&", "f(x)\n g", "中文", "a|b"])}
        else:
            span = {"type": "hyperlink", "url": pick(URLS), "content": spans(3, False)}
        found.append(span)
    return found


CELLS = ["", " ", "a", "12", "3.5%", "<b>bold</b>", "x<br/>y", "<eq>x^2</eq>", "<eq>a &lt; b</eq> and", "中文", "&amp; &lt;", "<i>i<u>u</u></i>", "<a href='http://a.org/?x=1&amp;y'>link</a>", "<a href='#one'>in</a>", "<img src='{i}'>", "<img src=\"{i}\" alt='p &amp; q'/>",
         "<ul><li>a</li><li>b<ol start=3><li>c</li></ol></li></ul>", "<p>p1</p><p>p2</p>", "<table><tr><td>n</td><td>m</td></tr></table>", "<sup>2</sup><sub>i</sub>", "<code>c</code>", "<s>s</s>", "a|b", "$5", "line\nbreak", "<div>d</div>text", "<script>x</script>", "<span style='x'>s</span>", "long text that goes on for a while and needs several lines in a narrow cell", "_*#~", "<li>loose</li>"]


def image_source():
    return pick([pick(PICTURES), pick(PICTURES), "https://x.org/a.png", "images/none.png", "../up.png"]) if chance(0.8) else pick(WRONG)


def table():
    if chance(0.08):
        return pick(["", " ", "plain text", "a & b <c>", "<table></table>", "<table><tr></tr></table>", "<p>no table</p>", "<table><tr><td>open", "|a|b|\n|---|---|\n|1|2|", "text before <table><tr><td>1</td></tr></table> after"])
    rows, columns = random.randint(1, 6), random.randint(1, 5)
    taken, html = set(), []
    for row in range(rows):
        cells = ""
        for column in range(columns):
            if (row, column) in taken:
                continue
            down = pick([1, 1, 1, 1, 1, 2, 3]) if chance(0.4) else 1
            across = pick([1, 1, 1, 2, 3]) if chance(0.3) else 1
            across = min(across, columns - column) if chance(0.95) else across
            down = min(down, rows - row) if chance(0.95) else down
            taken |= {(row + y, column + x) for y in range(down) for x in range(across)}
            tag = "th" if row == 0 and chance(0.5) else "td"
            spanned = (f' rowspan="{down}"' if down > 1 else "") + (f' colspan="{across}"' if across > 1 else "")
            cells += f"<{tag}{spanned}>{pick(CELLS).replace('{i}', image_source())}</{tag}>"
        if chance(0.03):
            cells += "<td>more</td>"
        html.append(f"<tr>{cells}</tr>")
    if chance(0.2):
        html = [f"<thead>{html[0]}</thead><tbody>", *html[1:], "</tbody>"]
    return f"<table{pick(['', '', ' border=1'])}>{'<caption>c</caption>' if chance(0.05) else ''}{''.join(html)}</table>"


class Page:
    def __init__(self, has_boxes):
        self.index, self.has_boxes = 0, has_boxes

    def box(self, block, always=False):
        if self.has_boxes or always:
            x, y = random.uniform(0, 0.8), random.uniform(0, 0.8)
            block["bbox"] = [x, y, x + random.uniform(0.01, 0.2), y + random.uniform(0.01, 0.2)]
        return block

    def payload(self):
        kind = random.random()
        if kind < 0.55:
            return {"image_base64": pick(PICTURES)}
        if kind < 0.6:
            return {"image_base64": pick(WRONG)}
        if kind < 0.7:
            return {"image_url": pick(["https://x.org/a b.png", "http://x.org/?a=1&b=2"])}
        if kind < 0.75:
            return {"image_path": pick(["images/none.png", "a b/ü.jpg"])}
        return {}

    def anchored(self, block, share=0.2):
        if chance(share):
            block["anchor"] = pick(ANCHORS)
        return block

    def items(self, kind, depth=0):
        found, form = [], pick(["{n}. ", "- ", "({n}) ", "[{n}] ", "", "{a}. ", "{r}. ", "mixed", "1. ", "{n}) ", "* "])
        start = pick([1, 1, 1, 3, 999999])
        for number in range(random.randint(0, 5)):
            if depth < 3 and chance(0.15):
                found.append(self.list(kind, depth + 1))
                continue
            mark = pick(["1. ", "- ", "a) ", "", "iv. ", "  2.\t"]) if form == "mixed" else form
            value = start + number + (chance(0.1) and 2)
            mark = mark.format(n=value, a=chr(97 + value % 26), r=["i", "ii", "iii", "iv", "v", "vi", "vii"][value % 7])
            block = self.box({"type": kind, "content": [{"type": "text", "content": mark}] * bool(mark) + spans()})
            if chance(0.1):
                block["index"] = number
            found.append(block)
        return found

    def list(self, kind=None, depth=0):
        kind = kind or pick(["text", "text", "ref_text"])
        block = {"type": "list", "content": self.items(kind, depth)}
        if chance(0.8):
            block["sub_type"] = kind
        return self.box(block)

    def contents(self, depth=0):
        found = []
        for _ in range(random.randint(0, 5)):
            if depth < 3 and chance(0.2):
                found.append(self.contents(depth + 1))
                continue
            kind = pick(["text", "text", "doc_title", "paragraph_title"])
            block = {"type": kind, "content": spans() + ([{"type": "text", "content": pick(["\t12", "\tiv", "\tof 3", " 5", "\t \t7"])}] if chance(0.7) else [])}
            block |= {"level": 1} if kind == "doc_title" else {"level": random.randint(2, 6)} if kind == "paragraph_title" else {}
            found.append(self.box(self.anchored(block, 0.6)))
        return self.box({"type": "index", "content": found})

    def visual(self, kind):
        body = {"type": f"{kind}_body", "index": self.index, "content": ""}
        block = {"type": kind}
        if kind == "table":
            body |= {"content": table(), **self.payload()}
            if chance(0.3):
                block |= {"continues_prev": True} | ({"cell_merge": [random.randint(0, 1) for _ in range(random.randint(1, 5))]} if chance(0.5) else {})
        elif kind == "code":
            block["sub_type"] = pick(["code", "algorithm"])
            if block["sub_type"] == "code":
                block["guess_lang"] = pick(["python", "c++", "txt", "html", "C#", "x y", "js", "constructor", "objective_c", "中"])
                body["content"] = pick(["", "print('x')\n  if a < b & c:\n\ty", "```\nfence\n```", "a\x01b\r\nc", "\n\nx\n", "\\end{verbatim} $x$ %", "中文 = 1", "x" * 200])
            else:
                body |= {"type": "algorithm_body", "content": spans(8)}
        else:
            if chance(0.5):
                block["sub_type"] = pick(["flowchart", "bar", "natural_image", "a <b>", "line"])
            texts = ["a picture of a cat", "see www.a.org", "<p>para <b>b</b></p>", table(), "| a | b |\n|---|:-:|\n| 1 | x\\|y |", "|a|\n|-|", "a|b\n---|---\n1|2|3", "```mermaid\ngraph TD\nA[x <y>] --> B\n```", "```mermaid\npie\n```", "<eq>x</eq>", "text <br> more", "line 1\nline 2 $x$", "\x01"]
            body |= {"content": pick(texts) if chance(0.5) else "", **self.payload()}
        parts = [self.box(body, True) if self.has_boxes else body]
        for name in ("caption", "footnote"):
            for number in range(pick([0, 0, 1, 1, 2])):
                part = self.anchored({"type": f"{kind}_{name}", "index": self.index + number + 1, "content": spans()})
                parts.insert(random.randint(0, len(parts)), self.box(part)) if chance(0.5) else parts.append(self.box(part))
        block["content"] = parts
        if self.has_boxes:
            boxes = [part["bbox"] for part in parts]
            block["bbox"] = [min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)]
        return block

    def block(self):
        kind = pick(["text"] * 6 + ["ref_text", "doc_title", "paragraph_title", "paragraph_title", "header", "footer", "page_number", "aside_text", "page_footnote", "equation", "equation", "list", "list", "index", "image", "image", "table", "table", "table", "chart", "code"])
        if kind in ("image", "table", "chart", "code"):
            block = self.visual(kind)
        elif kind == "list":
            block = self.list()
            block |= {"continues_prev": True} if chance(0.3) else {}
        elif kind == "index":
            block = self.contents()
        elif kind == "equation":
            block = self.box({"type": kind, "content": pick(LATEX) if chance(0.8) else pick(["", " "]), **self.payload()})
        else:
            block = self.box({"type": kind, "content": spans()})
            if kind in ("text", "ref_text") and chance(0.3):
                block["continues_prev"] = chance(0.8)
            if kind in ("text", "doc_title", "paragraph_title", "page_footnote"):
                self.anchored(block)
            if kind == "doc_title":
                block["level"] = 1
            if kind == "paragraph_title":
                block["level"] = random.randint(2, 6)
        block["index"] = self.index
        self.index += random.randint(4, 6)
        return block


def document():
    suffix = pick(["pdf", "docx", "docx", "pptx", "html", "xlsx", "epub", "ofd"])
    pages = []
    number = pick([0, 0, 0, 3])
    for _ in range(pick([1, 1, 2, 3])):
        page = Page(suffix in ("pdf", "ofd") or chance(0.1))
        pages.append({"page_idx": number, "blocks": [page.block() for _ in range(pick([0, 1, 2, 5, 12]))]})
        number += pick([1, 1, 1, 2])
    properties = {}
    for name in ("title", "subject", "description", "publisher"):
        if chance(0.3):
            properties[name] = pick(["A title", "a & <b>", "标题", "x\ny", "{x} % #"])
    for name in ("authors", "keywords", "languages", "identifiers"):
        if chance(0.3):
            properties[name] = random.sample(["Ann", "B & C", "李", "en", "zh-CN", "urn:x:1"], 2)
    if chance(0.3):
        properties["created_at"] = pick(["2020", "2021-03-04", "2021-03-04T05:06:07Z", "2021-03-04T05:06:07+08:00"])
        properties["modified_at"] = pick(["2022", "2022-03", "2022-03-04T05:06:07.5+01:00"])
    extensions = {"mineru": {"tier": "basic", "parse_mode": "txt"}}
    if suffix in ("pdf", "ofd") and chance(0.8):
        sizes = [(595, 842), (612, 792), (842, 595), (200, 1000), (3000, 2000)]
        layout = [{"page_idx": page["page_idx"], **dict(zip(("width_pt", "height_pt"), pick(sizes)))} for page in pages]
        for page, own in zip(pages, layout):
            pictures = [block["index"] for block in page["blocks"] if block["type"] in ("image", "table", "chart", "equation")]
            if pictures and chance(0.3):
                own["image_rotations"] = {str(pick(pictures)): pick([90, 180, 270])}
        extensions["docvortex_layout"] = {"version": 1, "pages": layout}
    return {"metadata": {"file_suffix": suffix, "producer": {"name": "mineru", "version": "4.5.6"}, "document": properties}, "extensions": extensions, "pages": pages,
            "is_full_document": chance(0.8), "schema": "docvortex.middle", "schema_version": "2.1"}


refused = {}
for number in range(20):
    with open(os.path.join(out, f"{number}.jsonl"), "w", encoding="utf-8") as file:
        done = 0
        while done < 100:
            value = document()
            try:
                MiddleJson.from_dict(value)
            except ValueError as error:
                reason = str(error).split("\n")[2][:90] if "\n" in str(error) else str(error)[:90]
                refused[reason] = refused.get(reason, 0) + 1
                continue
            file.write(json.dumps({"middle": value}, ensure_ascii=False) + "\n")
            done += 1
print("refused:", refused)
