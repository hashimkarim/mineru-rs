//! Pages that describe the interface: Swagger UI and ReDoc, all from here.

use axum::http::{Method, header};
use axum::response::{Html, IntoResponse, Response};

use crate::http::Call;
use crate::problem::Result;

macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("../assets/", $name, ".gz"))
    };
}

pub const API_SERVER: &[u8] = asset!("api_server.json");
pub const ROUTER: &[u8] = asset!("router.json");
/// With the workers.
pub const MANAGED_ROUTER: &[u8] = asset!("managed_router.json");
pub const FILE_PARSE: &[u8] = asset!("file_parse.json");
/// It has its pages below `/api`.
pub const LIBRARY: &[u8] = asset!("library.json");

fn page(title: &str, head: &str, body: &str) -> Response {
    let meta = "<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">";
    let head = format!("{meta}<link rel=\"icon\" href=\"data:,\"><title>MinerU API - {title}</title>{head}");
    Html(format!("<!DOCTYPE html>\n<html><head>{head}</head>\n<body>{body}</body></html>\n")).into_response()
}

fn packed(kind: &'static str, data: &'static [u8]) -> Response {
    ([(header::CONTENT_TYPE, kind), (header::CONTENT_ENCODING, "gzip")], data).into_response()
}

const SWAGGER: &str = "<link rel=\"stylesheet\" href=\"/docs/assets/swagger-ui.css\">
<div id=\"swagger-ui\"></div>
<script src=\"/docs/assets/swagger-ui-bundle.js\"></script>
<script>
SwaggerUIBundle({
  url: '/openapi.json', dom_id: '#swagger-ui', deepLinking: true, showExtensions: true, showCommonExtensions: true,
  layout: 'BaseLayout', presets: [SwaggerUIBundle.presets.apis, SwaggerUIBundle.SwaggerUIStandalonePreset]
})
</script>
";

const REDOC: &str = "<redoc spec-url=\"/openapi.json\"></redoc>
<script src=\"/docs/assets/redoc.standalone.js\"></script>
";

/// `None` if the path is none of these pages.
/// `interface` describes the server in the form of OpenAPI, packed.
/// `base` is before all of these paths.
pub fn answer(call: &Call, path: &[&str], interface: &'static [u8], base: &str) -> Option<Result<Response>> {
    let at = |page: &str| page.replace("=\"/", &format!("=\"{base}/")).replace("'/", &format!("'{base}/"));
    let answer = match path {
        ["openapi.json"] => packed("application/json", interface),
        ["docs"] => page("Swagger UI", "", &at(SWAGGER)),
        ["redoc"] => page("ReDoc", "<style>body { margin: 0 }</style>", &at(REDOC)),
        ["docs", "assets", "swagger-ui-bundle.js"] => packed("text/javascript", asset!("swagger-ui-bundle.js")),
        ["docs", "assets", "swagger-ui.css"] => packed("text/css", asset!("swagger-ui.css")),
        ["docs", "assets", "redoc.standalone.js"] => packed("text/javascript", asset!("redoc.standalone.js")),
        _ => return None,
    };
    Some(call.only(Method::GET).map(|()| answer))
}
