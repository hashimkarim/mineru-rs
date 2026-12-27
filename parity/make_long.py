"""make_long.py FOLDER PDF...: PDF files with long pages of all kinds, made of
the pages of the PDF files."""
import io, os, random, sys, zlib
import numpy as np
import pypdfium2 as pdfium
from PIL import Image, ImageCms
from pypdf import PageObject, PdfReader, PdfWriter, Transformation
from pypdf.generic import (
    ArrayObject, BooleanObject, DictionaryObject, FloatObject, NameObject, NumberObject, StreamObject, TextStringObject,
)
from reportlab.lib.colors import Color
from reportlab.pdfgen import canvas

folder, *pdfs = sys.argv[1:]
os.makedirs(folder, exist_ok=True)
random.seed(7)
made = 0
N = NameObject


def put(name, writer):
    global made
    made += 1
    path = os.path.join(folder, f"{made:03}-{name}.pdf")
    if isinstance(writer, bytes):
        open(path, "wb").write(writer)
    else:
        writer.write(path)


def numbers(*values):
    return ArrayObject(FloatObject(v) for v in values)


def entries(**values):
    return DictionaryObject({N("/" + key): value for key, value in values.items()})


def stream(data, packed=True, **values):
    out = StreamObject()
    out.update(entries(**values))
    out._data = zlib.compress(data) if packed else data
    if packed:
        out[N("/Filter")] = N("/FlateDecode")
    return out


def page_of(writer, width, height, content, box=None, **more):
    page = writer.add_blank_page(width, height)
    if box:
        page[N("/MediaBox")] = numbers(*box)
    page[N("/Contents")] = writer._add_object(stream(content.encode() if isinstance(content, str) else content))
    page.update(entries(**more))
    return page


def content_of(page):
    contents = page.get_contents()
    return contents.get_data() if contents else b""


def as_form(writer, page, **more):
    """A page as a form of the new file."""
    x0, y0, x1, y1 = map(float, page.cropbox)
    resources = page["/Resources"].get_object().clone(writer)
    form = stream(content_of(page), Type=N("/XObject"), Subtype=N("/Form"), BBox=numbers(x0, y0, x1, y1))
    form[N("/Resources")] = getattr(resources, "indirect_reference", None) or writer._add_object(resources)
    form.update(entries(**more))
    return writer._add_object(form), x0, y0, x1 - x0, y1 - y0


def joined(writer, pages, head=0, foot=0, gap=0, wrap=0, alone=False, scale=1.0, **more):
    """One page with others on it as forms, one below the other."""
    forms = [as_form(writer, page, **more) for page in pages]
    width = max(form[3] for form in forms) * scale
    height = sum(form[4] * scale + gap for form in forms) - gap + head + foot
    content, objects, y = "", {}, height - head
    for i, (form, x0, y0, w, h) in enumerate(forms):
        y -= h * scale
        place = f"{scale} 0 0 {scale} {-x0 * scale} {y - y0 * scale} cm"
        for level in range(wrap):
            resources = entries(XObject=entries(**{f"In{level}": form}))
            if alone and level == 0:
                form.get_object().pop("/Resources")
                resources = form.get_object().get("/Resources") or pages[i]["/Resources"].get_object().clone(writer)
                resources = DictionaryObject(resources)
                resources[N("/XObject")] = DictionaryObject(resources.get("/XObject", {}))
                resources["/XObject"][N(f"/In{level}")] = form
            data = f"q 1 0 0 1 0 0 cm {x0} {y0} {w} {h} re W n /In{level} Do Q".encode()
            box = numbers(x0, y0, x0 + w, y0 + h)
            form = writer._add_object(stream(data, Type=N("/XObject"), Subtype=N("/Form"), BBox=box, Resources=resources))
        content += f"q {place} /Fm{i} Do Q\n"
        objects[f"Fm{i}"] = form
        y -= gap
    font = entries(Type=N("/Font"), Subtype=N("/Type1"), BaseFont=N("/Helvetica"))
    if head:
        content += f"BT /F9 14 Tf 40 {height - 40} Td (A line of its own) Tj T* (and more) Tj ET\n"
    if foot:
        content += "BT /F9 14 Tf 40 40 Td (A line at the end) Tj ET\n"
    return page_of(
        writer, width, height, content, Resources=entries(XObject=entries(**objects), Font=entries(F9=font))
    )


