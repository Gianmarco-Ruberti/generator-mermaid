//! Validation des données envoyées par le navigateur.
//!
//! Le client n'est jamais une source de vérité : tout identifiant, libellé ou
//! ligne libre est contrôlé ici avant d'être inséré dans le code Mermaid.

use crate::diagram::{MAX_IDENTIFIER_CHARS, MAX_TEXT_CHARS};
use crate::error::AppError;

/// Vérifie qu'une collection ne dépasse pas la limite autorisée.
pub fn check_count(count: usize, max: usize, what: &str) -> Result<(), AppError> {
    if count > max {
        return Err(AppError::invalid(format!(
            "Trop de {what} : {max} au maximum."
        )));
    }
    Ok(())
}

/// Vérifie qu'un identifiant Mermaid est utilisable tel quel.
///
/// Mermaid n'accepte que des identifiants alphanumériques (tiret bas admis) :
/// les espaces, accents et symboles couperaient le diagramme.
pub fn check_identifier(id: &str, what: &str) -> Result<(), AppError> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid(format!(
            "L'identifiant de {what} est vide."
        )));
    }
    if trimmed.chars().count() > MAX_IDENTIFIER_CHARS {
        return Err(AppError::invalid(format!(
            "L'identifiant de {what} dépasse {MAX_IDENTIFIER_CHARS} caractères."
        )));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(AppError::invalid(format!(
            "L'identifiant de {what} est invalide : lettres non accentuées, chiffres et tiret bas uniquement."
        )));
    }
    Ok(())
}

/// Vérifie qu'un libellé affiché est présent et de taille raisonnable.
pub fn check_label(label: &str, what: &str) -> Result<(), AppError> {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid(format!("Le libellé de {what} est vide.")));
    }
    if trimmed.chars().count() > MAX_TEXT_CHARS {
        return Err(AppError::invalid(format!(
            "Le libellé de {what} dépasse {MAX_TEXT_CHARS} caractères."
        )));
    }
    Ok(())
}

/// Vérifie une ligne de texte insérée telle quelle dans le diagramme.
///
/// Les accolades sont refusées : elles ferment les blocs Mermaid (`class`,
/// `requirement`) et permettraient de sortir du contexte prévu.
pub fn check_raw_line(line: &str, what: &str) -> Result<(), AppError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid(format!("Une ligne de {what} est vide.")));
    }
    if trimmed.chars().count() > MAX_TEXT_CHARS {
        return Err(AppError::invalid(format!(
            "Une ligne de {what} dépasse {MAX_TEXT_CHARS} caractères."
        )));
    }
    if trimmed.contains(['{', '}', '\n', '\r']) {
        return Err(AppError::invalid(format!(
            "Une ligne de {what} contient un caractère interdit (accolade ou retour à la ligne)."
        )));
    }
    Ok(())
}

/// Vérifie un libellé inséré sans guillemets (points de quadrant, nœuds de kanban).
pub fn check_plain_label(label: &str, what: &str) -> Result<(), AppError> {
    check_label(label, what)?;
    if label.contains(['[', ']', ':', ',', '\n', '\r']) {
        return Err(AppError::invalid(format!(
            "Le libellé de {what} ne peut pas contenir de crochet, de virgule ni de deux-points."
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_identifier_with_accent() {
        // Un identifiant accentué casse le diagramme Mermaid.
        assert!(check_identifier("étape", "nœud").is_err());
    }

    #[test]
    fn accepts_identifier_with_underscore_and_digits() {
        assert!(check_identifier("n_1", "nœud").is_ok());
    }

    #[test]
    fn rejects_empty_label() {
        assert!(check_label("   ", "nœud").is_err());
    }

    #[test]
    fn rejects_raw_line_with_brace() {
        assert!(check_raw_line("class X {", "membre").is_err());
    }
}
