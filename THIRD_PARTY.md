# Work of others in this repository

mineru-rs is a derivative of MinerU and under its licence ([LICENSE.md](LICENSE.md)).

| Package | Version | Licence | Where |
| --- | --- | --- | --- |
| MinerU | 4.5.6 | MinerU Open Source License (Apache-2.0 with additional terms) | the whole repository |
| CPython | 3.12.16 | PSF-2.0 | `crates/pystd` is translated from its library (list in `tools/port/stdlib.py`); `crates/py` follows its behaviour, among it the parser of `re`, sorting, the layout of sets, and tables of Unicode |
| marker-rs | 2.2.1 | Apache-2.0 | parts of `crates/py` and of the scripts that make its tables |
| DocVortex | 0.10.0 | MIT, parts Apache-2.0 and BSD-3-Clause ([licence](vendor/docvortex/LICENSE.md)); IWA schemas by keynote-parser (MIT, [notice](vendor/docvortex/licenses/iwork.txt)) | `vendor/docvortex`: its Rust crates with small changes, so that the bindings work without Python |
| NumPy | 2.5.5 | BSD-3-Clause | `crates/np` follows its behaviour; order of sums and `exp`, `log`, `sin`, `cos` in single precision after its source |
| pydantic, pydantic-core | 2.14.4, 2.50.5 | MIT | `crates/pydantic` follows their behaviour, messages and order of checks |
| PyO3 | 0.2x interface | MIT or Apache-2.0 | `crates/pyo3` and `crates/pyo3-macros` offer the same names; no source copied |

Crates from crates.io are listed with their licences by `cargo metadata`; all are
MIT, Apache-2.0, BSD, Zlib or similar. libz-sys contains zlib (Zlib licence).
