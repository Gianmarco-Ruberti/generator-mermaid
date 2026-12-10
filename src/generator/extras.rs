//! Génération des types de diagrammes expérimentaux de Mermaid et des
//! documents textuels (grammaires railroad, JSON, YAML).

use std::collections::{HashMap, HashSet};

use crate::diagram::{
    ArchitectureDiagram, CynefinDiagram, EventModelingDiagram, IshikawaDiagram, MAX_DOCUMENT_CHARS,
    MAX_EDGES, MAX_NODES, MAX_RECORDS, RadarChart, TextDocument, TreeViewDiagram, TreemapDiagram,
    UsecaseDiagram, VennDiagram, WardleyMap, ZenumlDiagram,
};
use crate::error::AppError;
use crate::generator::{check_known, check_single_line, number, optional_trim, push_line, quoted};
use crate::validation::{check_count, check_identifier, check_label, check_raw_line};

/// Ordonne les nœuds d'une hiérarchie et calcule la profondeur de chacun.
///
/// Un parent inconnu ou une boucle rend le diagramme invalide : Mermaid ne
/// saurait pas où placer le nœud.
fn tree_order(
    ids: &[String],
    parents: &[Option<String>],
    what: &str,
) -> Result<Vec<(usize, usize)>, AppError> {
    let mut index_of: HashMap<&str, usize> = HashMap::new();
    for (index, id) in ids.iter().enumerate() {
        check_identifier(id, what)?;
        if index_of.insert(id.as_str(), index).is_some() {
            return Err(AppError::invalid(format!(
                "L'identifiant « {id} » est utilisé deux fois."
            )));
        }
    }

    let mut children: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    let mut roots: Vec<usize> = Vec::new();
    for (index, parent) in parents.iter().enumerate() {
        match optional_trim(parent) {
            Some(parent) => {
                let parent_index = *index_of.get(parent).ok_or_else(|| {
                    AppError::invalid(format!(
                        "Un {what} référence un parent inconnu : « {parent} »."
                    ))
                })?;
                children[parent_index].push(index);
            }
            None => roots.push(index),
        }
    }

    let mut order = Vec::with_capacity(ids.len());
    let mut visited = vec![false; ids.len()];
    let mut stack: Vec<(usize, usize)> = roots.into_iter().rev().map(|index| (index, 0)).collect();
    while let Some((index, depth)) = stack.pop() {
        if visited[index] {
            return Err(AppError::invalid(
                "La hiérarchie contient une boucle : un nœud ne peut pas être son propre ancêtre.",
            ));
        }
        visited[index] = true;
        order.push((index, depth));
        for child in children[index].iter().rev() {
            stack.push((*child, depth + 1));
        }
    }

    if order.len() != ids.len() {
        return Err(AppError::invalid(
            "La hiérarchie contient une boucle : un nœud ne peut pas être son propre ancêtre.",
        ));
    }
    Ok(order)
}

/// Vérifie un libellé inséré entre guillemets dans une arborescence.
fn check_tree_label(label: &str, what: &str) -> Result<(), AppError> {
    check_single_line(label, what)?;
    if label.contains('"') {
        return Err(AppError::invalid(format!(
            "Le libellé de {what} ne peut pas contenir de guillemet."
        )));
    }
    Ok(())
}

/// Ajoute l'indentation correspondant à la profondeur d'un nœud.
fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}

/// Génère un `radar-beta`.
pub fn radar(model: &RadarChart) -> Result<String, AppError> {
    check_count(model.axes.len(), MAX_RECORDS, "axes")?;
    check_count(model.curves.len(), MAX_RECORDS, "courbes")?;
    if model.axes.is_empty() {
        return Err(AppError::invalid(
            "Un diagramme radar doit déclarer au moins un axe.",
        ));
    }
    if model.curves.is_empty() {
        return Err(AppError::invalid(
            "Un diagramme radar doit contenir au moins une courbe.",
        ));
    }

    let mut known: HashSet<&str> = HashSet::new();
    for axis in &model.axes {
        check_identifier(&axis.id, "axe")?;
        if !known.insert(axis.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant d'axe « {} » est utilisé deux fois.",
                axis.id
            )));
        }
        if let Some(label) = optional_trim(&axis.label) {
            check_single_line(label, "libellé d'axe")?;
        }
    }

    let mut curves: HashSet<&str> = HashSet::new();
    for curve in &model.curves {
        check_identifier(&curve.id, "courbe")?;
        if !curves.insert(curve.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de courbe « {} » est utilisé deux fois.",
                curve.id
            )));
        }
        if curve.values.len() != model.axes.len() {
            return Err(AppError::invalid(format!(
                "La courbe « {} » doit contenir une valeur par axe ({} attendues).",
                curve.id,
                model.axes.len()
            )));
        }
        if curve.values.iter().any(|value| !value.is_finite()) {
            return Err(AppError::invalid(
                "Les valeurs d'une courbe doivent être des nombres finis.",
            ));
        }
        if let Some(label) = optional_trim(&curve.label) {
            check_single_line(label, "libellé de courbe")?;
        }
    }

    if let (Some(min), Some(max)) = (model.min, model.max) {
        if !min.is_finite() || !max.is_finite() || min >= max {
            return Err(AppError::invalid(
                "Les bornes du radar sont invalides : le minimum doit être inférieur au maximum.",
            ));
        }
    }
    if let Some(ticks) = model.ticks {
        if !ticks.is_finite() || ticks.fract() != 0.0 || !(1.0..=20.0).contains(&ticks) {
            return Err(AppError::invalid(
                "Le nombre de graduations doit être un entier compris entre 1 et 20.",
            ));
        }
    }

    let mut out = String::new();
    push_line(&mut out, "radar-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }
    for axis in &model.axes {
        match optional_trim(&axis.label) {
            Some(label) => push_line(&mut out, format!("  axis {}[\"{label}\"]", axis.id)),
            None => push_line(&mut out, format!("  axis {}", axis.id)),
        }
    }
    for curve in &model.curves {
        let values = curve
            .values
            .iter()
            .map(|value| number(*value))
            .collect::<Vec<_>>()
            .join(", ");
        let name = optional_trim(&curve.label)
            .map(|label| format!("[\"{label}\"]"))
            .unwrap_or_default();
        push_line(&mut out, format!("  curve {}{name}{{{values}}}", curve.id));
    }
    push_line(
        &mut out,
        format!("  graticule {}", model.graticule.as_mermaid()),
    );
    if let Some(max) = model.max {
        push_line(&mut out, format!("  max {}", number(max)));
    }
    if let Some(min) = model.min {
        push_line(&mut out, format!("  min {}", number(min)));
    }
    if let Some(ticks) = model.ticks {
        push_line(&mut out, format!("  ticks {}", number(ticks)));
    }
    if !model.show_legend {
        push_line(&mut out, "  showLegend false");
    }

    Ok(out)
}

