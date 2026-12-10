//! Routes HTTP : page de l'éditeur, page d'état, API de génération et fichiers
//! statiques.

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::diagram::Diagram;
use crate::error::AppError;
use crate::generator;
use crate::mcp;

/// Page unique de l'éditeur, embarquée dans le binaire : le serveur n'a pas
/// besoin d'un moteur de template, aucun contenu n'y est injecté.
const INDEX_HTML: &str = include_str!("../templates/index.html");

/// Page d'état, embarquée elle aussi : elle interroge le serveur et GitHub
/// depuis le navigateur, rien n'y est injecté côté Rust.
const VERSION_HTML: &str = include_str!("../templates/version.html");

/// Démarrage du processus, figé au premier appel : sert à afficher depuis
/// combien de temps le service tourne.
static STARTED_AT: OnceLock<SystemTime> = OnceLock::new();

/// Taille maximale acceptée pour un diagramme envoyé par le navigateur.
const MAX_BODY_BYTES: usize = 1024 * 1024;

/// Corps d'une réponse réussie de l'API.
#[derive(Debug, Serialize)]
pub struct CodeResponse {
    pub code: String,
}

/// Informations que seul le processus connaît : version compilée et durée de
/// service. Tout le reste (commits, releases) vient de l'API GitHub.
#[derive(Debug, Serialize)]
pub struct VersionResponse {
    pub version: &'static str,
    pub started_at_unix: u64,
    pub uptime_seconds: u64,
}

/// Construit le routeur de l'application.
pub fn router() -> Router {
    STARTED_AT.get_or_init(SystemTime::now);

    Router::new()
        .route("/", get(index))
        .route("/version", get(version_page))
        .route("/api/version", get(version_info))
        .route("/sante", get(health))
        .route("/api/code", post(generate))
        .route("/mcp", post(mcp_call).get(mcp_stream))
        .nest_service("/static", serve_static())
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(TraceLayer::new_for_http())
}

fn serve_static() -> ServeDir {
    let root = std::env::var("STATIC_DIR").unwrap_or_else(|_| "static".to_string());
    ServeDir::new(root)
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn version_page() -> Html<&'static str> {
    Html(VERSION_HTML)
}

/// Version et disponibilité du service, lues par la page d'état.
async fn version_info() -> Json<VersionResponse> {
    let started = *STARTED_AT.get_or_init(SystemTime::now);
    // Une horloge qui recule ne doit pas faire échouer la page : on retombe
    // alors sur une durée nulle plutôt que de paniquer.
    let uptime_seconds = SystemTime::now()
        .duration_since(started)
        .map(|duree| duree.as_secs())
        .unwrap_or(0);
    let started_at_unix = started
        .duration_since(UNIX_EPOCH)
        .map(|duree| duree.as_secs())
        .unwrap_or(0);

    Json(VersionResponse {
        version: env!("CARGO_PKG_VERSION"),
        started_at_unix,
        uptime_seconds,
    })
}

/// Sonde utilisée par l'hébergeur pour vérifier que le service répond.
async fn health() -> &'static str {
    "ok"
}

/// Génère le code Mermaid du diagramme reçu.
async fn generate(body: Bytes) -> Result<Json<CodeResponse>, AppError> {
    let diagram: Diagram = serde_json::from_slice(&body).map_err(|error| {
        // Le détail de l'erreur de parsing reste dans les journaux : il décrit
        // la structure interne attendue, inutile pour l'utilisateur.
        tracing::warn!(%error, "charge utile JSON illisible");
        AppError::invalid("Requête invalide : le diagramme n'a pas pu être lu.")
    })?;

    let code = generator::render(&diagram)?;
    Ok(Json(CodeResponse { code }))
}

/// Point d'entrée du serveur MCP : une requête JSON-RPC, une réponse.
async fn mcp_call(body: Bytes) -> Response {
    match mcp::handle(&body) {
        mcp::Reply::Json(value) => Json(value).into_response(),
        mcp::Reply::Accepted => StatusCode::ACCEPTED.into_response(),
    }
}

/// Le transport MCP n'ouvre pas de flux SSE ici : seules les requêtes POST
/// sont acceptées, le client n'a donc rien à écouter.
async fn mcp_stream() -> Response {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        "Le serveur MCP accepte uniquement les requêtes POST.",
    )
        .into_response()
}

async fn not_found() -> AppError {
    AppError::NotFound
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_template_is_embedded() {
        assert!(INDEX_HTML.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn version_template_is_embedded() {
        assert!(VERSION_HTML.contains("<!DOCTYPE html>"));
        assert!(VERSION_HTML.contains("version.js"));
    }
}
