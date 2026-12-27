# Work of others in this repository

mineru-rs is a derivative of MinerU and under its licence ([LICENSE.md](LICENSE.md)).

| Package | Version | Licence | Where |
| --- | --- | --- | --- |
| MinerU | 4.5.6 | MinerU Open Source License (Apache-2.0 with additional terms) | the whole repository |
| DocVortex | 0.10.0 | MIT, parts Apache-2.0 and BSD-3-Clause ([licence](vendor/docvortex/LICENSE.md)) | `vendor/docvortex`: two of its Rust crates as published; its Python parts are ported in `crates` |
| marker-rs | 2.2.1 | Apache-2.0 | crates copied from it: `cores`, `imgops`, `pdfium`, `pictures`, `pyext` |
| Adobe Glyph List, through fontTools 4 | | BSD-3-Clause (Adobe) | `crates/pdfdoc/data/agl.txt` |
| Unicode Character Database, `EquivalentUnifiedIdeograph` | 17.0.0 | Unicode License v3 | `crates/pdfdoc/data/radicals.txt` |
| Droid Sans Fallback Full | | Apache-2.0 ([notice](crates/pdfdoc/data/DroidSansFallbackFull.NOTICE)) | `crates/pdfdoc/data`, part of the program |

Crates from crates.io are listed with their licences by `cargo metadata`.
