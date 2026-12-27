"""make_images.py FOLDER PDF...: long, wide, turned and otherwise unusual
pictures, from the pages of the PDF files."""
import io, os, random, struct, sys, zlib
import numpy as np
import pypdfium2 as pdfium
from PIL import Image, ImageCms, ImageDraw

Image.MAX_IMAGE_PIXELS = None
folder, *pdfs = sys.argv[1:]
os.makedirs(folder, exist_ok=True)
random.seed(4)
made = 0


def put(name, image=None, data=None, **options):
    global made
    made += 1
    path = os.path.join(folder, f"{made:03}-{name}")
    if data is None:
        image.copy().save(path, **options)  # saving leaves settings in an image
    else:
        open(path, "wb").write(data)
    return path


def stack(images, gap=0, color=(255, 255, 255)):
    out = Image.new("RGB", (max(i.width for i in images), sum(i.height + gap for i in images)), color)
    y = 0
    for image in images:
        out.paste(image, (0, y))
        y += image.height + gap
    return out


pages = []
for path in pdfs:
    document = pdfium.PdfDocument(path)
    pages.append([document[i].render(scale=1.4).to_pil().convert("RGB") for i in range(min(6, len(document)))])
flat = [page for some in pages for page in some]

# long ones of several widths
for i, some in enumerate(pages):
    long = stack([page.resize((800, int(page.height * 800 / page.width))) for page in (some * 6)[:5]])
    put("long.png", long)
    if i % 3 == 0:
        put("long.jpg", long, quality=85)
        put("long.webp", long, quality=80)
        put("small.png", long.resize((long.width // 3, long.height // 3)))
for color in ((20, 24, 40), (240, 235, 220)):
    dark = stack([Image.eval(page, lambda v: 255 - v) if color[0] < 99 else page for page in flat[:4]], 30, color)
    put("coloured.png", dark)
# nothing to cut at: noise, one colour, a photograph over all
noise = np.random.default_rng(1).integers(0, 256, (6000, 700, 3), np.uint8)
put("noise.png", Image.fromarray(noise))
put("plain.png", Image.new("RGB", (700, 7000), (250, 250, 250)))
smooth = np.fromfunction(lambda y, x, c: 128 + 100 * np.sin(y / 97 + c) * np.cos(x / 61), (5000, 900, 3))
put("smooth.jpg", Image.fromarray(smooth.astype(np.uint8)), quality=90)
# tables with rules over the whole length
table = Image.new("RGB", (1000, 9000), "white")
draw = ImageDraw.Draw(table)
for y in range(40, 8990, 47):
    draw.line((30, y, 970, y), fill="black", width=2)
    for x in range(60, 900, 230):
        draw.text((x, y + 12), f"cell {y} {x}", fill="black")
for x in (30, 260, 490, 720, 970):
    draw.line((x, 40, x, 8956), fill="black", width=2)
put("table.png", table)
# just under and over the least ratio
for ratio in (2.11, 2.12, 2.13, 2.2):
    put("ratio.png", stack(flat[:4]).crop((0, 0, 800, int(800 * ratio))))
# leaflets: panels next to each other
for count, line in ((2, 1), (3, 2), (4, 0), (6, 3)):
    panels = [flat[(count + i) % len(flat)].resize((620, 877)) for i in range(count)]
    wide = Image.new("RGB", (620 * count, 877), "white")
    for i, panel in enumerate(panels):
        wide.paste(panel, (620 * i, 0))
        if i and line:
            ImageDraw.Draw(wide).line((620 * i, 0, 620 * i, 877), fill=(90, 90, 90), width=line)
    put("folds.png", wide)
    put("folds.jpg", wide, quality=88)
put("wide.png", flat[0].crop((0, 100, 800, 350)).resize((4000, 1250)))
# other modes
long = stack(flat[:4])
put("grey.png", long.convert("L"))
put("grey.jpg", long.convert("L"))
put("cmyk.jpg", long.convert("CMYK"))
put("black.png", long.convert("1"))
put("black.tif", long.convert("1"), compression="group4")
put("palette.png", long.quantize(32))
put("deep.png", Image.fromarray(np.asarray(long.convert("L")).astype(np.uint16) * 257))
clear = long.convert("RGBA")
clear.putalpha(long.convert("L").point(lambda v: 255 - v // 2))
put("alpha.png", clear)
put("alpha.webp", clear, lossless=True)
put("clear.png", long.quantize(16), transparency=3)
put("clear.gif", long.quantize(16), transparency=3)
put("key.png", long, transparency=(255, 255, 255))
put("progressive.jpg", long, progressive=True)
put("progressive.jpg", flat[1], progressive=True)
put("plain.jpg", flat[1], quality=90)
put("444.jpg", flat[2], quality=90, subsampling=0)
put("page.jp2", flat[2])
put("page.bmp", flat[2])
# turned by EXIF
for turn in range(1, 9):
    exif = Image.Exif()
    exif[0x112] = turn
    put(f"turn{turn}.jpg", long if turn % 2 else flat[3], exif=exif, quality=90)
    if turn in (3, 6):
        put(f"turn{turn}.png", long, exif=exif)
        put(f"turn{turn}.webp", flat[3], exif=exif)
put("turn.tif", long.convert("RGB"), tiffinfo={274: 8}, compression="tiff_lzw")
# profiles
profile = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
for name, data in (("good", profile), ("cut", profile[:-9]), ("lab", ImageCms.ImageCmsProfile(ImageCms.createProfile("LAB")).tobytes())):
    put(f"profile-{name}.png", long, icc_profile=data)
    put(f"profile-{name}.jpg", flat[4], icc_profile=data)
    put(f"profile-{name}.tif", flat[4], icc_profile=data)
put("profile-grey.png", flat[4].convert("L"), icc_profile=profile)
put("profile-palette.png", long.quantize(16), icc_profile=profile)
put("profile-alpha.png", clear, icc_profile=profile)
# several pictures
put("frames.tif", flat[0], save_all=True, append_images=flat[1:3])
put("frames.png", flat[0], save_all=True, append_images=flat[1:3])
put("frames.gif", long.quantize(16), save_all=True, append_images=[long.quantize(8)])
# damaged and misnamed
buffer = io.BytesIO()
long.save(buffer, "PNG")
png = buffer.getvalue()
put("cut.png", data=png[: len(png) // 2])
put("cut.jpg", data=open(put("whole.jpg", long, quality=80), "rb").read()[:90000])
put("empty.png", data=b"")
put("text.png", data=b"This is no picture but a text of some length.\n" * 20)
put("named.txt", data=png)
put("named", data=png)
put("small.png", Image.new("RGB", (1, 1)))
put("line.png", Image.new("RGB", (3, 900), "white"))


def header(w, h, depth=8, kind=2):
    chunk = lambda name, data: struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, depth, kind, 0, 0, 0)), chunk


for w, h in ((100000, 100000), (20000, 17000), (9000, 9500)):
    head, chunk = header(w, h)
    put("bomb.png", data=head + chunk(b"IDAT", zlib.compress(b"\0" * 1000)) + chunk(b"IEND", b""))
# very large ones, long and not
tall = stack([page.resize((2400, 3400)) for page in (flat * 3)[:12]])
put("huge.png", tall, compress_level=1)
put("huge-grey.png", tall.convert("L"), compress_level=1)
put("huge-palette.png", tall.quantize(16), compress_level=1)
put("huge-alpha.png", Image.merge("RGBA", (*tall.split(), tall.convert("L"))), compress_level=1)
put("huge-profile.png", tall, compress_level=1, icc_profile=profile)
put("huge.jpg", tall, quality=70)
put("huge-progressive.jpg", tall, quality=60, progressive=True)
put("huge-sheet.png", Image.new("L", (9400, 9400), 200), compress_level=1)
print(made, "pictures")