/// Génère un `treemap-beta`.
pub fn treemap(model: &TreemapDiagram) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "nœuds")?;
    if model.nodes.is_empty() {
        return Err(AppError::invalid(
            "Un treemap doit contenir au moins un nœud.",
        ));
    }

    for node in &model.nodes {
        check_tree_label(&node.label, "nœud")?;
    }
    let ids = model
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect::<Vec<_>>();
    let parents = model
        .nodes
        .iter()
        .map(|node| node.parent.clone())
        .collect::<Vec<_>>();
    let order = tree_order(&ids, &parents, "nœud")?;

    let mut index_of: HashMap<&str, usize> = HashMap::new();
    for (index, id) in ids.iter().enumerate() {
        index_of.insert(id.as_str(), index);
    }
    let mut has_children = vec![false; model.nodes.len()];
    for parent in &parents {
        if let Some(parent) = optional_trim(parent) {
            let parent_index = *index_of.get(parent).ok_or_else(|| {
                AppError::invalid(format!(
                    "Un nœud référence un parent inconnu : « {parent} »."
                ))
            })?;
            has_children[parent_index] = true;
        }
    }

    for (index, _) in &order {
        let node = &model.nodes[*index];
        // Une section (nœud avec enfants) n'affiche pas de valeur : celle
        // saisie dans le formulaire est ignorée plutôt que refusée.
        if has_children[*index] {
            continue;
        }
        match node.value {
            Some(value) if value.is_finite() && value > 0.0 => {}
            _ => {
                return Err(AppError::invalid(format!(
                    "La feuille « {} » doit avoir une valeur strictement positive.",
                    node.label.trim()
                )));
            }
        }
    }

    let mut out = String::new();
    push_line(&mut out, "treemap-beta");
    for (index, depth) in order {
        let node = &model.nodes[index];
        let line = match node.value {
            Some(value) if !has_children[index] => format!(
                "{}{}: {}",
                indent(depth),
                quoted(node.label.trim()),
                number(value)
            ),
            _ => format!("{}{}", indent(depth), quoted(node.label.trim())),
        };
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Contrôle un nom d'icône d'architecture (nom simple ou paquet iconify).
fn check_icon(icon: &str) -> Result<(), AppError> {
    if icon.is_empty() {
        return Ok(());
    }
    if !icon
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
    {
        return Err(AppError::invalid(
            "Icône invalide : lettres, chiffres, tiret, tiret bas et deux-points uniquement.",
        ));
    }
    Ok(())
}

/// Génère un `architecture-beta`.
pub fn architecture(model: &ArchitectureDiagram) -> Result<String, AppError> {
    check_count(model.groups.len(), MAX_NODES, "groupes")?;
    check_count(model.services.len(), MAX_NODES, "services")?;
    check_count(model.edges.len(), MAX_EDGES, "liens")?;

    let mut group_ids: HashSet<&str> = HashSet::new();
    for group in &model.groups {
        check_identifier(&group.id, "groupe")?;
        check_single_line(&group.label, "libellé de groupe")?;
        if !group_ids.insert(group.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de groupe « {} » est utilisé deux fois.",
                group.id
            )));
        }
        if let Some(icon) = optional_trim(&group.icon) {
            check_icon(icon)?;
        }
    }
    for group in &model.groups {
        if let Some(parent) = optional_trim(&group.parent) {
            if !group_ids.contains(parent) {
                return Err(AppError::invalid(format!(
                    "Le groupe « {} » appartient à un groupe inconnu : « {parent} ».",
                    group.id
                )));
            }
        }
    }
    let group_ids_vec = model
        .groups
        .iter()
        .map(|group| group.id.clone())
        .collect::<Vec<_>>();
    let group_parents = model
        .groups
        .iter()
        .map(|group| group.parent.clone())
        .collect::<Vec<_>>();
    let group_order = tree_order(&group_ids_vec, &group_parents, "groupe")?;

    let mut known: HashSet<&str> = HashSet::new();
    for service in &model.services {
        check_identifier(&service.id, "service")?;
        check_single_line(&service.label, "libellé de service")?;
        if group_ids.contains(service.id.as_str()) || !known.insert(service.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de service « {} » est déjà utilisé.",
                service.id
            )));
        }
        if let Some(icon) = optional_trim(&service.icon) {
            check_icon(icon)?;
        }
        if let Some(group) = optional_trim(&service.group) {
            if !group_ids.contains(group) {
                return Err(AppError::invalid(format!(
                    "Le service « {} » appartient à un groupe inconnu : « {group} ».",
                    service.id
                )));
            }
        }
    }

    let mut out = String::new();
    push_line(&mut out, "architecture-beta");
    for (index, _) in group_order {
        let group = &model.groups[index];
        let icon = optional_trim(&group.icon).unwrap_or("cloud");
        let mut line = format!("  group {}({icon})[{}]", group.id, group.label.trim());
        if let Some(parent) = optional_trim(&group.parent) {
            line.push_str(&format!(" in {parent}"));
        }
        push_line(&mut out, line);
    }
    for service in &model.services {
        let icon = optional_trim(&service.icon).unwrap_or("server");
        let mut line = format!("  service {}({icon})[{}]", service.id, service.label.trim());
        if let Some(group) = optional_trim(&service.group) {
            line.push_str(&format!(" in {group}"));
        }
        push_line(&mut out, line);
    }
    for edge in &model.edges {
        check_known(&known, &edge.from, "Un lien")?;
        check_known(&known, &edge.to, "Un lien")?;
        let arrow = if edge.arrow { "-->" } else { "--" };
        push_line(
            &mut out,
            format!(
                "  {}:{} {arrow} {}:{}",
                edge.from,
                edge.from_side.as_mermaid(),
                edge.to_side.as_mermaid(),
                edge.to
            ),
        );
    }

    Ok(out)
}