def merged(writer, pages, gap=0, rotate=0, box=None):
    """One page that draws all that others do."""
    width = max(float(page.mediabox.width) for page in pages)
    height = sum(float(page.mediabox.height) + gap for page in pages)
    out, y = PageObject.create_blank_page(width=width, height=height), height
    for page in pages:
        y -= float(page.mediabox.height) + gap
        out.merge_transformed_page(page, Transformation().translate(-float(page.mediabox.left), y - float(page.mediabox.bottom)))
    out = writer.add_page(out)
    if rotate:
        out[N("/Rotate")] = NumberObject(rotate)
    if box:
        out[N("/CropBox")] = numbers(*box(width, height))
    return out


def write(name, build, *args, **more):
    writer = PdfWriter()
    writer.add_metadata({"/Title": name, "/Author": "A (b) é"})
    build(writer, *args, **more)
    put(name, writer)


def picture(writer, image, width=600, box=None, rotate=0, place=None, data=None, intent=None, lead="", **more):
    """A page with one picture."""
    w, h = image.size
    if data is None:
        data = stream(image.tobytes())
    else:
        data = stream(data, False, Filter=N("/DCTDecode"))
    space = {"L": "/DeviceGray", "RGB": "/DeviceRGB", "CMYK": "/DeviceCMYK"}[image.mode]
    data.update(entries(
        Type=N("/XObject"), Subtype=N("/Image"), Width=NumberObject(w), Height=NumberObject(h),
        ColorSpace=N(space), BitsPerComponent=NumberObject(8),
    ))
    data.update(entries(**more))
    if image.info.get("icc_profile"):
        profile = writer._add_object(stream(image.info["icc_profile"], N=NumberObject(3), Alternate=N("/DeviceRGB")))
        data[N("/ColorSpace")] = ArrayObject([N("/ICCBased"), profile])
    pw, ph = width, width * h / w
    x, y, dw, dh = place(pw, ph) if place else (0, 0, pw, ph)
    if box:
        pw, ph = box
    if intent:
        lead += f"/{intent} ri "
    page = page_of(
        writer, pw, ph, f"q {lead}{dw} 0 0 {dh} {x} {y} cm /Im0 Do Q",
        Resources=entries(XObject=entries(Im0=writer._add_object(data)), ProcSet=ArrayObject([N("/PDF")])),
    )
    if rotate:
        page[N("/Rotate")] = NumberObject(rotate)
    return page


def jpeg(image, **more):
    out = io.BytesIO()
    image.save(out, "JPEG", quality=85, **more)
    return out.getvalue()


