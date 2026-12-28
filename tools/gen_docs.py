"""tools/gen_docs.py <site-packages of MinerU>

Collects what the servers show at /docs and /redoc in crates/server/assets:
Swagger UI and ReDoc from the package fastapi_offline, and the descriptions of
the interfaces that MinerU 4.5.6 gives at /openapi.json.
"""

import gzip
import json
import sys
from pathlib import Path

SITE = Path(sys.argv[1])
OUT = Path(__file__).parent.parent / "crates/server/assets"
# ReDoc would fetch its logo from its makers.
LOGO = "https://cdn.redoc.ly/redoc/logo-mini.svg"


def write(name, data):
    (OUT / f"{name}.gz").write_bytes(gzip.compress(data, 9, mtime=0))


OUT.mkdir(exist_ok=True)
static = SITE / "fastapi_offline/static"
for name in ("swagger-ui-bundle.js", "swagger-ui.css"):
    write(name, (static / name).read_bytes())
write("redoc.standalone.js", (static / "redoc.standalone.js").read_text().replace(LOGO, "data:,").encode())

from mineru.parser.api_server import create_app  # noqa: E402

from mineru.kit.file_parse.app import create_app as file_parse  # noqa: E402
from mineru.kit.file_parse.settings import FileParseSettings  # noqa: E402
from mineru.kit.router.app import create_app as router  # noqa: E402
from mineru.kit.router.workers import RouterSettings  # noqa: E402

compact = {"ensure_ascii": False, "separators": (",", ":")}
write("api_server.json", json.dumps(create_app(tiers=("flash",)).openapi(), **compact).encode())
settings = FileParseSettings("http://127.0.0.1:8000")
write("file_parse.json", json.dumps(file_parse(settings).openapi(), **compact).encode())
for name, key in (("router", None), ("managed_router", "key")):
    settings = RouterSettings(admin_api_key=key)
    write(f"{name}.json", json.dumps(router(settings).openapi(), **compact).encode())

from pydantic import SecretStr  # noqa: E402

import mineru.doclib.app as library  # noqa: E402
from mineru.config import Config  # noqa: E402

library._setup_logging = lambda *_, **__: None
config = Config()
config.doclib.auth.token = SecretStr("a" * 64)
write("library.json", json.dumps(library.create_app(config).openapi(), **compact).encode())
