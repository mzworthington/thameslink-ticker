pub const OPENAPI_SPEC_YAML: &str = include_str!("../../../docs/openapi/ticker-api.yaml");
pub const FAVICON_SVG: &str = include_str!("../../../docs/assets/logo.svg");

pub const SWAGGER_UI_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Thameslink Ticker Edge API</title>
  <link rel="icon" type="image/svg+xml" href="/favicon.svg" />
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.ui = SwaggerUIBundle({
      url: "/api/openapi.yaml",
      dom_id: "#swagger-ui",
      presets: [SwaggerUIBundle.presets.apis],
      layout: "BaseLayout"
    });
  </script>
</body>
</html>
"##;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocsResponse {
    pub content_type: &'static str,
    pub body: &'static str,
}

#[must_use]
pub fn match_docs_route(path: &str) -> Option<DocsResponse> {
    match path {
        "/api" | "/api/" => Some(DocsResponse {
            content_type: "text/html; charset=utf-8",
            body: SWAGGER_UI_HTML,
        }),
        "/api/openapi.yaml" => Some(DocsResponse {
            content_type: "application/yaml; charset=utf-8",
            body: OPENAPI_SPEC_YAML,
        }),
        "/favicon.svg" => Some(DocsResponse {
            content_type: "image/svg+xml; charset=utf-8",
            body: FAVICON_SVG,
        }),
        _ => None,
    }
}
