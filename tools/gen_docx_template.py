"""Writes `crates/render/src/docx/empty.docx`: an empty document with the
styles that DocVortex sets, made by python-docx from its own template."""

import pathlib
import zipfile

from docx import Document
from docvortex.render._internal.docx.styles import configure_document

path = pathlib.Path(__file__).parent.parent / "crates/render/src/docx/empty.docx"
document = Document()
configure_document(document)
document.save(path)
# Without the time, and packed as small as possible.
with zipfile.ZipFile(path) as archive:
    parts = [(name, archive.read(name)) for name in archive.namelist()]
with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for name, data in parts:
        info = zipfile.ZipInfo(name)
        info.compress_type = zipfile.ZIP_DEFLATED
        archive.writestr(info, data, compresslevel=9)
