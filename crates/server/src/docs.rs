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

fn page(title: &str, head: &str, body: &str) -> Response {
    let meta = "<meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">";
    let head = format!("{meta}<link rel=\"icon\" href=\"data:,\"><title>MinerU API - {title}</title>{head}");
    Html(format!("<!DOCTYPE html>\n<html><head>{head}</head>\n<body>{body}</body></html>\n")).into_response()
}

fn packed(kind: &'static str, data: &'static [u8]) -> Response {
    ([(header::CONTENT_TYPE, kind), (header::CONTENT_ENCODING, "gzip")], data).into_response()
}

const SWAGGER: &str = "<div id=\"swagger-ui\"></div>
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
pub fn answer(call: &Call, path: &[&str]) -> Option<Result<Response>> {
    let answer = match path {
        ["openapi.json"] => packed("application/json", asset!("api_server.json")),
        ["docs"] => page("Swagger UI", "<link rel=\"stylesheet\" href=\"/docs/assets/swagger-ui.css\">", SWAGGER),
        ["redoc"] => page("ReDoc", "<style>body { margin: 0 }</style>", REDOC),
        ["docs", "assets", "swagger-ui-bundle.js"] => packed("text/javascript", asset!("swagger-ui-bundle.js")),
        ["docs", "assets", "swagger-ui.css"] => packed("text/css", asset!("swagger-ui.css")),
        ["docs", "assets", "redoc.standalone.js"] => packed("text/javascript", asset!("redoc.standalone.js")),
        _ => return None,
    };
    Some(call.only(Method::GET).map(|()| answer))
}
