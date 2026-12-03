//! Routes HTTP : page de l'éditeur, API de génération et fichiers statiques.

use axum::body::Bytes;
use axum::extract::DefaultBodyLimit;
use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::diagram::Diagram;
use crate::error::AppError;
use crate::generator;

/// Page unique de l'éditeur, embarquée dans le binaire : le serveur n'a pas
/// besoin d'un moteur de template, aucun contenu n'y est injecté.
const INDEX_HTML: &str = include_str!("../templates/index.html");

/// Taille maximale acceptée pour un diagramme envoyé par le navigateur.
const MAX_BODY_BYTES: usize = 1024 * 1024;

/// Corps d'une réponse réussie de l'API.
#[derive(Debug, Serialize)]
pub struct CodeResponse {
    pub code: String,
}

/// Construit le routeur de l'application.
pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/sante", get(health))
        .route("/api/code", post(generate))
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
}
