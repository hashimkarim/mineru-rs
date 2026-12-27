"""DocVortex 0.10.0: `python tools/pyrs tools/port/docvortex.py`."""

import os
import pathlib

import stdlib

SITE = pathlib.Path(os.environ["MINERU_RS_DATA"]) / "envs/mineru/lib/python3.12/site-packages"
LIBRARIES = stdlib.LIBRARIES
PACKAGES = [*stdlib.PACKAGES, ("docvortex", SITE / "docvortex", "docvortex", None)]
TARGETS = {"docvortex": "crates/docvortex"}
