use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use bellwake_server::app;
use tower::ServiceExt;

const PATH: &str = "/bellwake.v1.GameService/GetCapabilities";

#[tokio::test]
async fn discovery_returns_the_server_and_no_unimplemented_features() {
    let request = Request::post(PATH)
        .header("content-type", "application/json")
        .header("connect-protocol-version", "1")
        .body(Body::from("{}"))
        .unwrap();
    let response = app("cloud".into(), None).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["apiVersion"], 1);
    assert_eq!(json["serverId"], "cloud");
    assert!(
        json.get("enabledFeatures")
            .is_none_or(|features| features == &serde_json::json!([]))
    );
}

#[tokio::test]
async fn browser_discovery_allows_only_the_configured_origin() {
    let site = "http://localhost:4321";
    for (configured, requested, expected) in [
        (None, site, None),
        (Some(site), site, Some(site)),
        (Some(site), "https://elsewhere.test", None),
    ] {
        let request = Request::builder()
            .uri(PATH)
            .method("OPTIONS")
            .header("origin", requested)
            .header("access-control-request-method", "POST")
            .header(
                "access-control-request-headers",
                "content-type,connect-protocol-version",
            )
            .body(Body::empty())
            .unwrap();
        let app = app("cloud".into(), configured.map(|s| s.parse().unwrap()));
        let response = app.oneshot(request).await.unwrap();
        let allowed = response.headers().get("access-control-allow-origin");
        assert_eq!(allowed.map(|s| s.to_str().unwrap()), expected);
        if expected.is_some() {
            assert!(response.status().is_success());
            assert_eq!(response.headers()["access-control-allow-methods"], "POST");
            let headers = response.headers()["access-control-allow-headers"]
                .to_str()
                .unwrap();
            assert!(
                headers.contains("content-type") && headers.contains("connect-protocol-version")
            );
        }
    }
}
