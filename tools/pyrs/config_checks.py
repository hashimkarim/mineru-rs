"""The semantic checks: `python tools/pyrs tools/pyrs/config_checks.py`."""

import pathlib

HERE = pathlib.Path(__file__).resolve().parent
PACKAGES = [("checks", HERE / "checks", "pycheck", None)]
TARGETS = {"pycheck": "crates/pycheck"}