/// Génère un `ishikawa-beta`.
pub fn ishikawa(model: &IshikawaDiagram) -> Result<String, AppError> {
    check_count(model.causes.len(), MAX_NODES, "causes")?;
    check_single_line(&model.problem, "problème")?;

    for cause in &model.causes {
        check_tree_label(&cause.label, "cause")?;
    }
    let ids = model
        .causes
        .iter()
        .map(|cause| cause.id.clone())
        .collect::<Vec<_>>();
    let parents = model
        .causes
        .iter()
        .map(|cause| cause.parent.clone())
        .collect::<Vec<_>>();
    let order = tree_order(&ids, &parents, "cause")?;

    let mut out = String::new();
    push_line(&mut out, "ishikawa-beta");
    push_line(&mut out, model.problem.trim());
    for (index, depth) in order {
        push_line(
            &mut out,
            format!("{}{}", indent(depth + 1), model.causes[index].label.trim()),
        );
    }

    Ok(out)
}

/// Génère un `usecase-beta`.
pub fn usecase(model: &UsecaseDiagram) -> Result<String, AppError> {
    check_count(model.actors.len(), MAX_NODES, "acteurs")?;
    check_count(model.cases.len(), MAX_NODES, "cas d'utilisation")?;
    check_count(model.relations.len(), MAX_EDGES, "relations")?;

    let mut known: HashSet<&str> = HashSet::new();
    for actor in &model.actors {
        check_identifier(&actor.id, "acteur")?;
        if !known.insert(actor.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant d'acteur « {} » est utilisé deux fois.",
                actor.id
            )));
        }
        if let Some(label) = optional_trim(&actor.label) {
            check_single_line(label, "libellé d'acteur")?;
        }
    }
    for case in &model.cases {
        check_identifier(&case.id, "cas d'utilisation")?;
        if !known.insert(case.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de cas « {} » est utilisé deux fois.",
                case.id
            )));
        }
        if let Some(label) = optional_trim(&case.label) {
            check_single_line(label, "libellé de cas")?;
        }
    }
    for relation in &model.relations {
        check_known(&known, &relation.from, "Une relation")?;
        check_known(&known, &relation.to, "Une relation")?;
        if let Some(label) = optional_trim(&relation.label) {
            check_single_line(label, "libellé de relation")?;
        }
    }

    let mut out = String::new();
    push_line(&mut out, "usecase-beta");
    for actor in &model.actors {
        match optional_trim(&actor.label) {
            Some(label) => push_line(&mut out, format!("actor {}(\"{label}\")", actor.id)),
            None => push_line(&mut out, format!("actor {}", actor.id)),
        }
    }

    // Les cas consécutifs d'une même frontière sont encadrés : Mermaid ouvre la
    // frontière avec `systemBoundary` et la referme avec `end`.
    let mut current_boundary: Option<String> = None;
    for case in &model.cases {
        let boundary = optional_trim(&case.boundary).map(str::to_string);
        if boundary != current_boundary {
            if current_boundary.is_some() {
                push_line(&mut out, "end");
            }
            if let Some(boundary) = &boundary {
                check_single_line(boundary, "frontière")?;
                push_line(&mut out, format!("systemBoundary \"{boundary}\""));
            }
            current_boundary = boundary;
        }
        let prefix = if current_boundary.is_some() { "  " } else { "" };
        match optional_trim(&case.label) {
            Some(label) => push_line(&mut out, format!("{prefix}{}(\"{label}\")", case.id)),
            None => push_line(&mut out, format!("{prefix}{}", case.id)),
        }
    }
    if current_boundary.is_some() {
        push_line(&mut out, "end");
    }

    for relation in &model.relations {
        match optional_trim(&relation.label) {
            Some(label) => push_line(
                &mut out,
                format!("{} -- \"{label}\" --> {}", relation.from, relation.to),
            ),
            None => push_line(&mut out, format!("{} --> {}", relation.from, relation.to)),
        }
    }

    Ok(out)
}

