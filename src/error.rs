//! Erreur applicative unique, traduite en réponse HTTP.
//!
//! Les messages sont rédigés pour être affichés tels quels dans l'interface :
//! ils ne contiennent jamais de détail interne (backtrace, chemin, contexte
//! technique), seulement ce qui permet à l'utilisateur de corriger sa saisie.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Erreur remontée par les handlers de l'API.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Le diagramme reçu est incohérent ou dépasse les limites autorisées.
    #[error("{0}")]
    InvalidDiagram(String),

    /// La ressource demandée n'existe pas.
    #[error("Ressource introuvable.")]
    NotFound,
}

impl AppError {
    /// Construit une erreur de validation à partir d'un message destiné à l'utilisateur.
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::InvalidDiagram(message.into())
    }

    /// Code HTTP associé à l'erreur.
    fn status(&self) -> StatusCode {
        match self {
            Self::InvalidDiagram(_) => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
        }
    }
}

/// Corps JSON renvoyé au navigateur en cas d'erreur.
#[derive(Debug, Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let message = self.to_string();
        (status, Json(ErrorBody { error: &message })).into_response()
    }
}
