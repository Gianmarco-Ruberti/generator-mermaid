//! Génération des diagrammes orientés : flowchart, états, classes, entités et
//! carte mentale.

use std::collections::{HashMap, HashSet};

use crate::diagram::{
    ClassDiagram, Direction, ErDiagram, FlowNode, Flowchart, MAX_EDGES, MAX_IDENTIFIER_CHARS,
    MAX_NODES, MindNode, Mindmap, NodeShape, StateDiagram, StateNodeKind,
};
use crate::error::AppError;
use crate::generator::{check_known, optional_trim, push_line, quoted};
use crate::validation::{check_count, check_identifier, check_label, check_raw_line};

/// Rend un node de flowchart avec sa forme Mermaid.
fn node_code(node: &FlowNode) -> String {
    let label = quoted(node.label.trim());
    let shape = match node.shape {
        NodeShape::Rectangle => format!("[{label}]"),
        NodeShape::Round => format!("({label})"),
        NodeShape::Stadium => format!("([{label}])"),
        NodeShape::Subroutine => format!("[[{label}]]"),
        NodeShape::Cylinder => format!("[({label})]"),
        NodeShape::Circle => format!("(({label}))"),
        NodeShape::Rhombus => format!("{{{label}}}"),
        NodeShape::Hexagon => format!("{{{{{label}}}}}"),
        NodeShape::Parallelogram => format!("[/{label}/]"),
        NodeShape::Trapezoid => format!("[/{label}\\]"),
        NodeShape::DoubleCircle => format!("((({label})))"),
    };
    format!("{}{shape}", node.id)
}

