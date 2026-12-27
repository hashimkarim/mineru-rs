"""A pytest plugin that keeps each PDF that DocVortex's own tests open.

    pytest -p record_pdfs …    with PDFS_OUT=FOLDER

They make pages for rare cases that no page of the other corpora has."""
import hashlib, os

import pypdfium2

original = pypdfium2.PdfDocument.__init__


def init(self, input, *args, **kwargs):
    try:
        data = bytes(input) if isinstance(input, (bytes, bytearray, memoryview)) else open(input, "rb").read()
    except (TypeError, OSError):
        data = b""
    if b"%PDF" in data[:1024] and len(data) < 3_000_000:
        out = os.path.join(os.environ["PDFS_OUT"], hashlib.md5(data).hexdigest()[:16] + ".pdf")
        if not os.path.exists(out):
            with open(out + str(os.getpid()), "wb") as file:
                file.write(data)
            os.replace(file.name, out)
    original(self, input, *args, **kwargs)


def pytest_configure(config):
    pypdfium2.PdfDocument.__init__ = init
