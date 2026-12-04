//! Tests d'intégration de l'API HTTP.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use generator_mermaid::routes::router;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

/// Envoie un corps JSON à `/api/code` et renvoie le statut et la réponse.
async fn post_diagram(payload: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("POST")
        .uri("/api/code")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload.to_string()))
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("le corps de réponse est lisible")
        .to_bytes();
    let body: Value = serde_json::from_slice(&bytes).expect("la réponse est du JSON valide");
    (status, body)
}

#[tokio::test]
async fn generates_flowchart_code() {
    let (status, body) = post_diagram(json!({
        "kind": "flowchart",
        "direction": "TD",
        "nodes": [
            { "id": "a", "label": "Début", "shape": "round" },
            { "id": "b", "label": "Suite", "shape": "rectangle" }
        ],
        "edges": [{ "from": "a", "to": "b", "style": "arrow" }]
    }))
    .await;

    assert_eq!(status, StatusCode::OK);
    let code = body["code"].as_str().expect("le champ code est présent");
    assert!(code.starts_with("flowchart TD"));
    assert!(code.contains("a(\"Début\")"));
    assert!(code.contains("a --> b"));
}

#[tokio::test]
async fn rejects_inconsistent_diagram_with_french_message() {
    let (status, body) = post_diagram(json!({
        "kind": "flowchart",
        "nodes": [{ "id": "a", "label": "A", "shape": "rectangle" }],
        "edges": [{ "from": "a", "to": "inconnu" }]
    }))
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let message = body["error"].as_str().expect("le champ error est présent");
    assert!(message.contains("inconnu"));
}

#[tokio::test]
async fn rejects_unreadable_payload() {
    let request = Request::builder()
        .method("POST")
        .uri("/api/code")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{ ceci n'est pas du JSON"))
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn serves_editor_page() {
    let request = Request::builder()
        .uri("/")
        .body(Body::empty())
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("le corps de réponse est lisible")
        .to_bytes();
    let html = String::from_utf8(bytes.to_vec()).expect("la page est de l'UTF-8 valide");
    assert!(html.contains("Générateur Mermaid"));
}

/// Appelle une route en lecture et renvoie le statut et le corps texte.
async fn get_text(uri: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("le corps de réponse est lisible")
        .to_bytes();
    let body = String::from_utf8(bytes.to_vec()).expect("la réponse est de l'UTF-8 valide");
    (status, body)
}

#[tokio::test]
async fn serves_version_page() {
    let (status, html) = get_text("/version").await;

    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("État du service"));
    assert!(html.contains("/static/js/version.js"));
}

#[tokio::test]
async fn reports_running_version() {
    let (status, body) = get_text("/api/version").await;

    assert_eq!(status, StatusCode::OK);
    let payload: Value = serde_json::from_str(&body).expect("la réponse est du JSON valide");
    assert_eq!(payload["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        payload["started_at_unix"].as_u64().unwrap_or(0) > 0,
        "le démarrage est daté en secondes Unix"
    );
    assert!(
        payload["uptime_seconds"].is_u64(),
        "la durée de service est un entier de secondes"
    );
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let request = Request::builder()
        .uri("/inexistant")
        .body(Body::empty())
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
