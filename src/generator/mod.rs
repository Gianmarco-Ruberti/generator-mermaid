//! Production du code Mermaid à partir du modèle validé.
//!
//! Chaque type de diagramme a son module : `graph` pour les diagrammes
//! orientés (nœuds et liens), `charts` pour les diagrammes de données et
//! `extras` pour les familles expérimentales de Mermaid.

mod charts;
mod extras;
mod graph;

use crate::diagram::Diagram;
use crate::error::AppError;

/// Longueur maximale du code produit, en octets.
///
/// Un diagramme valide reste très en dessous : la limite protège surtout la
/// mémoire du serveur et la taille de la réponse envoyée au navigateur.
const MAX_CODE_BYTES: usize = 512 * 1024;

/// Génère le code Mermaid correspondant au diagramme.
pub fn render(diagram: &Diagram) -> Result<String, AppError> {
    let mut code = match diagram {
        Diagram::Flowchart(model) => graph::flowchart(model)?,
        Diagram::State(model) => graph::state(model)?,
        Diagram::Class(model) => graph::class(model)?,
        Diagram::Er(model) => graph::er(model)?,
        Diagram::Mindmap(model) => graph::mindmap(model)?,
        Diagram::Sequence(model) => charts::sequence(model)?,
        Diagram::Gantt(model) => charts::gantt(model)?,
        Diagram::Pie(model) => charts::pie(model)?,
        Diagram::Journey(model) => charts::journey(model)?,
        Diagram::Timeline(model) => charts::timeline(model)?,
        Diagram::GitGraph(model) => charts::git_graph(model)?,
        Diagram::Quadrant(model) => charts::quadrant(model)?,
        Diagram::Xychart(model) => charts::xychart(model)?,
        Diagram::Sankey(model) => charts::sankey(model)?,
        Diagram::Packet(model) => charts::packet(model)?,
        Diagram::Kanban(model) => charts::kanban(model)?,
        Diagram::Block(model) => charts::block(model)?,
        Diagram::Requirement(model) => charts::requirement(model)?,
        Diagram::C4(model) => charts::c4(model)?,
        Diagram::Radar(model) => extras::radar(model)?,
        Diagram::Treemap(model) => extras::treemap(model)?,
        Diagram::Architecture(model) => extras::architecture(model)?,
        Diagram::Ishikawa(model) => extras::ishikawa(model)?,
        Diagram::Usecase(model) => extras::usecase(model)?,
        Diagram::Venn(model) => extras::venn(model)?,
        Diagram::Treeview(model) => extras::tree_view(model)?,
        Diagram::Wardley(model) => extras::wardley(model)?,
        Diagram::Cynefin(model) => extras::cynefin(model)?,
        Diagram::Zenuml(model) => extras::zenuml(model)?,
        Diagram::EventModeling(model) => extras::event_modeling(model)?,
        Diagram::Railroad(model) => extras::railroad("railroad-beta", model)?,
        Diagram::RailroadEbnf(model) => extras::railroad("railroad-ebnf-beta", model)?,
        Diagram::RailroadAbnf(model) => extras::railroad("railroad-abnf-beta", model)?,
        Diagram::RailroadPeg(model) => extras::railroad("railroad-peg-beta", model)?,
        Diagram::Json(model) => extras::json(model)?,
        Diagram::Yaml(model) => extras::yaml(model)?,
    };

    // Un diagramme Mermaid se termine toujours par un saut de ligne, plus
    // agréable à lire dans le presse-papiers et dans l'aperçu.
    if !code.ends_with('\n') {
        code.push('\n');
    }

    if code.len() > MAX_CODE_BYTES {
        return Err(AppError::invalid(
            "Le diagramme généré est trop volumineux : réduisez le nombre d'éléments.",
        ));
    }

    Ok(code)
}

/// Ajoute une ligne au code produit.
pub(crate) fn push_line(out: &mut String, text: impl AsRef<str>) {
    out.push_str(text.as_ref());
    out.push('\n');
}

/// Entoure un libellé de guillemets Mermaid.
///
/// Les guillemets internes deviennent `#quot;` et les retours à la ligne
/// deviennent `<br/>` : sans cela, le libellé fermerait la chaîne ou la ligne
/// et casserait le diagramme.
pub(crate) fn quoted(text: &str) -> String {
    let cleaned = text
        .replace('"', "#quot;")
        .replace('\r', "")
        .replace('\n', "<br/>");
    format!("\"{cleaned}\"")
}

/// Renvoie le contenu nettoyé d'un champ optionnel, s'il n'est pas vide.
pub(crate) fn optional_trim(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|texte| !texte.is_empty())
}

/// Vérifie qu'un identifiant fait partie des nœuds déjà déclarés.
pub(crate) fn check_known(
    known: &std::collections::HashSet<&str>,
    id: &str,
    what: &str,
) -> Result<(), AppError> {
    if known.contains(id) {
        Ok(())
    } else {
        Err(AppError::invalid(format!(
            "{what} référence un élément inconnu : « {id} »."
        )))
    }
}

/// Formate un nombre pour Mermaid : entier sans décimale inutile.
pub(crate) fn number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// Refuse un champ libre contenant une virgule, utilisée comme séparateur.
pub(crate) fn check_no_comma(value: &str, what: &str) -> Result<(), AppError> {
    crate::validation::check_raw_line(value, what)?;
    if value.contains(',') {
        return Err(AppError::invalid(format!(
            "{what} ne peut pas contenir de virgule."
        )));
    }
    Ok(())
}

/// Refuse un champ libre multi-ligne : les noms de section et les titres
/// doivent tenir sur une seule ligne Mermaid.
pub(crate) fn check_single_line(value: &str, what: &str) -> Result<(), AppError> {
    crate::validation::check_label(value, what)?;
    if value.contains(['\n', '\r']) {
        return Err(AppError::invalid(format!(
            "{what} doit tenir sur une seule ligne."
        )));
    }
    Ok(())
}
