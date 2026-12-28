"""make_html.py FOLDER: random HTML: wrong nesting, references, scripts, encodings."""
import os, random, sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
random.seed(11)
TAGS = ("html head body title meta link base script style p div span a b i u s em strong h1 h2 h3 ul ol li dl dt dd table thead tbody tfoot tr td th "
        "caption col colgroup form input select option textarea pre code br hr img figure figcaption section article main nav footer header aside "
        "noscript iframe frameset frame noframes object xmp plaintext listing math mi mrow svg text font center sub sup v:shape o:p template address "
        "blockquote fieldset legend optgroup menu dir tt small strike big").split()
ATTRS = ['class="a b"', "id=x", "id='y'", "href=#x", 'href="http://a.b/?a=1&copy=2&amp;c=3"', "checked", 'title="a &lt; b &#x41; &notit; &not"', "style='display:none'",
         "a/b=c", '"', "=x", "x=", 'x="', "CLASS=C", "id=again", "nowrap", "data-x='\"'", 'content="text/html; charset=utf-8"', 'http-equiv="Content-Type"', "charset=windows-1252",
         "/", "xml:lang=en", "lang=\x00", "ünï=ö", "colspan=2"]
TEXTS = ["word", " ", "\n", "\t two  words ", "&amp;", "&nbsp;", "&copy", "&copyx", "&notin;", "&notit;", "&#65;", "&#x1F600;", "&#0;", "&#128;", "&#xD800;", "&#99999999;", "&#;", "&#x;", "&", "& b",
         "&unknown;", "<", "< b", "<>", "</>", "</ x>", "<!x>", "<?php echo ?>", "<!-- c -->", "<!-->", "<!--->", "<!-- a -- b --!>", "<!DOCTYPE html>", "\r\n", "\r", "\x00", "é", "日本", "😀",
         "\x80", "]]>", "<![CDATA[x]]>", "&AMP", "&gt", "&lt;b&gt;", "\x0b", "\x0c"]
for n in range(3000):
    parts = []
    if random.random() < 0.3: parts.append(random.choice(["<!DOCTYPE html>", "<?xml version='1.0'?>", "\n<!-- x -->", '<?xml version="1.0" encoding="iso-8859-1"?>', "\ufeff"]))
    if random.random() < 0.3: parts.append(random.choice(['<meta charset="utf-8">', "<meta charset=gbk>", '<meta http-equiv="Content-Type" content="text/html; charset=iso-8859-2">', '<meta http-equiv=content-type content="text/html; charset = koi8-r">', "<meta charset=nothing>", "<meta charset=shift_jis>", "<meta charset=windows-1251>", "<meta charset=gb2312>"]))
    for _ in range(random.choice([3, 10, 40, 150])):
        kind = random.random()
        if kind < 0.45:
            attrs = "".join(" " + random.choice(ATTRS) for _ in range(random.choice([0, 0, 0, 1, 2, 4])))
            name = random.choice(TAGS)
            parts.append("<" + (name.upper() if random.random() < 0.1 else name) + attrs + random.choice([">", ">", ">", "/>", " / >", "" if random.random() < 0.1 else ">"]))
        elif kind < 0.7:
            parts.append("</" + random.choice(TAGS) + random.choice([">", ">", ">", " >", " a=b>"]))
        elif kind < 0.72:
            parts.append("<script>" + random.choice(["a<b", "<!-- <script>x</script> -->", "</scriptx>", "<!--", "'</script>'"]) + random.choice(["</script>", "</SCRIPT >", ""]))
        else:
            parts.append(random.choice(TEXTS))
    data = "".join(parts).encode(random.choice(["utf-8", "utf-8", "utf-8", "gbk", "iso-8859-2", "utf-16", "cp1252", "latin-1", "shift_jis", "utf-32", "koi8-r"]), "ignore")
    if random.random() < 0.05: data = b"<div>" * random.choice([200, 254, 255, 256, 300]) + data
    if random.random() < 0.1:
        at = random.randint(0, len(data)); data = data[:at] + bytes([random.randint(0, 255)]) + data[at:]
    open(os.path.join(out, f"{n}.html"), "wb").write(data)
