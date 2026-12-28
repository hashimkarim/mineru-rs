"""make_svg.py FOLDER [FILE…]: random drawings as data URIs, links and inline in HTML, and the given SVG files."""
import base64, os, random, sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
random.seed(5)
R = random.random


def number(low=-20, high=220):
    return random.choice([f"{random.randint(low, high)}", f"{random.uniform(low, high):.2f}"])


def paint():
    return random.choice(["red", "#0a8", "#12345678", "rgb(10, 200, 30)", "none", "url(#g)", "url(#r)", "currentColor", "hsl(120, 50%, 40%)", "url(#missing) blue"])


def style():
    parts = [f'fill="{paint()}"']
    if R() < 0.5: parts.append(f'stroke="{paint()}" stroke-width="{number(0, 12)}"')
    if R() < 0.2: parts.append(f'stroke-dasharray="{number(1, 9)} {number(1, 9)}" stroke-linecap="{random.choice(["butt", "round", "square"])}"')
    if R() < 0.2: parts.append(f'stroke-linejoin="{random.choice(["miter", "round", "bevel"])}"')
    if R() < 0.3: parts.append(f'opacity="{R():.2f}"')
    if R() < 0.3: parts.append(f'transform="{random.choice(["rotate(20)", "translate(9 -4) scale(1.3)", "skewX(12)", "matrix(1 .2 -.3 1 4 5)"])}"')
    if R() < 0.1: parts.append('fill-rule="evenodd"')
    if R() < 0.1: parts.append('clip-path="url(#c)"')
    if R() < 0.1: parts.append('mask="url(#m)"')
    if R() < 0.1: parts.append('filter="url(#f)"')
    return " ".join(parts)


def shape(depth=0):
    kind = random.choice("rect circle ellipse line polygon path path g text use image".split())
    n = number
    if kind == "rect": return f'<rect x="{n()}" y="{n()}" width="{n(1)}" height="{n(1)}" rx="{n(0, 20)}" {style()}/>'
    if kind == "circle": return f'<circle cx="{n()}" cy="{n()}" r="{n(1, 90)}" {style()}/>'
    if kind == "ellipse": return f'<ellipse cx="{n()}" cy="{n()}" rx="{n(1, 90)}" ry="{n(1, 90)}" {style()}/>'
    if kind == "line": return f'<line x1="{n()}" y1="{n()}" x2="{n()}" y2="{n()}" stroke="black" {style()}/>'.replace(' stroke="black"', "", 1)
    if kind == "polygon": return f'<polygon points="{" ".join(n() + "," + n() for _ in range(random.randint(3, 8)))}" {style()}/>'
    if kind == "path":
        d = f"M{n()} {n()}"
        for _ in range(random.randint(1, 7)):
            d += random.choice([f"L{n()} {n()}", f"c{n()} {n()} {n()} {n()} {n()} {n()}", f"Q{n()} {n()} {n()} {n()}", f"A{n(1, 60)} {n(1, 60)} 30 {random.randint(0, 1)} {random.randint(0, 1)} {n()} {n()}", "Z", f"h{n()}", f"V{n()}"])
        return f'<path d="{d}" {style()}/>'
    if kind == "g": return f'<g {style()}>{"".join(shape(depth + 1) for _ in range(3 if depth < 2 else 0))}</g>'
    if kind == "text": return f'<text x="{n()}" y="{n()}" font-size="20">Text {n()}</text>'
    if kind == "use": return f'<use href="#s" x="{n()}" y="{n()}" {style()}/>'
    return f'<image x="{n()}" y="{n()}" width="40" height="30" href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAAECAIAAAAmkwkpAAAAE0lEQVR4nGP4zwAE/2EIwcLDAQCQsQ/xhr9I3AAAAABJRU5ErkJggg=="/>'


DEFS = """<defs><linearGradient id="g" x1="0" x2="1" y2=".5"><stop offset="0" stop-color="gold"/><stop offset=".6" stop-color="navy" stop-opacity=".5"/><stop offset="1" stop-color="#fff"/></linearGradient>
<radialGradient id="r" cx=".4" fy=".3" spreadMethod="reflect" r=".3"><stop offset=".1" stop-color="teal"/><stop offset="1" stop-color="pink"/></radialGradient>
<clipPath id="c"><circle cx="90" cy="80" r="70"/></clipPath><mask id="m"><rect width="150" height="150" fill="url(#g)"/></mask><filter id="f"><feGaussianBlur stdDeviation="3"/><feOffset dx="4" dy="2"/></filter>
<path id="s" d="M0 0L30 10 10 40z"/></defs>"""


def drawing():
    size = random.choice(['width="200" height="150"', 'width="40" height="30"', 'viewBox="0 0 200 150"', 'viewBox="-10 -10 200 100" width="6cm"', 'width="100%" height="50%" viewBox="0 0 300 200"', "",
                          'width="2000" height="1000" viewBox="0 0 200 100"', 'width="9000" height="20"', 'width="3in" height="40mm"', 'width="0" height="10"', 'viewBox="0 0 0 10"', 'width="1.5" height="700"', 'width="200" height="150" viewBox="0 0 50 50" preserveAspectRatio="xMinYMax slice"'])
    text = f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" {size}>{DEFS}{"".join(shape() for _ in range(random.randint(1, 7)))}</svg>'
    if R() < 0.1: text = '<?xml version="1.0"?>\n' + text
    if R() < 0.03: text = '<!DOCTYPE svg>' + text
    if R() < 0.03: text = text.replace("</svg>", "")
    if R() < 0.03: text = text.replace('xmlns="http://www.w3.org/2000/svg"', "")
    return text


drawings = [drawing() for _ in range(600)] + [open(path, encoding="utf-8", errors="replace").read() for path in sys.argv[2:]]
for n, text in enumerate(drawings):
    if n % 3 == 0:
        with open(os.path.join(out, f"{n}.svg"), "w", encoding="utf-8") as file: file.write(text)
        body = f'<p>Drawing</p><img src="{n}.svg" alt="a drawing">'
    else:
        body = f'<p>Drawing</p><img src="data:image/svg+xml;base64,{base64.b64encode(text.encode()).decode()}">'
    if n % 7 == 0: body += text
    with open(os.path.join(out, f"{n}.html"), "w", encoding="utf-8") as file: file.write(f"<html><body>{body}</body></html>")
