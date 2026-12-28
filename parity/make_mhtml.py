"""make_mhtml.py FOLDER [COUNT]: random web archives, right and wrong ones."""
import base64, os, quopri, random, sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
random.seed(11)
R = random.random
pick = random.choice
PNG = base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAQAAAAECAIAAAAmkwkpAAAAE0lEQVR4nGP4zwAE/2EIwcLDAQCQsQ/xhr9I3AAAAABJRU5ErkJggg==")
GIF = base64.b64decode("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7")
SVG = b'<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><circle cx="9" cy="9" r="7" fill="red"/></svg>'
BASES = ["https://example.org/a/b.html", "http://example.org/", "file:///C:/x/y.htm", "cid:frame@x", "page.html", "", "https://example.org/a/b.html#top"]
NAMES = ["p.png", "img/q.gif", "/r.svg", "https://other.org/s.png", "../t.png", "u%20v.png", "w.png#f", "x.png?a=1&b=2"]
SUBJECTS = ["Plain subject", "=?utf-8?Q?Caf=C3=A9_au_lait?=", "=?utf-8?B?5Lit5paH?= =?utf-8?B?5qCH6aKY?=", "=?iso-8859-1?q?a=E9b?= then =?utf-8?Q?=41b?=",
            "a=?utf-8?Q?b?=c", "=?utf-8?X?a?= b", "=?nope?Q?=C3=A9?=", "=?utf-8?B?5Lit5paHx?=", "=?utf-8?Q?half", "  spaced   out  ", "", "=?utf-8*en?Q?lang?=",
            "=?utf-8?Q?one?=\r\n =?utf-8?Q?two?=", "folded\r\n\tline", "=?us-ascii?Q?=C3?=", "=?gb2312?B?1tDOxA==?=", "raw é", "=?utf-8?Q?a b?= c", "=?utf-8?Q??= x"]


def encode(data, kind):
    if kind == "base64": return base64.encodebytes(data).replace(b"\n", b"\r\n")
    if kind == "quoted-printable": return quopri.encodestring(data).replace(b"\n", b"\r\n")
    return data


