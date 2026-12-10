//! Bibliothèque du générateur : modèle, validation, génération et routes HTTP.
//!
//! Le binaire (`main.rs`) ne fait que démarrer le serveur ; tout le reste est
//! ici pour être testable sans ouvrir de port.

pub mod diagram;
pub mod error;
pub mod generator;
pub mod mcp;
pub mod routes;
pub mod validation;