/// Génère un `flowchart`.
pub fn flowchart(model: &Flowchart) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "nœuds")?;
    check_count(model.edges.len(), MAX_EDGES, "liens")?;

    let mut known: HashSet<&str> = HashSet::new();
    for node in &model.nodes {
        check_identifier(&node.id, "nœud")?;
        check_label(&node.label, "nœud")?;
        if !known.insert(node.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant « {} » est utilisé par deux nœuds.",
                node.id
            )));
        }
    }

    let mut out = String::new();
    push_line(
        &mut out,
        format!("flowchart {}", model.direction.as_mermaid()),
    );
    for node in &model.nodes {
        push_line(&mut out, node_code(node));
    }
    for edge in &model.edges {
        check_known(&known, &edge.from, "Un lien")?;
        check_known(&known, &edge.to, "Un lien")?;
        let mut line = format!("{} {}", edge.from, edge.style.as_mermaid());
        if let Some(label) = optional_trim(&edge.label) {
            check_label(label, "lien")?;
            line.push('|');
            line.push_str(&quoted(label));
            line.push('|');
        }
        line.push(' ');
        line.push_str(&edge.to);
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère un `stateDiagram-v2`.
pub fn state(model: &StateDiagram) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "états")?;
    check_count(model.edges.len(), MAX_EDGES, "transitions")?;

    let mut kinds: HashMap<&str, StateNodeKind> = HashMap::new();
    for node in &model.nodes {
        check_identifier(&node.id, "état")?;
        if node.kind == StateNodeKind::Normal {
            let label = optional_trim(&node.label).unwrap_or(node.id.as_str());
            check_label(label, "état")?;
        }
        if kinds.insert(node.id.as_str(), node.kind).is_some() {
            return Err(AppError::invalid(format!(
                "L'identifiant d'état « {} » est utilisé deux fois.",
                node.id
            )));
        }
    }

    let mut out = String::new();
    push_line(&mut out, "stateDiagram-v2");
    if model.direction != Direction::TopDown {
        push_line(
            &mut out,
            format!("direction {}", model.direction.as_mermaid()),
        );
    }

    for node in &model.nodes {
        if node.kind != StateNodeKind::Normal {
            continue;
        }
        if let Some(label) = optional_trim(&node.label)
            && label != node.id
        {
            push_line(&mut out, format!("state {} as {}", quoted(label), node.id));
        }
    }

    let endpoint = |id: &str| match kinds.get(id) {
        Some(StateNodeKind::Start | StateNodeKind::End) => "[*]".to_string(),
        _ => id.to_string(),
    };

    for edge in &model.edges {
        check_known(
            &kinds.keys().copied().collect(),
            &edge.from,
            "Une transition",
        )?;
        check_known(&kinds.keys().copied().collect(), &edge.to, "Une transition")?;
        let mut line = format!("{} --> {}", endpoint(&edge.from), endpoint(&edge.to));
        if let Some(label) = optional_trim(&edge.label) {
            check_label(label, "transition")?;
            line.push_str(&format!(" : {label}"));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère un `classDiagram`.
pub fn class(model: &ClassDiagram) -> Result<String, AppError> {
    check_count(model.classes.len(), MAX_NODES, "classes")?;
    check_count(model.relations.len(), MAX_EDGES, "relations")?;

    let mut known: HashSet<&str> = HashSet::new();
    for class in &model.classes {
        check_identifier(&class.id, "classe")?;
        if !known.insert(class.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de classe « {} » est utilisé deux fois.",
                class.id
            )));
        }
        if class.members.len() > MAX_NODES {
            return Err(AppError::invalid(format!(
                "Une classe ne peut pas contenir plus de {MAX_NODES} membres."
            )));
        }
        for member in &class.members {
            check_raw_line(member, "membre de classe")?;
        }
    }

    let mut out = String::new();
    push_line(&mut out, "classDiagram");
    if model.direction != Direction::TopDown {
        push_line(
            &mut out,
            format!("direction {}", model.direction.as_mermaid()),
        );
    }

    for class in &model.classes {
        let label = optional_trim(&class.name);
        if label.is_some() {
            check_label(label.unwrap_or_default(), "classe")?;
        }
        if class.members.is_empty() && label.is_none() {
            push_line(&mut out, format!("class {}", class.id));
            continue;
        }
        let header = match label {
            Some(label) => format!("class {}[{}]", class.id, quoted(label)),
            None => format!("class {}", class.id),
        };
        if class.members.is_empty() {
            push_line(&mut out, header);
        } else {
            push_line(&mut out, format!("{header} {{"));
            for member in &class.members {
                push_line(&mut out, format!("  {}", member.trim()));
            }
            push_line(&mut out, "}");
        }
    }

    for edge in &model.relations {
        check_known(&known, &edge.from, "Une relation")?;
        check_known(&known, &edge.to, "Une relation")?;
        let mut line = edge.from.clone();
        if let Some(cardinality) = optional_trim(&edge.from_cardinality) {
            check_cardinality(cardinality)?;
            line.push_str(&format!(" {}", quoted(cardinality)));
        }
        line.push(' ');
        line.push_str(edge.kind.as_mermaid());
        line.push(' ');
        if let Some(cardinality) = optional_trim(&edge.to_cardinality) {
            check_cardinality(cardinality)?;
            line.push_str(&quoted(cardinality));
            line.push(' ');
        }
        line.push_str(&edge.to);
        if let Some(label) = optional_trim(&edge.label) {
            check_label(label, "relation")?;
            line.push_str(&format!(" : {label}"));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

fn check_cardinality(value: &str) -> Result<(), AppError> {
    if value.chars().count() > MAX_IDENTIFIER_CHARS {
        return Err(AppError::invalid("La cardinalité est trop longue."));
    }
    if value.contains(['"', '\n', '\r']) {
        return Err(AppError::invalid(
            "La cardinalité ne peut pas contenir de guillemet ni de retour à la ligne.",
        ));
    }
    Ok(())
}

/// Génère un diagramme entité-association.
pub fn er(model: &ErDiagram) -> Result<String, AppError> {
    check_count(model.entities.len(), MAX_NODES, "entités")?;
    check_count(model.relations.len(), MAX_EDGES, "relations")?;

    let mut known: HashSet<&str> = HashSet::new();
    for entity in &model.entities {
        check_identifier(&entity.id, "entité")?;
        if !known.insert(entity.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant d'entité « {} » est utilisé deux fois.",
                entity.id
            )));
        }
        for attribute in &entity.attributes {
            check_raw_line(attribute, "attribut")?;
        }
    }

    let mut out = String::new();
    push_line(&mut out, "erDiagram");

    for entity in &model.entities {
        if entity.attributes.is_empty() {
            continue;
        }
        push_line(&mut out, format!("  {} {{", entity.id));
        for attribute in &entity.attributes {
            push_line(&mut out, format!("    {}", attribute.trim()));
        }
        push_line(&mut out, "  }");
    }

    for relation in &model.relations {
        check_known(&known, &relation.from, "Une relation")?;
        check_known(&known, &relation.to, "Une relation")?;
        let link = if relation.identifying { "--" } else { ".." };
        let mut line = format!(
            "  {} {}{}{} {}",
            relation.from,
            relation.from_side.as_left(),
            link,
            relation.to_side.as_right(),
            relation.to
        );
        if let Some(label) = optional_trim(&relation.label) {
            check_label(label, "relation")?;
            line.push_str(&format!(" : {label}"));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère une `mindmap` à partir d'une arborescence parent/enfant.
pub fn mindmap(model: &Mindmap) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "nœuds")?;
    if model.nodes.is_empty() {
        return Err(AppError::invalid(
            "Une carte mentale doit contenir au moins une racine.",
        ));
    }

    let mut known: HashSet<&str> = HashSet::new();
    for node in &model.nodes {
        check_identifier(&node.id, "nœud")?;
        check_label(&node.label, "nœud")?;
        if !known.insert(node.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant « {} » est utilisé deux fois.",
                node.id
            )));
        }
    }

    let mut roots = Vec::new();
    let mut children: HashMap<&str, Vec<&MindNode>> = HashMap::new();
    for node in &model.nodes {
        match node.parent.as_deref().map(str::trim) {
            Some(parent) if !parent.is_empty() => {
                if !known.contains(parent) {
                    return Err(AppError::invalid(format!(
                        "Le nœud « {} » dépend d'un parent inconnu : « {parent} ».",
                        node.id
                    )));
                }
                children.entry(parent).or_default().push(node);
            }
            _ => roots.push(node),
        }
    }

    if roots.len() != 1 {
        return Err(AppError::invalid(format!(
            "Une carte mentale doit avoir exactement une racine, {} trouvée(s).",
            roots.len()
        )));
    }

    let root = roots.remove(0);
    let mut out = String::new();
    push_line(&mut out, "mindmap");
    push_line(
        &mut out,
        format!("  {}(({}))", root.id, quoted(root.label.trim())),
    );

    let mut visited: HashSet<&str> = HashSet::new();
    visited.insert(root.id.as_str());
    walk_children(root.id.as_str(), 1, &children, &mut out, &mut visited)?;

    if visited.len() != model.nodes.len() {
        return Err(AppError::invalid(
            "La carte mentale contient une boucle : un nœud descend de lui-même.",
        ));
    }

    Ok(out)
}

