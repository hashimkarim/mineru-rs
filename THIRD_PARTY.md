# Work of others in this repository

mineru-rs is a derivative of MinerU and under its licence ([LICENSE.md](LICENSE.md)).

| Package | Version | Licence | Where |
| --- | --- | --- | --- |
| MinerU | 4.5.6 | MinerU Open Source License (Apache-2.0 with additional terms) | the whole repository |
| CPython | 3.12.16 | PSF-2.0 | `crates/pystd` is translated from its library (list in `tools/port/stdlib.py`); `crates/py` follows its behaviour, among it the parser of `re`, sorting, the layout of sets, and tables of Unicode |
| marker-rs | 2.2.1 | Apache-2.0 | parts of `crates/py` and of the scripts that make its tables |

Crates from crates.io are listed with their licences by `cargo metadata`; all are
MIT, Apache-2.0, BSD, Zlib or similar. libz-sys contains zlib (Zlib licence).