def predicted(image):
    """The filters of PNG files, each in some rows."""
    rows = np.asarray(image)
    rows = rows.reshape(rows.shape[0], -1).astype(int)
    colors, out = len(image.getbands()), b""
    above = np.zeros(rows.shape[1], int)
    for i, row in enumerate(rows):
        left = np.concatenate([np.zeros(colors, int), row[:-colors]])
        corner = np.concatenate([np.zeros(colors, int), above[:-colors]])
        a, b, c = abs(above - corner), abs(left - corner), abs(left + above - 2 * corner)
        paeth = np.where((a <= b) & (a <= c), left, np.where(b <= c, above, corner))
        guess = [0, left, above, (left + above) // 2, paeth][i % 5]
        out += bytes([i % 5]) + ((row - guess) % 256).astype(np.uint8).tobytes()
        above = row
    return zlib.compress(out)


readers = [PdfReader(path) for path in pdfs]
pages = [page for reader in readers for page in reader.pages]
print(len(pages), "pages")
some = lambda n, start=0: [pages[(start + i) % len(pages)] for i in range(n)]

# joined pages
for i, (count, start) in enumerate([(2, 0), (3, 2), (4, 5), (6, 9), (5, 15), (12, 20), (3, 32), (4, 35)]):
    write("joined", joined, some(count, start))
write("joined-head", joined, some(3), head=500)
write("joined-foot", joined, some(3, 3), foot=500)
write("joined-both", joined, some(3, 3), head=500, foot=500)
write("joined-short-head", joined, some(3, 6), head=100)
write("joined-gap", joined, some(3, 6), gap=30)
write("joined-small-gap", joined, some(3, 9), gap=0.7)
write("joined-scaled", joined, some(4, 12), scale=0.4)
for wrap in (1, 2, 9):
    write(f"joined-in-{wrap}", joined, some(3, 14), wrap=wrap)
write("joined-gap-in-1", joined, some(3, 4), gap=60, wrap=1)
write("joined-without-resources", joined, some(3, 16), wrap=1, alone=True)
write("joined-gap-without-resources", joined, some(3, 16), wrap=1, alone=True, gap=60)
write("joined-group", joined, some(3, 18), Group=entries(S=N("/Transparency")))
write("one-form-in-1", lambda w: joined(w, [w2.pages[0]], wrap=1)) if (w2 := PdfWriter()) and merged(w2, some(3, 1)) else 0
write("one-form", lambda w: joined(w, [w2.pages[0]]))

# drawn by the page itself
for count, start in [(2, 0), (3, 2), (3, 5), (4, 8), (3, 12), (5, 15), (2, 20), (3, 22), (4, 25), (3, 29), (3, 32), (3, 35)]:
    write("merged", merged, some(count, start))
for rotate in (90, 180, 270):
    write(f"merged-{rotate}", merged, some(3, rotate % 7), rotate=rotate)
    write(f"merged-negative-{rotate}", merged, some(3, rotate % 7), rotate=-rotate)
write("merged-cropped", merged, some(3, 4), box=lambda w, h: (30, 40, w - 20, h - 50))
write("merged-through-text", merged, some(3, 4), box=lambda w, h: (100, 100, w - 20, h - 50))
write("merged-crop-larger", merged, some(3, 4), box=lambda w, h: (-30, -40, w + 20, h + 50))
write("merged-very-long", merged, some(35, 0))


def turned(writer):
    merged(writer, some(3, 2))
    box = writer.pages[0].mediabox
    page = writer.pages[0]
    page[N("/Contents")] = writer._add_object(
        stream(f"q 0 1 -1 0 {float(box.height)} 0 cm\n".encode() + content_of(page) + b"\nQ")
    )
    page[N("/MediaBox")] = numbers(0, 0, float(box.height), float(box.width))
    page[N("/Rotate")] = NumberObject(90)


def moved(writer):
    page = merged(writer, some(3, 2))
    w, h = float(page.mediabox.width), float(page.mediabox.height)
    page[N("/Contents")] = writer._add_object(stream(b"q 1 0 0 1 70 -90 cm\n" + content_of(page) + b"\nQ"))
    page[N("/MediaBox")] = numbers(70, h - 90, w + 70, -90)


write("turned", turned)
write("moved", moved)


def changed(change):
    def build(writer):
        page = merged(writer, some(3, 2))
        change(writer, page)
    return build


def root(**values):
    return changed(lambda writer, page: writer.root_object.update(entries(**values)))


def layers(**values):
    def change(writer, page):
        group = writer._add_object(entries(Type=N("/OCG"), Name=TextStringObject("a")))
        config = {k: ArrayObject([group]) if v is None else v for k, v in values.items()}
        writer.root_object[N("/OCProperties")] = entries(OCGs=ArrayObject([group]), D=entries(**config))
    return changed(change)


def with_annotation(**values):
    def change(writer, page):
        annotation = entries(Type=N("/Annot"), Rect=numbers(50, 50, 200, 90), **values)
        page[N("/Annots")] = ArrayObject([writer._add_object(annotation)])
    return changed(change)


write("form-fields", root(AcroForm=entries(Fields=ArrayObject())))
write("permissions", root(Perms=entries()))
write("layers-on", layers(Order=None))
write("layers-off", layers(OFF=None))
write("page-group", changed(lambda w, p: p.update(entries(Group=entries(S=N("/Transparency"))))))
write("unit", changed(lambda w, p: p.update(entries(UserUnit=FloatObject(2.0)))))
write("folds", changed(lambda w, p: p.update(entries(DocVortexFoldPanel=NumberObject(1)))))
write("link", with_annotation(Subtype=N("/Link"), Border=numbers(0, 0, 0)))
write("link-with-border", with_annotation(Subtype=N("/Link")))
write("link-style", with_annotation(Subtype=N("/Link"), BS=entries(W=NumberObject(0))))
write("square", with_annotation(Subtype=N("/Square"), C=numbers(1, 0, 0)))


def encrypted(writer):
    merged(writer, some(3, 2))
    writer.encrypt("", "owner")


write("encrypted", encrypted)

FONT = entries(Type=N("/Font"), Subtype=N("/Type1"), BaseFont=N("/Times-Roman"))
LINES = "\n".join(f"(Line {i} of a text that goes on) Tj T*" for i in range(150))


def plain(name, content, height=3000, **resources):
    resources = entries(Font=entries(F1=FONT), **resources)
    write(name, lambda w: page_of(w, 500, height, content, Resources=resources))


text = f"BT /F1 12 Tf 19 TL 40 2960 Td {LINES} ET"
plain("text", text)
plain("text-quotes", "BT /F1 12 Tf 15 TL 40 2960 Td " + "".join(f"(row {i}) ' 1 .5 (and \\({i}\\)) \" " for i in range(95)) + "ET")
plain("text-TD", "BT /F1 12 Tf 40 2960 Td " + "".join(f"(row {i}) Tj 0 -15 TD (b) Tj T* " for i in range(95)) + "ET")
plain("text-turned", "q 0 1 -1 0 460 40 cm " + text.replace("40 2960", "0 0").replace(LINES, "(up along the page) Tj") + " Q " + text)
plain("text-clip", text.replace("19 TL", "19 TL 7 Tr"))
plain("text-hidden", text.replace("19 TL", "19 TL 3 Tr") + " 1 0 0 rg 40 40 420 2900 re f")
plain("text-large", text.replace("(Line 7 ", "/F1 24 Tf (Line 7 ").replace("(Line 9 ", "/F1 12 Tf (Line 9 "))
plain("text-raised", text.replace("(Line 7 ", "9 Ts (Line 7 ").replace("(Line 9 ", "0 Ts (Line 9 "))
plain("unbalanced-q", "q " + text)
plain("unbalanced-Q", text + " Q")
plain("unknown-operator", text + " /a MP")
plain("marked", "/P <</MCID 0>> BDC " + text + " EMC")
plain("q-in-text", text.replace("(Line 7 ", "q (Line 7 "))
plain("inline-image", "q 100 0 0 100 40 1500 cm BI /W 4 /H 4 /BPC 8 /CS /G ID abcdefghijklmnop EI Q " + text)
plain("state", "/G0 gs " + text, ExtGState=entries(G0=entries(LW=NumberObject(3), ca=FloatObject(0.5))))
plain("state-with-font", "/G0 gs " + text, ExtGState=entries(G0=entries(Font=ArrayObject([FONT, NumberObject(9)]))))
plain("missing-state", "/G1 gs " + text)
plain("missing-object", "/X1 Do " + text)
plain("few-operands", "1 0 0 cm " + text)
boxes = " ".join(f"{(i * 37) % 300 + 40} {i * 60 + 20} 90 45 re S" for i in range(48))
plain("boxes", boxes)
plain("wide-lines", "20 w " + boxes + " 5 w 0 J 40 100 m 400 2900 l S")
plain("clipped", "q 60 50 380 2800 re W n " + boxes + " Q " + text)
plain("path-interleaved", "10 10 m 1 0 0 1 0 0 cm 50 50 l S " + text)
plain("curves", " ".join(f"40 {y} m 100 {y + 90} 300 {y - 90} 400 {y} c S" for y in range(100, 2900, 130)))
plain("background", ".9 .95 1 rg 0 0 500 3000 re f 0 g " + text + " .5 g 480 10 1 2980 re f")
plain("frame", "0 G 30 2000 440 900 re S 30 200 440 900 re S " + text)
plain("empty", "")
plain("nothing-safe", "0 0 0 rg 5 5 200 2990 re f " + " ".join(f"{x} 10 m {x + 90} 2990 l S" for x in range(210, 400, 9)))
tile = stream(b"0 0 10 10 re f", PatternType=NumberObject(1), Type=N("/Pattern"), PaintType=NumberObject(1),
              TilingType=NumberObject(1), BBox=numbers(0, 0, 20, 20), XStep=NumberObject(20), YStep=NumberObject(20),
              Resources=entries())
words = stream(b"BT /F1 9 Tf (a) Tj ET", PatternType=NumberObject(1), Type=N("/Pattern"), PaintType=NumberObject(1),
               TilingType=NumberObject(1), BBox=numbers(0, 0, 20, 20), XStep=NumberObject(20), YStep=NumberObject(20),
               Resources=entries(Font=entries(F1=FONT)))


def patterned(tile, rotate=0):
    def build(writer):
        resources = entries(Font=entries(F1=FONT), Pattern=entries(P0=writer._add_object(tile)))
        content = "/Pattern cs /P0 scn 40 1000 400 700 re f 0 g " + text
        page_of(writer, 500, 3000, content, Resources=resources, Rotate=NumberObject(rotate))
    return build


write("pattern", patterned(tile))
write("pattern-turned", patterned(tile, 180))
write("pattern-with-text", patterned(words))


def cyclic(writer):
    form = stream(b"/Me Do", Type=N("/XObject"), Subtype=N("/Form"), BBox=numbers(0, 0, 500, 3000))
    ref = writer._add_object(form)
    form[N("/Resources")] = entries(XObject=entries(Me=ref))
    page_of(writer, 500, 3000, "/Me Do " + text, Resources=entries(Font=entries(F1=FONT), XObject=entries(Me=ref)))


write("cyclic", cyclic)


def reportlab(name, draw, **more):
    out = io.BytesIO()
    paper = canvas.Canvas(out, pagesize=(500, 3200), invariant=1, **more)
    draw(paper)
    paper.showPage()
    paper.save()
    put(name, out.getvalue())


def article(paper):
    y = 3150
    for i in range(12):
        paper.setFont("Helvetica-Bold", 18)
        paper.drawString(40, y, f"Chapter {i + 1}")
        paper.setFont("Helvetica", 11)
        for j in range(12):
            y -= 16
            paper.drawString(40, y, f"Some words of paragraph {j} in chapter {i + 1}, which say nothing.")
        y -= 40
        paper.setStrokeColor(Color(0.2, 0.4, 0.6))
        paper.grid([40, 140, 240, 340], [y, y - 15, y - 30])
        y -= 55


reportlab("article", article)
reportlab("article-packed", article, pageCompression=1)

# pictures
render = lambda page, scale=1.4: pdfium.PdfDocument(pdfs[page % len(pdfs)])[0].render(scale=scale).to_pil().convert("RGB")


def tower(count, start=0, scale=1.4):
    images = [render(start + i, scale) for i in range(count)]
    out = Image.new("RGB", (max(i.width for i in images), sum(i.height for i in images)), (255, 255, 255))
    y = 0
    for image in images:
        out.paste(image, (0, y))
        y += image.height
    return out


long, gray = tower(4), tower(3, 4).convert("L")
turn = lambda degrees: long.transpose({90: Image.ROTATE_90, 180: Image.ROTATE_180, 270: Image.ROTATE_270}[degrees])
icc = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
profiled = long.copy()
profiled.info["icc_profile"] = icc
write("picture", picture, long)
write("picture-gray", picture, gray)
write("picture-jpeg", picture, long, data=jpeg(long))
write("picture-jpeg-gray", picture, gray, data=jpeg(gray))
write("picture-short-jpeg", picture, render(0), data=jpeg(render(0)))
write("picture-icc", picture, profiled)
write("picture-icc-jpeg", picture, profiled, data=jpeg(long, icc_profile=icc))
write("picture-icc-other-jpeg", picture, profiled, data=jpeg(long))
write("picture-icc-intent", picture, profiled, Intent=N("/Saturation"))
write("picture-intent", picture, long, intent="Saturation")
write("picture-cmyk", picture, long.convert("CMYK"))
write("picture-stretched", picture, long, place=lambda w, h: (0, 0, w, h - 1))
write("picture-interpolated", picture, long, Interpolate=BooleanObject(True))
write("picture-plain-parameters", picture, long, Decode=numbers(0, 1, 0, 1, 0, 1))
write("picture-clip", picture, long, lead=f"0 0 600 {600 * long.height / long.width} re W n ")
write("picture-twice", picture, long, lead="600 0 0 600 0 0 cm /Im0 Do ")
write("picture-with-text", picture, long, lead="BT 40 40 Td ET ")
for degrees in (90, 180, 270):
    image = turn(degrees)
    width = 600 if degrees == 180 else 600 * image.width / image.height
    write(f"picture-{degrees}", picture, image, width=width, rotate=degrees)
    write(f"picture-jpeg-{degrees}", picture, image, width=width, rotate=degrees, data=jpeg(image))


def with_predictor(writer, image, **more):
    parameters = entries(Predictor=NumberObject(15), Colors=NumberObject(len(image.getbands())),
                         Columns=NumberObject(image.width), BitsPerComponent=NumberObject(8))
    picture(writer, image, DecodeParms=parameters)
    writer.pages[0]["/Resources"]["/XObject"]["/Im0"]._data = predicted(image)
    if more.get("broken"):
        parameters[N("/Columns")] = NumberObject(5)


write("picture-predictor", with_predictor, tower(2, 2))
write("picture-predictor-gray", with_predictor, gray)
write("picture-predictor-broken", with_predictor, gray, broken=True)


def cut_short(writer):
    picture(writer, long)
    writer.pages[0]["/Resources"]["/XObject"]["/Im0"]._data = zlib.compress(long.tobytes()[:-9])


write("picture-cut-short", cut_short)

middle = lambda w, h: (200, 40, 760 * long.width / long.height, 760)
for data in (None, jpeg(long)):
    write("inside", picture, long, box=(600, 840), place=middle, data=data)
    write("inside-icc", picture, profiled, box=(600, 840), place=middle, Intent=N("/Saturation"))
for degrees in (90, 180, 270):
    image = turn(degrees)
    if degrees == 180:
        write("inside-180", picture, image, box=(600, 840), place=middle, rotate=180)
    else:
        size = (760, 760 * image.height / image.width)
        write(f"inside-{degrees}", picture, image, box=(840, 600), place=lambda w, h: (30, 90, *size), rotate=degrees)
write("inside-narrow", picture, long.resize((300, 1500)), box=(600, 840), place=lambda w, h: (200, 40, 150, 750))
write("inside-over-edge", picture, long, box=(600, 700), place=middle)


# several pages
def mixed(writer):
    writer.add_page(pages[0])
    merged(writer, some(3, 2))
    writer.add_page(pages[1])
    joined(writer, some(3, 5))
    picture(writer, long, data=jpeg(long))
    picture(writer, long, box=(600, 840), place=middle)
    writer.add_page(pages[2])
    page_of(writer, 500, 3000, "/a MP " + text, Resources=entries(Font=entries(F1=FONT)))
    writer.add_page(pages[3])[N("/UserUnit")] = FloatObject(1.5)


def with_forms(writer):
    writer.add_page(pages[0])
    joined(writer, some(3, 4), gap=60, wrap=1)
    joined(writer, some(3, 16), gap=60, wrap=1, alone=True)


def with_layers(writer):
    with_forms(writer)
    group = writer._add_object(entries(Type=N("/OCG"), Name=TextStringObject("a")))
    writer.root_object[N("/OCProperties")] = entries(OCGs=ArrayObject([group]), D=entries())


def bad_page(writer):
    merged(writer, some(3, 2))
    cyclic(writer)
    merged(writer, some(3, 6))


write("mixed", mixed)
write("several-with-forms", with_forms)
write("several-with-layers", with_layers)
write("several-one-bad", bad_page)
write("several-short", lambda w: [w.add_page(page) for page in some(4)] and None)
whole = io.BytesIO()
writer = PdfWriter()
merged(writer, some(3, 2))
writer.write(whole)
put("rubbish-before", b"rubbish\n" + whole.getvalue())
put("cut-off", whole.getvalue()[:-400])