/// Génère un `eventmodeling`.
pub fn event_modeling(model: &EventModelingDiagram) -> Result<String, AppError> {
    check_count(model.frames.len(), MAX_RECORDS, "lignes")?;

    let mut numbers: HashSet<&str> = HashSet::new();
    for frame in &model.frames {
        check_identifier(&frame.number, "numéro")?;
        if !numbers.insert(frame.number.as_str()) {
            return Err(AppError::invalid(format!(
                "Le numéro « {} » est utilisé deux fois.",
                frame.number
            )));
        }
        check_raw_line(&frame.label, "ligne")?;
    }
    for frame in &model.frames {
        if let Some(link) = optional_trim(&frame.link) {
            if !numbers.contains(link) {
                return Err(AppError::invalid(format!(
                    "La ligne « {} » pointe vers un numéro inconnu : « {link} ».",
                    frame.number
                )));
            }
        }
    }

    let mut out = String::new();
    push_line(&mut out, "eventmodeling");
    for frame in &model.frames {
        let mut line = format!(
            "tf {} {} {}",
            frame.number,
            frame.kind.as_mermaid(),
            frame.label.trim()
        );
        if let Some(link) = optional_trim(&frame.link) {
            line.push_str(&format!(" ->> {link}"));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère un `venn-beta`.
pub fn venn(model: &VennDiagram) -> Result<String, AppError> {
    check_count(model.sets.len(), MAX_NODES, "ensembles")?;
    check_count(model.unions.len(), MAX_RECORDS, "intersections")?;
    if model.sets.is_empty() {
        return Err(AppError::invalid(
            "Un diagramme de Venn doit déclarer au moins un ensemble.",
        ));
    }

    let mut known: HashSet<&str> = HashSet::new();
    for set in &model.sets {
        check_identifier(&set.id, "ensemble")?;
        if !known.insert(set.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant d'ensemble « {} » est utilisé deux fois.",
                set.id
            )));
        }
        if let Some(label) = optional_trim(&set.label) {
            check_single_line(label, "libellé d'ensemble")?;
        }
        if let Some(size) = set.size {
            if !size.is_finite() || size <= 0.0 {
                return Err(AppError::invalid(format!(
                    "La taille de l'ensemble « {} » doit être strictement positive.",
                    set.id
                )));
            }
        }
    }
    for union in &model.unions {
        if union.members.len() < 2 {
            return Err(AppError::invalid(
                "Une intersection doit réunir au moins deux ensembles.",
            ));
        }
        for member in &union.members {
            check_known(&known, member, "Une intersection")?;
        }
        if let Some(label) = optional_trim(&union.label) {
            check_single_line(label, "libellé d'intersection")?;
        }
        if let Some(size) = union.size {
            if !size.is_finite() || size <= 0.0 {
                return Err(AppError::invalid(
                    "La taille d'une intersection doit être strictement positive.",
                ));
            }
        }
    }

    let mut out = String::new();
    push_line(&mut out, "venn-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {}", quoted(title)));
    }
    for set in &model.sets {
        let mut line = String::from("  set ");
        match optional_trim(&set.label) {
            Some(label) => line.push_str(&format!("{}[\"{label}\"]", set.id)),
            None => line.push_str(&set.id),
        }
        if let Some(size) = set.size {
            line.push_str(&format!(":{}", number(size)));
        }
        push_line(&mut out, line);
    }
    for union in &model.unions {
        let mut line = format!("  union {}", union.members.join(","));
        if let Some(label) = optional_trim(&union.label) {
            line.push_str(&format!("[\"{label}\"]"));
        }
        if let Some(size) = union.size {
            line.push_str(&format!(":{}", number(size)));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Libellé d'une entrée d'arborescence : les noms simples restent nus, les
/// autres sont mis entre guillemets, comme dans la documentation Mermaid.
fn tree_label(label: &str) -> String {
    if label
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
    {
        label.to_string()
    } else {
        quoted(label)
    }
}

/// Génère un `treeView-beta`.
pub fn tree_view(model: &TreeViewDiagram) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "entrées")?;
    if model.nodes.is_empty() {
        return Err(AppError::invalid(
            "Une arborescence doit contenir au moins une entrée.",
        ));
    }

    for node in &model.nodes {
        check_tree_label(&node.label, "entrée")?;
    }
    let ids = model
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect::<Vec<_>>();
    let parents = model
        .nodes
        .iter()
        .map(|node| node.parent.clone())
        .collect::<Vec<_>>();
    let order = tree_order(&ids, &parents, "entrée")?;

    let mut out = String::new();
    push_line(&mut out, "treeView-beta");
    for (index, depth) in order {
        push_line(
            &mut out,
            format!(
                "{}{}",
                indent(depth),
                tree_label(model.nodes[index].label.trim())
            ),
        );
    }

    Ok(out)
}