def part(kind, data, location=None, ident=None, extra=()):
    if isinstance(data, str): data = data.encode()
    way = pick(["base64", "base64", "quoted-printable", "Base64 "]) if not kind.startswith("text/") else pick(["quoted-printable", "quoted-printable", "base64", "8bit", "7bit", "binary", None])
    body = encode(data, (way or "").strip().lower())
    if R() < 0.02: way = "x-unknown"
    if R() < 0.02: body = body.replace(b"=", b"=ZZ", 1)
    if R() < 0.02: body = body[: len(body) * 2 // 3]
    if R() < 0.02 and way == "base64": body = b"*!" + body
    head = [f"Content-Type: {kind}"]
    if way: head.append(f"Content-Transfer-Encoding: {way}")
    if location is not None: head.append(f"Content-Location: {location}")
    if ident is not None: head.append(f"Content-ID: {pick(['<%s>', '%s', ' <%s> ']) % ident}")
    head += extra
    if R() < 0.015: head.insert(1, pick(["no colon here", " leading blank", ": no name", "Bad Name: x", "From me"]))
    random.shuffle(head) if R() < 0.1 else None
    return "\r\n".join(head).encode() + b"\r\n\r\n" + body


COUNT = [0]


def multi(kind, parts, params="", head=()):
    COUNT[0] += 1
    mark = pick(["----=_Part_%d", "x%d", "a;b%d", "a b%d", "----MultipartBoundary--%d----"]) % COUNT[0]
    quoted = pick([mark, f'"{mark}" (a; comment)', f'"{mark}"x', f"{mark}; boundary=other"]) if R() < 0.1 else f'"{mark}"'
    text = [f'Content-Type: {kind};{pick([" ", chr(13) + chr(10) + chr(9)])}boundary={quoted}{params}'.encode(), *(h.encode() for h in head)]
    r = R()
    if r < 0.01: text[0] = f"Content-Type: {kind}".encode()
    if 0.01 < r < 0.02: text.append(b"Content-Transfer-Encoding: base64")
    if 0.02 < r < 0.04: text.append(b"Content-Transfer-Encoding: 8BIT")
    body = b"\r\n".join(text) + b"\r\n\r\n" + pick([b"", b"Preamble\r\n"])
    for one in parts: body += b"--" + mark.encode() + pick([b"", b"", b" "]) + b"\r\n" + one + b"\r\n"
    if R() > 0.015: body += b"--" + mark.encode() + b"--" + pick([b"\r\n", b"", b"\r\nafter\r\n"])
    return body


def image(names, ids):
    r = R()
    if r < 0.5: src = pick(names)
    elif r < 0.7: src = "cid:" + pick(ids)
    elif r < 0.8: src = "https://example.org/a/" + pick(names)
    else: src = pick(["missing.png", "", "cid:nobody", "data:image/gif;base64," + base64.b64encode(GIF).decode(), "https://example.org/none.png"])
    more = f' srcset="{pick(names)} 1x, {pick(names)} 2x"' if R() < 0.3 else ""
    text = f'<img src="{src}" alt="{pick(["", "seen"])}"{more}>'
    if R() < 0.2: text = f'<picture><source srcset="{pick(names)} 100w, none.png"><source srcset="{pick(names)}">{text}</picture>'
    return text


def page(names, ids, sheets):
    head = ""
    if R() < 0.6: head += f"<title>{pick(['The title', '', ' é '])}</title>"
    if R() < 0.15: head += f'<base href="{pick(["https://example.org/z/", "sub/", "//other.org/"])}">'
    if R() < 0.2: head += '<meta name="author" content="Someone">'
    for sheet in sheets: head += f'<link rel="stylesheet" href="{pick([sheet, sheet, "cid:css"])}">'
    body = ""
    for n in range(random.randint(1, 7)):
        body += pick([
            f"<h{random.randint(1, 3)}>Head {n} é</h{random.randint(1, 3)}>", f"<p class='k{n % 3}'>Text {n} <b>bold</b> 中文 {image(names, ids) if R() < .4 else ''}</p>",
            f"<p>{image(names, ids)}</p>", f"<div class='k1'>{image(names, ids)}</div>", f'<p><a href="{pick(["other.html", "#x", "cid:y", "https://a.org/"])}">link {n}</a></p>',
            f"<ul><li>one<li class='k2'>two {image(names, ids)}</ul>", f"<table><tr><td>1<td class='k1'>{image(names, ids)}<tr><td>3<td>4</table>"])
    return f"<html><head>{head}</head><body>{body}</body></html>"


def archive(depth=0):
    names = random.sample(NAMES, random.randint(1, 5))
    ids = [f"i{n}@x" for n in range(len(names))]
    sheets = ["s.css"] if R() < 0.4 else []
    charset = pick(["utf-8", "utf-8", "UTF-8", "gb18030", None, "nope"])
    kind = pick(["text/html", "text/html", "text/html", "application/xhtml+xml", "Text/HTML"])
    text = page(names, ids, sheets).encode("gb18030" if charset == "gb18030" else "utf-8")
    base = pick(BASES)
    root = part(kind + (f'; charset={pick([chr(34) + charset + chr(34), charset])}' if charset else ""), text, None if R() < 0.15 else base, pick([None, "root@x"]))
    if R() < 0.1: root = multi("multipart/alternative", [part("text/plain", "plain"), root] + ([part("text/plain", "last")] if R() < .3 else []))
    if R() < 0.1 and depth < 2: root = archive(depth + 1)
    if R() < 0.01: root = part("message/rfc822", b"Subject: x\r\n\r\nbody")
    parts = [root]
    for name, ident in zip(names, ids):
        data, sort = pick([(PNG, "image/png"), (GIF, "image/gif"), (SVG, "image/svg+xml"), (b"no picture", "image/png"), (PNG, "application/octet-stream")])
        location = pick([name, name, "https://example.org/a/" + name.lstrip("/"), None])
        parts.append(part(sort, data, location, pick([None, ident])))
    if R() < 0.02: parts.append(parts[-1])
    css = pick([".k1{font-weight:bold} .k2{display:none}", ".k1{font-style:italic}", "\ufeff.k0{text-decoration:underline}", ".k0{color:red;display:none}", "@import 'x.css'; .k2{font-weight:700}"])
    if sheets: parts.append(part(pick(["text/css", "text/css; charset=utf-8", "text/plain"]), css, "s.css", pick([None, "css"])))
    params = ""
    r = R()
    if r < 0.3: params = f';\r\n\ttype="text/html"'
    if r < 0.1: params += pick(['; start="<root@x>"', "; start=root@x", '; start="<nobody>"', "; start=<root@x>", "; start*0=root; start*1*=%40x", "; start*=utf-8''root%40x", '; start*="utf-8\'en\'root@x"', "; start", '; start="root\\@x"'])
    if R() < 0.08: parts.append(parts.pop(0))
    head = []
    if depth == 0:
        head = ["From: <Saved by Blink>", "MIME-Version: 1.0", "Date: Mon, 1 Jan 2024 10:00:00 -0000"]
        if R() < 0.8: head.append(f"Subject: {pick(SUBJECTS)}")
        if R() < 0.5: head.append(f"Snapshot-Content-Location: {pick(BASES)}")
    if R() < 0.1: head.append(f"Content-Location: {pick(BASES)}")
    return multi(pick(["multipart/related"] * 30 + ["Multipart/Related", "multipart/mixed"]), parts, params, head)


for n in range(int(sys.argv[2]) if len(sys.argv) > 2 else 2000):
    data = archive()
    if R() < 0.1: data = data.replace(b"\r\n", b"\n")
    if R() < 0.02: data = data[: random.randint(100, len(data))]
    with open(f"{out}/{n:04}.{pick(['mhtml', 'mht'])}", "wb") as file: file.write(data)
