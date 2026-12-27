"""make_seals.py CHINESE-FONT OUTPUT-FOLDER: pages with seals, as pictures in
PDF files: on white, on print, and on tables."""
import math, pathlib, random, sys
from PIL import Image, ImageDraw, ImageFont

random.seed(3)
font = lambda size: ImageFont.truetype(sys.argv[1], size)
NAMES = ["北京市海淀区人民法院", "上海科技发展有限公司", "GREEN RIVER TRADING LTD", "中华人民共和国教育部", "深圳市南山区财政局"]
TEXT = "本合同一式两份，双方各执一份，自签字盖章之日起生效。未尽事宜由双方协商解决。"
RED = (214, 32, 40)


def seal(size, name, flat):
    """A ring with the name along it, a star and a line below."""
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(out)
    draw.ellipse((4, 4, size - 5, size - 5), outline=RED, width=max(3, size // 45))
    high = size // 8 if len(name) < 14 else size // 11
    for i, letter in enumerate(name):
        a = math.radians(150 + 240 * i / (len(name) - 1))
        tile = Image.new("RGBA", (high * 2, high * 2), (0, 0, 0, 0))
        ImageDraw.Draw(tile).text((high, high), letter, font=font(high), fill=RED, anchor="mm")
        tile = tile.rotate(-math.degrees(a) - 90, Image.Resampling.BICUBIC)
        far = size * 0.39
        out.alpha_composite(tile, (int(size / 2 + far * math.cos(a) - high), int(size / 2 + far * math.sin(a) - high)))
    star = [(size / 2 + size * (0.12 if i % 2 == 0 else 0.05) * math.sin(math.pi * i / 5),
             size / 2 - size * (0.12 if i % 2 == 0 else 0.05) * math.cos(math.pi * i / 5)) for i in range(10)]
    draw.polygon(star, fill=RED)
    draw.text((size / 2, size * 0.74), "合同专用章", font=font(size // 11), fill=RED, anchor="mm")
    out = out.resize((size, int(size * flat)), Image.Resampling.BICUBIC)
    return out.rotate(random.uniform(-20, 20), Image.Resampling.BICUBIC)


def table(draw, x, y):
    for row in range(6):
        for column in range(4):
            box = (x + column * 300, y + row * 90, x + column * 300 + 300, y + row * 90 + 90)
            draw.rectangle(box, outline=(0, 0, 0), width=3)
            draw.text((box[0] + 30, box[1] + 22), f"金额 {row * 137 + column * 11}", font=font(38), fill=(10, 10, 10))


out = pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for at in range(8):
    page = Image.new("RGB", (1654, 2339), "white")
    draw = ImageDraw.Draw(page)
    draw.text((827, 180), "购销合同" if at % 2 else "证 明", font=font(70), fill=(0, 0, 0), anchor="mm")
    for i in range(10):
        draw.text((200, 320 + i * 62), (TEXT * 2)[i * 3:i * 3 + 31], font=font(40), fill=(15, 15, 15))
    if at >= 4:
        table(draw, 220, 1100)
    for i in range(1 + at % 2):
        size = random.randint(330, 520)
        mark = seal(size, NAMES[(at + i) % 5], [1, 1, 0.7][at % 3])
        place = (300 + i * 620 + random.randint(0, 150), random.randint(1050, 1300) + (0 if at >= 4 else 350))
        page.paste(mark, place, mark)
    page.save(out / f"{at}.pdf", resolution=200)
