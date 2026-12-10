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

/// Envoie une requête JSON-RPC au serveur MCP.
async fn post_mcp(payload: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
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

/// Génère un diagramme et renvoie son code, en exigeant un statut 200.
async fn generated_code(payload: Value) -> String {
    let (status, body) = post_diagram(payload).await;
    assert_eq!(status, StatusCode::OK, "réponse inattendue : {body}");
    body["code"]
        .as_str()
        .expect("le champ code est présent")
        .to_string()
}

#[tokio::test]
async fn generates_radar_code() {
    let code = generated_code(json!({
        "kind": "radar",
        "title": "Comparaison",
        "max": 5,
        "min": 0,
        "ticks": 5,
        "graticule": "circle",
        "show_legend": true,
        "axes": [{ "id": "cuisine", "label": "Cuisine" }],
        "curves": [{ "id": "a", "label": "Restaurant A", "values": [4] }]
    }))
    .await;

    assert!(code.starts_with("radar-beta"));
    assert!(code.contains("  axis cuisine[\"Cuisine\"]"));
    assert!(code.contains("  curve a[\"Restaurant A\"]{4}"));
}

#[tokio::test]
async fn generates_treemap_code() {
    let code = generated_code(json!({
        "kind": "treemap",
        "nodes": [
            { "id": "ventes", "label": "Ventes", "value": 0, "parent": "" },
            { "id": "livres", "label": "Livres", "value": 12, "parent": "ventes" }
        ]
    }))
    .await;

    assert!(code.starts_with("treemap-beta"));
    assert!(code.contains("\"Ventes\""));
    assert!(code.contains("  \"Livres\": 12"));
}

#[tokio::test]
async fn generates_architecture_code() {
    let code = generated_code(json!({
        "kind": "architecture",
        "groups": [{ "id": "api", "label": "API", "icon": "cloud", "parent": "" }],
        "services": [
            { "id": "web", "label": "Application", "icon": "server", "group": "api" },
            { "id": "db", "label": "Base", "icon": "database", "group": "api" }
        ],
        "edges": [
            { "from": "web", "from_side": "right", "to": "db", "to_side": "left", "arrow": true }
        ]
    }))
    .await;

    assert!(code.starts_with("architecture-beta"));
    assert!(code.contains("  service web(server)[Application] in api"));
    assert!(code.contains("  web:R --> L:db"));
}

#[tokio::test]
async fn generates_ishikawa_code() {
    let code = generated_code(json!({
        "kind": "ishikawa",
        "problem": "Livraison en retard",
        "causes": [
            { "id": "process", "label": "Procédé", "parent": "" },
            { "id": "controle", "label": "Contrôle qualité", "parent": "process" }
        ]
    }))
    .await;

    assert!(code.starts_with("ishikawa-beta"));
    assert!(code.contains("\nLivraison en retard\n"));
    assert!(code.contains("    Contrôle qualité"));
}

#[tokio::test]
async fn generates_usecase_code() {
    let code = generated_code(json!({
        "kind": "usecase",
        "actors": [{ "id": "client", "label": "Client" }],
        "cases": [{ "id": "commander", "label": "Commander", "boundary": "Boutique" }],
        "relations": [{ "from": "client", "to": "commander", "label": "" }]
    }))
    .await;

    assert!(code.starts_with("usecase-beta"));
    assert!(code.contains("actor client(\"Client\")"));
    assert!(code.contains("systemBoundary \"Boutique\""));
    assert!(code.contains("client --> commander"));
}

#[tokio::test]
async fn generates_event_modeling_code() {
    let code = generated_code(json!({
        "kind": "eventmodeling",
        "frames": [
            { "number": "01", "kind": "evt", "label": "Article ajouté", "link": "" },
            { "number": "02", "kind": "rmo", "label": "Panier", "link": "01" }
        ]
    }))
    .await;

    assert!(code.starts_with("eventmodeling"));
    assert!(code.contains("tf 01 evt Article ajouté"));
    assert!(code.contains("tf 02 rmo Panier ->> 01"));
}

#[tokio::test]
async fn generates_venn_code() {
    let code = generated_code(json!({
        "kind": "venn",
        "title": "Chevauchement",
        "sets": [
            { "id": "front", "label": "Frontend", "size": 20 },
            { "id": "back", "label": "Backend", "size": 12 }
        ],
        "unions": [{ "members": ["front", "back"], "label": "API", "size": 3 }]
    }))
    .await;

    assert!(code.starts_with("venn-beta"));
    assert!(code.contains("  set front[\"Frontend\"]:20"));
    assert!(code.contains("  union front,back[\"API\"]:3"));
}

#[tokio::test]
async fn generates_treeview_code() {
    let code = generated_code(json!({
        "kind": "treeview",
        "nodes": [
            { "id": "racine", "label": "mon-projet/", "parent": "" },
            { "id": "src", "label": "src/", "parent": "racine" }
        ]
    }))
    .await;

    assert!(code.starts_with("treeView-beta"));
    assert!(code.contains("mon-projet/"));
    assert!(code.contains("  src/"));
}

#[tokio::test]
async fn generates_wardley_code() {
    let code = generated_code(json!({
        "kind": "wardley",
        "title": "Boutique de thé",
        "components": [
            { "id": "besoin", "label": "Besoin", "visibility": 0.95, "evolution": 0.6, "anchor": true },
            { "id": "tasse", "label": "Tasse de thé", "visibility": 0.8, "evolution": 0.45, "anchor": false }
        ],
        "links": [{ "from": "besoin", "to": "tasse" }],
        "evolutions": [{ "component": "tasse", "target": 0.7 }]
    }))
    .await;

    assert!(code.starts_with("wardley-beta"));
    assert!(code.contains("anchor Besoin [0.95, 0.6]"));
    assert!(code.contains("Besoin -> Tasse de thé"));
    assert!(code.contains("evolve Tasse de thé 0.7"));
}

#[tokio::test]
async fn generates_cynefin_code() {
    let code = generated_code(json!({
        "kind": "cynefin",
        "title": "Incident",
        "items": [{ "domain": "complex", "label": "Explorer la cause" }],
        "transitions": [{ "from": "complex", "to": "clear", "label": "Compris" }]
    }))
    .await;

    assert!(code.starts_with("cynefin-beta"));
    assert!(code.contains("    \"Explorer la cause\""));
    assert!(code.contains("  complex --> clear : \"Compris\""));
}

#[tokio::test]
async fn generates_zenuml_code() {
    let code = generated_code(json!({
        "kind": "zenuml",
        "title": "Démo",
        "participants": [
            { "id": "alice", "label": "Alice" },
            { "id": "bob", "label": "Bob" }
        ],
        "messages": [{ "from": "alice", "to": "bob", "text": "Bonjour Bob" }]
    }))
    .await;

    assert!(code.starts_with("zenuml"));
    assert!(code.contains("  alice as Alice"));
    assert!(code.contains("  alice->bob: Bonjour Bob"));
}

#[tokio::test]
async fn generates_railroad_code_for_each_notation() {
    for (kind, keyword) in [
        ("railroad", "railroad-beta"),
        ("railroad_ebnf", "railroad-ebnf-beta"),
        ("railroad_abnf", "railroad-abnf-beta"),
        ("railroad_peg", "railroad-peg-beta"),
    ] {
        let code = generated_code(json!({
            "kind": kind,
            "source": "digit = \"0\" | \"1\" ;"
        }))
        .await;
        assert!(code.starts_with(keyword), "{kind} : {code}");
        assert!(code.contains("digit = \"0\" | \"1\" ;"));
    }
}

#[tokio::test]
async fn generates_json_document() {
    let code = generated_code(json!({
        "kind": "json",
        "source": "{ \"service\": \"facturation\" }"
    }))
    .await;

    assert!(code.starts_with("json\n"));
    assert!(code.contains("\"service\": \"facturation\""));
}

#[tokio::test]
async fn rejects_unparsable_json_document() {
    let (status, body) = post_diagram(json!({
        "kind": "json",
        "source": "{ \"service\": }"
    }))
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap_or_default().contains("JSON"));
}

#[tokio::test]
async fn generates_yaml_document() {
    let code = generated_code(json!({
        "kind": "yaml",
        "source": "service: facturation\nreplicas: 3"
    }))
    .await;

    assert!(code.starts_with("yaml\nservice: facturation"));
}

#[tokio::test]
async fn serves_mcp_initialize() {
    let (status, body) = post_mcp(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {} }
    }))
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["serverInfo"]["name"], "generator-mermaid");
}

#[tokio::test]
async fn generates_code_through_mcp() {
    let (status, body) = post_mcp(json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "generate_mermaid",
            "arguments": {
                "diagram": {
                    "kind": "radar",
                    "axes": [{ "id": "a", "label": "A" }],
                    "curves": [{ "id": "c", "values": [3] }]
                }
            }
        }
    }))
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["isError"], false);
    let text = body["result"]["content"][0]["text"]
        .as_str()
        .expect("le contenu texte est présent");
    assert!(text.starts_with("radar-beta"));
}

#[tokio::test]
async fn mcp_rejects_get() {
    let request = Request::builder()
        .uri("/mcp")
        .body(Body::empty())
        .expect("la requête de test est constructible");

    let response = router()
        .oneshot(request)
        .await
        .expect("le routeur répond sans erreur de transport");

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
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