fn walk_children<'a>(
    parent: &str,
    depth: usize,
    children: &HashMap<&'a str, Vec<&'a MindNode>>,
    out: &mut String,
    visited: &mut HashSet<&'a str>,
) -> Result<(), AppError> {
    let Some(nodes) = children.get(parent) else {
        return Ok(());
    };
    for node in nodes {
        if !visited.insert(node.id.as_str()) {
            return Err(AppError::invalid(
                "La carte mentale contient une boucle : un nœud descend de lui-même.",
            ));
        }
        let indent = "  ".repeat(depth + 1);
        push_line(
            out,
            format!("{indent}{}[{}]", node.id, quoted(node.label.trim())),
        );
        walk_children(node.id.as_str(), depth + 1, children, out, visited)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagram::{ErCardinality, ErEntity, ErRelation, FlowEdge, StateEdge, StateNode};

    fn flow_node(id: &str, label: &str, shape: NodeShape) -> FlowNode {
        FlowNode {
            id: id.to_string(),
            label: label.to_string(),
            shape,
        }
    }

    #[test]
    fn renders_flowchart_with_shapes_and_labels() {
        let model = Flowchart {
            direction: Direction::LeftRight,
            nodes: vec![
                flow_node("a", "Début", NodeShape::Round),
                flow_node("b", "Décider", NodeShape::Rhombus),
            ],
            edges: vec![FlowEdge {
                from: "a".to_string(),
                to: "b".to_string(),
                label: Some("oui".to_string()),
                style: Default::default(),
            }],
        };
        let code = flowchart(&model).expect("le diagramme est valide");
        assert!(code.starts_with("flowchart LR"));
        assert!(code.contains("a(\"Début\")"));
        assert!(code.contains("b{\"Décider\"}"));
        assert!(code.contains("a -->|\"oui\"| b"));
    }

    #[test]
    fn rejects_edge_to_unknown_node() {
        let model = Flowchart {
            direction: Direction::TopDown,
            nodes: vec![flow_node("a", "A", NodeShape::Rectangle)],
            edges: vec![FlowEdge {
                from: "a".to_string(),
                to: "absent".to_string(),
                label: None,
                style: Default::default(),
            }],
        };
        assert!(flowchart(&model).is_err());
    }

    #[test]
    fn renders_state_start_and_end_markers() {
        let model = StateDiagram {
            direction: Direction::TopDown,
            nodes: vec![
                StateNode {
                    id: "debut".to_string(),
                    label: None,
                    kind: StateNodeKind::Start,
                },
                StateNode {
                    id: "repos".to_string(),
                    label: Some("Au repos".to_string()),
                    kind: StateNodeKind::Normal,
                },
            ],
            edges: vec![StateEdge {
                from: "debut".to_string(),
                to: "repos".to_string(),
                label: None,
            }],
        };
        let code = state(&model).expect("le diagramme est valide");
        assert!(code.contains("[*] --> repos"));
        assert!(code.contains("state \"Au repos\" as repos"));
    }

    #[test]
    fn renders_er_cardinality() {
        let model = ErDiagram {
            entities: vec![
                ErEntity {
                    id: "CLIENT".to_string(),
                    attributes: vec!["string email PK".to_string()],
                },
                ErEntity {
                    id: "COMMANDE".to_string(),
                    attributes: Vec::new(),
                },
            ],
            relations: vec![ErRelation {
                from: "CLIENT".to_string(),
                to: "COMMANDE".to_string(),
                from_side: ErCardinality::One,
                to_side: ErCardinality::ZeroOrMany,
                label: Some("passe".to_string()),
                identifying: true,
            }],
        };
        let code = er(&model).expect("le diagramme est valide");
        assert!(code.contains("CLIENT ||--o{ COMMANDE : passe"));
    }

    #[test]
    fn renders_mindmap_indentation() {
        let model = Mindmap {
            nodes: vec![
                MindNode {
                    id: "racine".to_string(),
                    label: "Projet".to_string(),
                    parent: None,
                },
                MindNode {
                    id: "enfant".to_string(),
                    label: "Tâches".to_string(),
                    parent: Some("racine".to_string()),
                },
            ],
        };
        let code = mindmap(&model).expect("le diagramme est valide");
        assert!(code.contains("  racine((\"Projet\"))"));
        assert!(code.contains("    enfant[\"Tâches\"]"));
    }

    #[test]
    fn rejects_mindmap_without_single_root() {
        let model = Mindmap {
            nodes: vec![
                MindNode {
                    id: "a".to_string(),
                    label: "A".to_string(),
                    parent: None,
                },
                MindNode {
                    id: "b".to_string(),
                    label: "B".to_string(),
                    parent: None,
                },
            ],
        };
        assert!(mindmap(&model).is_err());
    }
}