/// Contrôle un nom d'élément Wardley : il tient sur une ligne et n'ouvre pas de
/// parenthèse carrée, réservée aux coordonnées.
fn check_wardley_name(label: &str, what: &str) -> Result<(), AppError> {
    check_label(label, what)?;
    if label.contains(['[', ']', '\n', '\r']) {
        return Err(AppError::invalid(format!(
            "Le nom de {what} ne peut pas contenir de crochet."
        )));
    }
    Ok(())
}

/// Génère un `wardley-beta`.
pub fn wardley(model: &WardleyMap) -> Result<String, AppError> {
    check_count(model.components.len(), MAX_NODES, "composantes")?;
    check_count(model.links.len(), MAX_EDGES, "liens")?;
    check_count(model.evolutions.len(), MAX_RECORDS, "évolutions")?;
    if model.components.is_empty() {
        return Err(AppError::invalid(
            "Une carte Wardley doit contenir au moins une composante.",
        ));
    }

    let mut index_of: HashMap<&str, usize> = HashMap::new();
    for (index, component) in model.components.iter().enumerate() {
        check_identifier(&component.id, "composante")?;
        check_wardley_name(component.label.trim(), "composante")?;
        if index_of.insert(component.id.as_str(), index).is_some() {
            return Err(AppError::invalid(format!(
                "L'identifiant de composante « {} » est utilisé deux fois.",
                component.id
            )));
        }
        for (value, what) in [
            (component.visibility, "visibilité"),
            (component.evolution, "maturité"),
        ] {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Err(AppError::invalid(format!(
                    "La {what} de « {} » doit être comprise entre 0 et 1.",
                    component.label.trim()
                )));
            }
        }
    }

    let mut out = String::new();
    push_line(&mut out, "wardley-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("title {title}"));
    }
    for component in &model.components {
        let keyword = if component.anchor {
            "anchor"
        } else {
            "component"
        };
        push_line(
            &mut out,
            format!(
                "{keyword} {} [{}, {}]",
                component.label.trim(),
                number(component.visibility),
                number(component.evolution)
            ),
        );
    }
    for link in &model.links {
        let from = index_of.get(link.from.as_str()).ok_or_else(|| {
            AppError::invalid(format!(
                "Un lien part d'une composante inconnue : « {} ».",
                link.from
            ))
        })?;
        let to = index_of.get(link.to.as_str()).ok_or_else(|| {
            AppError::invalid(format!(
                "Un lien vise une composante inconnue : « {} ».",
                link.to
            ))
        })?;
        push_line(
            &mut out,
            format!(
                "{} -> {}",
                model.components[*from].label.trim(),
                model.components[*to].label.trim()
            ),
        );
    }
    for evolution in &model.evolutions {
        let index = index_of.get(evolution.component.as_str()).ok_or_else(|| {
            AppError::invalid(format!(
                "Une évolution vise une composante inconnue : « {} ».",
                evolution.component
            ))
        })?;
        if !evolution.target.is_finite() || !(0.0..=1.0).contains(&evolution.target) {
            return Err(AppError::invalid(
                "La cible d'une évolution doit être comprise entre 0 et 1.",
            ));
        }
        push_line(
            &mut out,
            format!(
                "evolve {} {}",
                model.components[*index].label.trim(),
                number(evolution.target)
            ),
        );
    }

    Ok(out)
}

/// Génère un `cynefin-beta`.
pub fn cynefin(model: &CynefinDiagram) -> Result<String, AppError> {
    check_count(model.items.len(), MAX_RECORDS, "éléments")?;
    check_count(model.transitions.len(), MAX_RECORDS, "transitions")?;

    for item in &model.items {
        check_tree_label(&item.label, "élément")?;
    }
    for transition in &model.transitions {
        if let Some(label) = optional_trim(&transition.label) {
            check_single_line(label, "libellé de transition")?;
        }
    }

    let mut out = String::new();
    push_line(&mut out, "cynefin-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }

    let mut current: Option<&'static str> = None;
    for item in &model.items {
        let domain = item.domain.as_mermaid();
        if current != Some(domain) {
            push_line(&mut out, format!("  {domain}"));
            current = Some(domain);
        }
        push_line(&mut out, format!("    {}", quoted(item.label.trim())));
    }

    for transition in &model.transitions {
        let mut line = format!(
            "  {} --> {}",
            transition.from.as_mermaid(),
            transition.to.as_mermaid()
        );
        if let Some(label) = optional_trim(&transition.label) {
            line.push_str(&format!(" : {}", quoted(label)));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère un `zenuml`.
pub fn zenuml(model: &ZenumlDiagram) -> Result<String, AppError> {
    check_count(model.participants.len(), MAX_NODES, "participants")?;
    check_count(model.messages.len(), MAX_EDGES, "messages")?;

    let mut known: HashSet<&str> = HashSet::new();
    for participant in &model.participants {
        check_identifier(&participant.id, "participant")?;
        if !known.insert(participant.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de participant « {} » est utilisé deux fois.",
                participant.id
            )));
        }
        if let Some(label) = optional_trim(&participant.label) {
            check_single_line(label, "libellé de participant")?;
        }
    }
    for message in &model.messages {
        check_known(&known, &message.from, "Un message")?;
        check_known(&known, &message.to, "Un message")?;
        check_raw_line(&message.text, "message")?;
    }

    let mut out = String::new();
    push_line(&mut out, "zenuml");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }
    for participant in &model.participants {
        match optional_trim(&participant.label) {
            Some(label) => push_line(&mut out, format!("  {} as {label}", participant.id)),
            None => push_line(&mut out, format!("  {}", participant.id)),
        }
    }
    for message in &model.messages {
        push_line(
            &mut out,
            format!(
                "  {}->{}: {}",
                message.from,
                message.to,
                message.text.trim()
            ),
        );
    }

    Ok(out)
}

