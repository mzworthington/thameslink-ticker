use ticker_worker::match_docs_route;

#[test]
fn serves_swagger_ui_for_api_paths() {
    for path in ["/api", "/api/"] {
        let resp = match_docs_route(path).expect("expected swagger ui response");
        assert_eq!(resp.content_type, "text/html; charset=utf-8");
        assert!(resp.body.contains("swagger-ui"));
        assert!(resp.body.contains("/api/openapi.yaml"));
        assert!(resp.body.contains(r#"href="/favicon.svg""#));
    }
}

#[test]
fn serves_embedded_favicon_svg() {
    let resp = match_docs_route("/favicon.svg").expect("expected favicon svg");
    assert_eq!(resp.content_type, "image/svg+xml; charset=utf-8");
    assert!(resp.body.contains("<svg"));
    assert!(resp.body.contains("thameslink-ticker"));
}

#[test]
fn serves_embedded_openapi_yaml() {
    let resp = match_docs_route("/api/openapi.yaml").expect("expected openapi yaml");
    assert_eq!(resp.content_type, "application/yaml; charset=utf-8");
    assert!(resp.body.contains("openapi: 3.1.0"));
    assert!(resp.body.contains("getTickerPayload"));
}

#[test]
fn ignores_root_and_unknown_paths() {
    assert!(match_docs_route("/").is_none());
    assert!(match_docs_route("/other").is_none());
}
