"""The semantic checks: `python tools/pyrs tools/pyrs/config_checks.py`."""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "port"))
import stdlib  # noqa: E402

LIBRARIES = stdlib.LIBRARIES
NATIVES = {"np": "crates/np/src", "pydantic": "crates/pydantic/src"}
PACKAGES = [*stdlib.PACKAGES, ("checks", HERE / "checks", "pycheck", None)]
TARGETS = {"pycheck": "crates/pycheck"}