/// Contenu nettoyé d'un document, contrôlé en taille.
fn document_source<'a>(model: &'a TextDocument, what: &str) -> Result<&'a str, AppError> {
    let source = model.source.trim_end();
    if source.trim().is_empty() {
        return Err(AppError::invalid(format!("Le {what} est vide.")));
    }
    if source.chars().count() > MAX_DOCUMENT_CHARS {
        return Err(AppError::invalid(format!(
            "Le {what} dépasse {MAX_DOCUMENT_CHARS} caractères."
        )));
    }
    Ok(source)
}

/// Prépare un diagramme dont le corps est un document écrit tel quel.
///
/// Le mot-clé Mermaid reste décidé par le serveur : le document ne peut donc
/// pas changer de type de diagramme.
fn text_diagram(keyword: &str, source: &str) -> String {
    let mut out = String::new();
    push_line(&mut out, keyword);
    out.push_str(source);
    out
}

/// Génère une grammaire railroad (`railroad-beta` et ses variantes).
pub fn railroad(keyword: &str, model: &TextDocument) -> Result<String, AppError> {
    let source = document_source(model, "document railroad")?;
    Ok(text_diagram(keyword, source))
}

/// Génère un diagramme `json`.
pub fn json(model: &TextDocument) -> Result<String, AppError> {
    let source = document_source(model, "document JSON")?;
    serde_json::from_str::<serde_json::Value>(source).map_err(|error| {
        // Le détail du parseur ne dit rien d'utile à l'utilisateur, mais il
        // reste dans les journaux pour le diagnostic.
        tracing::debug!(%error, "document JSON invalide");
        AppError::invalid(
            "Le document JSON est invalide : vérifiez les accolades, les virgules et les guillemets.",
        )
    })?;
    Ok(text_diagram("json", source))
}

