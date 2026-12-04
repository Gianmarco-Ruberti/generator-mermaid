//! Démarrage du serveur HTTP.

use std::net::SocketAddr;
use std::process::ExitCode;

use generator_mermaid::routes;
use tracing_subscriber::EnvFilter;

/// Port d'écoute par défaut.
const DEFAULT_PORT: u16 = 3000;

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // L'erreur de démarrage est journalisée : elle ne part jamais vers
            // un client, aucun serveur n'existe encore à ce stade.
            tracing::error!(%error, "arrêt du serveur");
            ExitCode::FAILURE
        }
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // Un abonné déjà installé (tests, binaire embarqué) n'est pas une erreur.
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let port = match std::env::var("PORT") {
        Ok(value) => value.parse::<u16>()?,
        Err(_) => DEFAULT_PORT,
    };
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!("éditeur disponible sur http://localhost:{port}");
    axum::serve(listener, routes::router())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    if tokio::signal::ctrl_c().await.is_err() {
        tracing::warn!("signal d'arrêt indisponible");
    }
}
