"""parity/make_entities.py <folder>: Word files whose text is made of entities in entities, of
random depth, number and length, around the limits at which libxml2 refuses them."""
import random, sys, zipfile
from pathlib import Path

TYPES = '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'
RELATIONS = '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>'

folder = Path(sys.argv[1])
folder.mkdir(parents=True)
rng = random.Random(9)
for number in range(200):
    depth = rng.choice((1, 1, 2, 3, 4, 5, 6, 8, 19, 20, 21, 25))
    each = rng.randint(1, 2 if depth > 8 else 20)
    length = rng.choice((0, 1, 16, 1000, 60000, 250000)) if depth < 5 else rng.randint(0, 40)
    entities = f'<!ENTITY e0 "{"a" * length}">'
    for level in range(1, depth):
        entities += f'<!ENTITY e{level} "{f"&e{level - 1};" * each}">'
    used = f"&e{depth - 1};" * rng.randint(1, 5)
    if rng.random() < 0.1:
        used = "&e0;" * rng.randint(1000, 60000)
    filler = "b" * rng.choice((0, 0, 1000, 300000, 1200000))
    place = f"<w:r><w:t>before {used} after</w:t></w:r>"
    if rng.random() < 0.2:  # in an attribute
        place = f'<w:r><w:rPr><w:color w:val="{used}"/></w:rPr><w:t>text</w:t></w:r>'
    document = f'<!DOCTYPE d [{entities}]><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>{filler}</w:t></w:r></w:p><w:p>{place}</w:p></w:body></w:document>'
    with zipfile.ZipFile(folder / f"{number:03}.docx", "w", zipfile.ZIP_DEFLATED) as file:
        for name, text in (("[Content_Types].xml", TYPES), ("_rels/.rels", RELATIONS), ("word/document.xml", document)):
            file.writestr(zipfile.ZipInfo(name, (2020, 1, 1, 0, 0, 0)), text, zipfile.ZIP_DEFLATED)