/// Génère un diagramme `yaml`.
///
/// Le YAML n'est pas analysé (aucun analyseur dans les dépendances) : seules
/// les erreurs qui cassent toujours le rendu sont refusées.
pub fn yaml(model: &TextDocument) -> Result<String, AppError> {
    let source = document_source(model, "document YAML")?;
    if source.contains('\t') {
        return Err(AppError::invalid(
            "Un document YAML ne contient pas de tabulation : indentez avec des espaces.",
        ));
    }
    Ok(text_diagram("yaml", source))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagram::{
        ArchitectureEdge, ArchitectureGroup, ArchitectureService, CynefinItem, CynefinTransition,
        EventFrame, IshikawaCause, RadarAxis, RadarCurve, TreeViewNode, TreemapNode, UsecaseActor,
        UsecaseCase, UsecaseRelation, VennSet, VennUnion, WardleyComponent, WardleyLink,
        ZenumlMessage, ZenumlParticipant,
    };

    #[test]
    fn renders_radar_with_axes_and_curve() {
        let model = RadarChart {
            title: Some("Notes".to_string()),
            max: Some(100.0),
            min: Some(0.0),
            ticks: Some(4.0),
            graticule: Default::default(),
            show_legend: true,
            axes: vec![
                RadarAxis {
                    id: "maths".to_string(),
                    label: Some("Maths".to_string()),
                },
                RadarAxis {
                    id: "arts".to_string(),
                    label: None,
                },
            ],
            curves: vec![RadarCurve {
                id: "alice".to_string(),
                label: Some("Alice".to_string()),
                values: vec![85.0, 90.0],
            }],
        };
        let code = radar(&model).expect("le radar est valide");
        assert!(code.contains("  axis maths[\"Maths\"]"));
        assert!(code.contains("  curve alice[\"Alice\"]{85, 90}"));
        assert!(code.contains("  max 100"));
        assert!(!code.contains("showLegend"));
    }

    #[test]
    fn rejects_radar_curve_with_missing_value() {
        let model = RadarChart {
            axes: vec![RadarAxis {
                id: "a".to_string(),
                label: None,
            }],
            curves: vec![RadarCurve {
                id: "c".to_string(),
                label: None,
                values: vec![1.0, 2.0],
            }],
            ..Default::default()
        };
        assert!(radar(&model).is_err());
    }

    #[test]
    fn renders_treemap_hierarchy() {
        let model = TreemapDiagram {
            nodes: vec![
                TreemapNode {
                    id: "s1".to_string(),
                    label: "Ventes".to_string(),
                    value: None,
                    parent: None,
                },
                TreemapNode {
                    id: "l1".to_string(),
                    label: "Livres".to_string(),
                    value: Some(12.0),
                    parent: Some("s1".to_string()),
                },
            ],
        };
        let code = treemap(&model).expect("le treemap est valide");
        assert!(code.contains("\"Ventes\""));
        assert!(code.contains("  \"Livres\": 12"));
    }

    #[test]
    fn rejects_treemap_leaf_without_value() {
        let model = TreemapDiagram {
            nodes: vec![TreemapNode {
                id: "l1".to_string(),
                label: "Orpheline".to_string(),
                value: None,
                parent: None,
            }],
        };
        assert!(treemap(&model).is_err());
    }

    #[test]
    fn renders_architecture_with_group_and_arrow() {
        let model = ArchitectureDiagram {
            groups: vec![ArchitectureGroup {
                id: "api".to_string(),
                label: "API".to_string(),
                icon: Some("cloud".to_string()),
                parent: None,
            }],
            services: vec![
                ArchitectureService {
                    id: "db".to_string(),
                    label: "Base".to_string(),
                    icon: Some("database".to_string()),
                    group: Some("api".to_string()),
                },
                ArchitectureService {
                    id: "srv".to_string(),
                    label: "Serveur".to_string(),
                    icon: None,
                    group: None,
                },
            ],
            edges: vec![ArchitectureEdge {
                from: "db".to_string(),
                from_side: crate::diagram::ArchSide::Right,
                to: "srv".to_string(),
                to_side: crate::diagram::ArchSide::Left,
                arrow: true,
            }],
        };
        let code = architecture(&model).expect("l'architecture est valide");
        assert!(code.contains("  group api(cloud)[API]"));
        assert!(code.contains("  service db(database)[Base] in api"));
        assert!(code.contains("  db:R --> L:srv"));
    }

    #[test]
    fn renders_ishikawa_causes_nested() {
        let model = IshikawaDiagram {
            problem: "Photo floue".to_string(),
            causes: vec![
                IshikawaCause {
                    id: "process".to_string(),
                    label: "Procédé".to_string(),
                    parent: None,
                },
                IshikawaCause {
                    id: "focus".to_string(),
                    label: "Mise au point".to_string(),
                    parent: Some("process".to_string()),
                },
            ],
        };
        let code = ishikawa(&model).expect("l'ishikawa est valide");
        assert!(code.contains("Photo floue"));
        assert!(code.contains("  Procédé"));
        assert!(code.contains("    Mise au point"));
    }

    #[test]
    fn rejects_hierarchy_cycle() {
        let model = TreeViewDiagram {
            nodes: vec![
                TreeViewNode {
                    id: "a".to_string(),
                    label: "a".to_string(),
                    parent: Some("b".to_string()),
                },
                TreeViewNode {
                    id: "b".to_string(),
                    label: "b".to_string(),
                    parent: Some("a".to_string()),
                },
            ],
        };
        assert!(tree_view(&model).is_err());
    }

    #[test]
    fn renders_usecase_with_boundary() {
        let model = UsecaseDiagram {
            actors: vec![UsecaseActor {
                id: "client".to_string(),
                label: Some("Client".to_string()),
            }],
            cases: vec![UsecaseCase {
                id: "payer".to_string(),
                label: Some("Payer".to_string()),
                boundary: Some("Boutique".to_string()),
            }],
            relations: vec![UsecaseRelation {
                from: "client".to_string(),
                to: "payer".to_string(),
                label: None,
            }],
        };
        let code = usecase(&model).expect("le cas d'utilisation est valide");
        assert!(code.contains("actor client(\"Client\")"));
        assert!(code.contains("systemBoundary \"Boutique\""));
        assert!(code.contains("  payer(\"Payer\")"));
        assert!(code.contains("client --> payer"));
    }

    #[test]
    fn renders_event_modeling_link() {
        let model = EventModelingDiagram {
            frames: vec![
                EventFrame {
                    number: "01".to_string(),
                    kind: crate::diagram::EventFrameKind::Event,
                    label: "Article ajouté".to_string(),
                    link: None,
                },
                EventFrame {
                    number: "02".to_string(),
                    kind: crate::diagram::EventFrameKind::ReadModel,
                    label: "Panier".to_string(),
                    link: Some("01".to_string()),
                },
            ],
        };
        let code = event_modeling(&model).expect("le diagramme est valide");
        assert!(code.contains("tf 01 evt Article ajouté"));
        assert!(code.contains("tf 02 rmo Panier ->> 01"));
    }

    #[test]
    fn rejects_event_modeling_unknown_link() {
        let model = EventModelingDiagram {
            frames: vec![EventFrame {
                number: "01".to_string(),
                kind: Default::default(),
                label: "Écran".to_string(),
                link: Some("99".to_string()),
            }],
        };
        assert!(event_modeling(&model).is_err());
    }

    #[test]
    fn renders_venn_with_union_and_sizes() {
        let model = VennDiagram {
            title: Some("Chevauchement".to_string()),
            sets: vec![
                VennSet {
                    id: "front".to_string(),
                    label: Some("Front".to_string()),
                    size: Some(20.0),
                },
                VennSet {
                    id: "back".to_string(),
                    label: None,
                    size: None,
                },
            ],
            unions: vec![VennUnion {
                members: vec!["front".to_string(), "back".to_string()],
                label: Some("API".to_string()),
                size: None,
            }],
        };
        let code = venn(&model).expect("le diagramme de Venn est valide");
        assert!(code.contains("  set front[\"Front\"]:20"));
        assert!(code.contains("  set back"));
        assert!(code.contains("  union front,back[\"API\"]"));
    }

    #[test]
    fn quotes_treeview_names_with_spaces() {
        let model = TreeViewDiagram {
            nodes: vec![
                TreeViewNode {
                    id: "root".to_string(),
                    label: "mon projet".to_string(),
                    parent: None,
                },
                TreeViewNode {
                    id: "src".to_string(),
                    label: "src/".to_string(),
                    parent: Some("root".to_string()),
                },
            ],
        };
        let code = tree_view(&model).expect("l'arborescence est valide");
        assert!(code.contains("\"mon projet\""));
        assert!(code.contains("  src/"));
    }

    #[test]
    fn renders_wardley_with_anchor_and_evolve() {
        let model = WardleyMap {
            title: Some("Boutique".to_string()),
            components: vec![
                WardleyComponent {
                    id: "besoin".to_string(),
                    label: "Besoin".to_string(),
                    visibility: 0.95,
                    evolution: 0.6,
                    anchor: true,
                },
                WardleyComponent {
                    id: "tasse".to_string(),
                    label: "Tasse de thé".to_string(),
                    visibility: 0.8,
                    evolution: 0.4,
                    anchor: false,
                },
            ],
            links: vec![WardleyLink {
                from: "besoin".to_string(),
                to: "tasse".to_string(),
            }],
            evolutions: vec![crate::diagram::WardleyEvolution {
                component: "tasse".to_string(),
                target: 0.7,
            }],
        };
        let code = wardley(&model).expect("la carte Wardley est valide");
        assert!(code.contains("anchor Besoin [0.95, 0.6]"));
        assert!(code.contains("component Tasse de thé [0.8, 0.4]"));
        assert!(code.contains("Besoin -> Tasse de thé"));
        assert!(code.contains("evolve Tasse de thé 0.7"));
    }

    #[test]
    fn rejects_wardley_component_out_of_bounds() {
        let model = WardleyMap {
            title: None,
            components: vec![WardleyComponent {
                id: "a".to_string(),
                label: "A".to_string(),
                visibility: 1.4,
                evolution: 0.5,
                anchor: false,
            }],
            links: Vec::new(),
            evolutions: Vec::new(),
        };
        assert!(wardley(&model).is_err());
    }

    #[test]
    fn renders_cynefin_domains_once() {
        let model = CynefinDiagram {
            title: None,
            items: vec![
                CynefinItem {
                    domain: crate::diagram::CynefinDomain::Complex,
                    label: "Explorer".to_string(),
                },
                CynefinItem {
                    domain: crate::diagram::CynefinDomain::Complex,
                    label: "Tester".to_string(),
                },
            ],
            transitions: vec![CynefinTransition {
                from: crate::diagram::CynefinDomain::Complex,
                to: crate::diagram::CynefinDomain::Clear,
                label: Some("Schéma identifié".to_string()),
            }],
        };
        let code = cynefin(&model).expect("le diagramme Cynefin est valide");
        assert_eq!(code.matches("\n  complex\n").count(), 1);
        assert!(code.contains("    \"Explorer\""));
        assert!(code.contains("  complex --> clear : \"Schéma identifié\""));
    }

    #[test]
    fn renders_zenuml_messages() {
        let model = ZenumlDiagram {
            title: Some("Démo".to_string()),
            participants: vec![ZenumlParticipant {
                id: "alice".to_string(),
                label: Some("Alice".to_string()),
            }],
            messages: vec![ZenumlMessage {
                from: "alice".to_string(),
                to: "alice".to_string(),
                text: "Commande".to_string(),
            }],
        };
        let code = zenuml(&model).expect("le diagramme ZenUML est valide");
        assert!(code.contains("zenuml"));
        assert!(code.contains("  alice as Alice"));
        assert!(code.contains("  alice->alice: Commande"));
    }

    #[test]
    fn rejects_invalid_json_document() {
        let model = TextDocument {
            source: "{ \"a\": }".to_string(),
        };
        assert!(json(&model).is_err());
    }

    #[test]
    fn renders_railroad_with_keyword() {
        let model = TextDocument {
            source: "digit = \"0\" | \"1\" ;".to_string(),
        };
        let code = railroad("railroad-ebnf-beta", &model).expect("la grammaire est valide");
        assert_eq!(code, "railroad-ebnf-beta\ndigit = \"0\" | \"1\" ;");
    }

    #[test]
    fn rejects_yaml_with_tab() {
        let document = TextDocument {
            source: "a:\n\tb: 1".to_string(),
        };
        assert!(yaml(&document).is_err());
    }

    #[test]
    fn rejects_empty_document() {
        let document = TextDocument {
            source: "   \n".to_string(),
        };
        assert!(json(&document).is_err());
    }

    #[test]
    fn keeps_text_labels_within_limit() {
        let model = ZenumlDiagram {
            title: None,
            participants: vec![ZenumlParticipant {
                id: "a".to_string(),
                label: None,
            }],
            messages: vec![ZenumlMessage {
                from: "a".to_string(),
                to: "a".to_string(),
                text: "x".repeat(crate::diagram::MAX_TEXT_CHARS + 1),
            }],
        };
        assert!(zenuml(&model).is_err());
    }
}
