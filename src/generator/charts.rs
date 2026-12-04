//! Génération des diagrammes de données : séquence, gantt, camembert, parcours,
//! frise, gitGraph, quadrant, xychart, sankey, paquet, kanban, blocs,
//! exigences et C4.

use std::collections::HashSet;

use crate::diagram::{
    BlockDiagram, C4Diagram, CommitStyle, GanttChart, GitGraphDiagram, GitItem, JourneyDiagram,
    KanbanBoard, MAX_EDGES, MAX_NODES, MAX_RECORDS, MessageStyle, PacketDiagram, ParticipantKind,
    PieChart, QuadrantChart, RequirementDiagram, SankeyDiagram, SequenceDiagram, SequenceItem,
    TimelineDiagram, XychartDiagram,
};
use crate::error::AppError;
use crate::generator::{
    check_known, check_no_comma, check_single_line, number, optional_trim, push_line, quoted,
};
use crate::validation::{
    check_count, check_identifier, check_label, check_plain_label, check_raw_line,
};

/// Génère un `sequenceDiagram`.
pub fn sequence(model: &SequenceDiagram) -> Result<String, AppError> {
    check_count(model.participants.len(), MAX_NODES, "participants")?;
    check_count(model.items.len(), MAX_EDGES, "messages")?;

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

    let mut out = String::new();
    push_line(&mut out, "sequenceDiagram");
    if model.autonumber {
        push_line(&mut out, "  autonumber");
    }
    for participant in &model.participants {
        let kind = match participant.kind {
            ParticipantKind::Participant => "participant",
            ParticipantKind::Actor => "actor",
        };
        match optional_trim(&participant.label) {
            Some(label) => push_line(&mut out, format!("  {kind} {} as {label}", participant.id)),
            None => push_line(&mut out, format!("  {kind} {}", participant.id)),
        }
    }

    for item in &model.items {
        match item {
            SequenceItem::Message {
                from,
                to,
                text,
                style,
            } => {
                check_identifier(from, "expéditeur")?;
                check_identifier(to, "destinataire")?;
                check_known(&known, from, "Un message")?;
                check_known(&known, to, "Un message")?;
                let text = text.trim();
                check_message_text(text, "message")?;
                let arrow = MessageStyle::as_mermaid(*style);
                push_line(&mut out, format!("  {from}{arrow}{to}: {text}"));
            }
            SequenceItem::Note {
                over,
                text,
                placement,
            } => {
                if over.is_empty() {
                    return Err(AppError::invalid(
                        "Une note doit viser au moins un participant.",
                    ));
                }
                if over.len() > 2 {
                    return Err(AppError::invalid(
                        "Une note ne peut viser que deux participants au maximum.",
                    ));
                }
                for target in over {
                    check_identifier(target, "note")?;
                    check_known(&known, target, "Une note")?;
                }
                let text = text.trim();
                check_message_text(text, "note")?;
                push_line(
                    &mut out,
                    format!(
                        "  Note {} {}: {text}",
                        placement.as_mermaid(),
                        over.join(",")
                    ),
                );
            }
        }
    }

    Ok(out)
}

fn check_message_text(text: &str, what: &str) -> Result<(), AppError> {
    if text.chars().count() > crate::diagram::MAX_TEXT_CHARS {
        return Err(AppError::invalid(format!(
            "Un {what} dépasse {} caractères.",
            crate::diagram::MAX_TEXT_CHARS
        )));
    }
    if text.contains(['\n', '\r']) {
        return Err(AppError::invalid(format!(
            "Un {what} doit tenir sur une seule ligne."
        )));
    }
    Ok(())
}

/// Génère un `gantt`.
pub fn gantt(model: &GanttChart) -> Result<String, AppError> {
    check_count(model.tasks.len(), MAX_RECORDS, "tâches")?;

    let mut out = String::new();
    push_line(&mut out, "gantt");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }
    let date_format = optional_trim(&model.date_format).unwrap_or("YYYY-MM-DD");
    check_single_line(date_format, "format de date")?;
    push_line(&mut out, format!("  dateFormat {date_format}"));

    let mut current_section: Option<String> = None;
    for task in &model.tasks {
        let section = task.section.trim();
        if !section.is_empty() && current_section.as_deref() != Some(section) {
            check_single_line(section, "section")?;
            push_line(&mut out, format!("  section {section}"));
            current_section = Some(section.to_string());
        }

        check_single_line(&task.name, "nom de tâche")?;
        let name = task.name.trim();
        let mut parts: Vec<String> = Vec::new();
        if task.milestone {
            parts.push("milestone".to_string());
        }
        if let Some(id) = optional_trim(&task.id) {
            check_identifier(id, "tâche")?;
            parts.push(id.to_string());
        }
        if let Some(start) = optional_trim(&task.start) {
            check_no_comma(start, "date de début")?;
            parts.push(start.to_string());
        }
        if let Some(duration) = optional_trim(&task.duration) {
            check_no_comma(duration, "durée")?;
            parts.push(duration.to_string());
        }
        if parts.is_empty() {
            return Err(AppError::invalid(format!(
                "La tâche « {name} » doit avoir une date de début ou une durée."
            )));
        }
        push_line(&mut out, format!("  {name} :{}", parts.join(", ")));
    }

    Ok(out)
}

/// Génère un `pie`.
pub fn pie(model: &PieChart) -> Result<String, AppError> {
    check_count(model.slices.len(), MAX_RECORDS, "parts")?;
    if model.slices.is_empty() {
        return Err(AppError::invalid(
            "Un camembert doit contenir au moins une part.",
        ));
    }

    let mut header = String::from("pie");
    if model.show_data {
        header.push_str(" showData");
    }
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        header.push_str(&format!(" title {title}"));
    }

    let mut out = String::new();
    push_line(&mut out, header);
    for slice in &model.slices {
        check_single_line(&slice.label, "part")?;
        if !slice.value.is_finite() || slice.value < 0.0 {
            return Err(AppError::invalid(format!(
                "La value de la part « {} » doit être un nombre positif.",
                slice.label.trim()
            )));
        }
        push_line(
            &mut out,
            format!("  {}: {}", quoted(slice.label.trim()), number(slice.value)),
        );
    }

    Ok(out)
}

/// Génère un `journey`.
pub fn journey(model: &JourneyDiagram) -> Result<String, AppError> {
    check_count(model.steps.len(), MAX_RECORDS, "étapes")?;

    let mut out = String::new();
    push_line(&mut out, "journey");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }

    let mut current_section: Option<String> = None;
    for step in &model.steps {
        let section = step.section.trim();
        if !section.is_empty() && current_section.as_deref() != Some(section) {
            check_single_line(section, "section")?;
            push_line(&mut out, format!("  section {section}"));
            current_section = Some(section.to_string());
        }
        check_single_line(&step.name, "étape")?;
        if !(0..=5).contains(&step.score) {
            return Err(AppError::invalid(format!(
                "La note de l'étape « {} » doit être comprise entre 0 et 5.",
                step.name.trim()
            )));
        }
        let actors = step
            .actors
            .iter()
            .map(|actor| actor.trim())
            .filter(|actor| !actor.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        push_line(
            &mut out,
            format!("    {}: {}: {actors}", step.name.trim(), step.score),
        );
    }

    Ok(out)
}

/// Génère une `timeline`.
pub fn timeline(model: &TimelineDiagram) -> Result<String, AppError> {
    check_count(model.entries.len(), MAX_RECORDS, "événements")?;

    let mut out = String::new();
    push_line(&mut out, "timeline");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }

    // Mermaid regroupe les événements d'une même période sur une seule ligne :
    // les entrées consécutives de même période sont donc fusionnées.
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for entry in &model.entries {
        check_single_line(&entry.period, "période")?;
        check_single_line(&entry.event, "événement")?;
        let period = entry.period.trim();
        let event = entry.event.trim();
        match groups.last_mut() {
            Some((current, events)) if *current == period => events.push(event),
            _ => groups.push((period, vec![event])),
        }
    }

    for (period, events) in groups {
        push_line(&mut out, format!("  {period} : {}", events.join(" : ")));
    }

    Ok(out)
}

fn commit_attributes(
    id: Option<&str>,
    message: Option<&str>,
    tag: Option<&str>,
    style: CommitStyle,
) -> Result<String, AppError> {
    let mut attributes = String::new();
    if let Some(id) = id {
        check_single_line(id, "identifiant de commit")?;
        attributes.push_str(&format!(" id: {}", quoted(id)));
    }
    if let Some(message) = message {
        check_single_line(message, "message de commit")?;
        attributes.push_str(&format!(" msg: {}", quoted(message)));
    }
    if let Some(tag) = tag {
        check_single_line(tag, "étiquette")?;
        attributes.push_str(&format!(" tag: {}", quoted(tag)));
    }
    if let Some(kind) = style.as_mermaid_type() {
        attributes.push_str(&format!(" type: {kind}"));
    }
    Ok(attributes)
}

/// Génère un `gitGraph`.
pub fn git_graph(model: &GitGraphDiagram) -> Result<String, AppError> {
    check_count(model.items.len(), MAX_RECORDS, "opérations")?;

    let mut out = String::new();
    push_line(&mut out, "gitGraph");
    for item in &model.items {
        match item {
            GitItem::Commit {
                id,
                message,
                tag,
                style,
            } => {
                let attributes = commit_attributes(
                    optional_trim(id),
                    optional_trim(message),
                    optional_trim(tag),
                    *style,
                )?;
                push_line(&mut out, format!("  commit{attributes}"));
            }
            GitItem::Branch { name } => {
                check_identifier(name, "branche")?;
                push_line(&mut out, format!("  branch {name}"));
            }
            GitItem::Checkout { name } => {
                check_identifier(name, "branche")?;
                push_line(&mut out, format!("  checkout {name}"));
            }
            GitItem::Merge {
                branch,
                id,
                tag,
                style,
            } => {
                check_identifier(branch, "branche")?;
                let attributes =
                    commit_attributes(optional_trim(id), None, optional_trim(tag), *style)?;
                push_line(&mut out, format!("  merge {branch}{attributes}"));
            }
        }
    }

    Ok(out)
}

/// Génère un `quadrantChart`.
pub fn quadrant(model: &QuadrantChart) -> Result<String, AppError> {
    if model.points.len() > MAX_RECORDS {
        return Err(AppError::invalid(format!(
            "Trop de points : {MAX_RECORDS} au maximum."
        )));
    }
    if model.quadrants.len() > 4 {
        return Err(AppError::invalid(
            "Un quadrant chart ne comporte que quatre quadrants.",
        ));
    }

    let mut out = String::new();
    push_line(&mut out, "quadrantChart");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }
    check_single_line(&model.x_axis.low, "axe x")?;
    check_single_line(&model.x_axis.high, "axe x")?;
    check_single_line(&model.y_axis.low, "axe y")?;
    check_single_line(&model.y_axis.high, "axe y")?;
    push_line(
        &mut out,
        format!(
            "  x-axis {} --> {}",
            model.x_axis.low.trim(),
            model.x_axis.high.trim()
        ),
    );
    push_line(
        &mut out,
        format!(
            "  y-axis {} --> {}",
            model.y_axis.low.trim(),
            model.y_axis.high.trim()
        ),
    );
    for (index, label) in model.quadrants.iter().enumerate() {
        check_plain_label(label, "quadrant")?;
        push_line(
            &mut out,
            format!("  quadrant-{} {}", index + 1, label.trim()),
        );
    }
    for point in &model.points {
        check_plain_label(&point.label, "point")?;
        if !(0.0..=1.0).contains(&point.x) || !(0.0..=1.0).contains(&point.y) {
            return Err(AppError::invalid(format!(
                "Le point « {} » doit avoir des coordonnées entre 0 et 1.",
                point.label.trim()
            )));
        }
        push_line(
            &mut out,
            format!(
                "  {}: [{}, {}]",
                point.label.trim(),
                number(point.x),
                number(point.y)
            ),
        );
    }

    Ok(out)
}

/// Génère un `xychart-beta`.
pub fn xychart(model: &XychartDiagram) -> Result<String, AppError> {
    check_count(model.series.len(), MAX_RECORDS, "séries")?;
    check_count(model.x_axis.len(), MAX_RECORDS, "valeurs d'axe x")?;

    let mut out = String::new();
    push_line(&mut out, "xychart-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {}", quoted(title)));
    }
    if !model.x_axis.is_empty() {
        let labels = model
            .x_axis
            .iter()
            .map(|label| label.trim().to_string())
            .collect::<Vec<_>>();
        for label in &labels {
            check_single_line(label, "valeur d'axe x")?;
        }
        push_line(&mut out, format!("  x-axis [{}]", labels.join(", ")));
    }
    if let Some(axis) = &model.y_axis {
        check_single_line(&axis.label, "axe y")?;
        if !axis.min.is_finite() || !axis.max.is_finite() || axis.min >= axis.max {
            return Err(AppError::invalid(
                "Les bornes de l'axe y sont invalides : le minimum doit être inférieur au maximum.",
            ));
        }
        if axis.label.trim().is_empty() {
            push_line(
                &mut out,
                format!("  y-axis {} --> {}", number(axis.min), number(axis.max)),
            );
        } else {
            push_line(
                &mut out,
                format!(
                    "  y-axis {} {} --> {}",
                    quoted(axis.label.trim()),
                    number(axis.min),
                    number(axis.max)
                ),
            );
        }
    }

    for series in &model.series {
        if serde_json::to_string(&series.values).is_err() {
            return Err(AppError::invalid("Les valeurs d'une série sont invalides."));
        }
        if !model.x_axis.is_empty() && series.values.len() != model.x_axis.len() {
            return Err(AppError::invalid(
                "Chaque série doit contenir autant de valeurs que l'axe x.",
            ));
        }
        if series.values.iter().any(|value| !value.is_finite()) {
            return Err(AppError::invalid(
                "Les valeurs d'une série doivent être des nombres finis.",
            ));
        }
        let values = series
            .values
            .iter()
            .map(|value| number(*value))
            .collect::<Vec<_>>()
            .join(", ");
        let kind = series.kind.as_mermaid();
        match optional_trim(&series.name) {
            Some(name) => {
                check_single_line(name, "nom de série")?;
                push_line(&mut out, format!("  {kind} {} [{values}]", quoted(name)));
            }
            None => push_line(&mut out, format!("  {kind} [{values}]")),
        }
    }

    Ok(out)
}

/// Génère un `sankey-beta`.
pub fn sankey(model: &SankeyDiagram) -> Result<String, AppError> {
    check_count(model.links.len(), MAX_EDGES, "liens")?;
    if model.links.is_empty() {
        return Err(AppError::invalid(
            "Un diagramme de Sankey doit contenir au moins un lien.",
        ));
    }

    let mut out = String::new();
    push_line(&mut out, "sankey-beta");
    for link in &model.links {
        check_no_comma(link.source.trim(), "source")?;
        check_no_comma(link.target.trim(), "cible")?;
        if !link.value.is_finite() || link.value <= 0.0 {
            return Err(AppError::invalid(
                "Chaque lien de Sankey doit avoir une valeur strictement positive.",
            ));
        }
        push_line(
            &mut out,
            format!(
                "{},{},{}",
                link.source.trim(),
                link.target.trim(),
                number(link.value)
            ),
        );
    }

    Ok(out)
}

/// Génère un `packet-beta`.
pub fn packet(model: &PacketDiagram) -> Result<String, AppError> {
    check_count(model.fields.len(), MAX_RECORDS, "champs")?;

    let mut out = String::new();
    push_line(&mut out, "packet-beta");
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }
    for field in &model.fields {
        check_single_line(&field.label, "champ")?;
        if field.end < field.start {
            return Err(AppError::invalid(format!(
                "Le champ « {} » se termine avant de commencer.",
                field.label.trim()
            )));
        }
        push_line(
            &mut out,
            format!(
                "  {}-{}: {}",
                field.start,
                field.end,
                quoted(field.label.trim())
            ),
        );
    }

    Ok(out)
}

/// Génère un `kanban`.
pub fn kanban(model: &KanbanBoard) -> Result<String, AppError> {
    check_count(model.tasks.len(), MAX_RECORDS, "cartes")?;

    let mut out = String::new();
    push_line(&mut out, "kanban");
    let mut current_column: Option<String> = None;
    for (index, task) in model.tasks.iter().enumerate() {
        let column = task.column.trim();
        if !column.is_empty() && current_column.as_deref() != Some(column) {
            check_single_line(column, "colonne")?;
            push_line(&mut out, format!("  {column}"));
            current_column = Some(column.to_string());
        }
        check_plain_label(&task.label, "carte")?;
        // Mermaid attend un identifiant devant la carte : un identifiant de
        // position évite d'en imposer un à l'utilisateur.
        let id = match optional_trim(&task.id) {
            Some(id) => {
                check_identifier(id, "carte")?;
                id.to_string()
            }
            None => format!("k{}", index + 1),
        };
        let mut line = format!("    {id}[{}]", task.label.trim());
        if let Some(assigned) = optional_trim(&task.assigned) {
            check_single_line(assigned, "assignation")?;
            let safe = assigned.replace(['\'', '\n'], " ");
            line.push_str(&format!("@{{ assigned: '{safe}' }}"));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Génère un `block-beta`.
pub fn block(model: &BlockDiagram) -> Result<String, AppError> {
    check_count(model.nodes.len(), MAX_NODES, "blocs")?;
    check_count(model.edges.len(), MAX_EDGES, "liens")?;

    let columns = if model.columns == 0 { 3 } else { model.columns };
    if columns > 12 {
        return Err(AppError::invalid(
            "Un diagramme de blocs accepte 12 colonnes au maximum.",
        ));
    }

    let mut known: HashSet<&str> = HashSet::new();
    for node in &model.nodes {
        check_identifier(&node.id, "bloc")?;
        check_label(&node.label, "bloc")?;
        if !known.insert(node.id.as_str()) {
            return Err(AppError::invalid(format!(
                "L'identifiant de bloc « {} » est utilisé deux fois.",
                node.id
            )));
        }
    }

    let mut out = String::new();
    push_line(&mut out, "block-beta");
    push_line(&mut out, format!("  columns {columns}"));
    for node in &model.nodes {
        let width = node.width.clamp(1, columns);
        let span = if width > 1 {
            format!(":{width}")
        } else {
            String::new()
        };
        push_line(
            &mut out,
            format!("  {}{span}[{}]", node.id, quoted(node.label.trim())),
        );
    }
    for edge in &model.edges {
        check_known(&known, &edge.from, "Un lien")?;
        check_known(&known, &edge.to, "Un lien")?;
        match optional_trim(&edge.label) {
            Some(label) => {
                check_single_line(label, "libellé de lien")?;
                // Forme documentée pour un lien étiqueté dans block-beta.
                push_line(
                    &mut out,
                    format!("  {}-- {} -->{}", edge.from, quoted(label), edge.to),
                );
            }
            None => push_line(&mut out, format!("  {} --> {}", edge.from, edge.to)),
        }
    }

    Ok(out)
}

/// Génère un `requirementDiagram`.
pub fn requirement(model: &RequirementDiagram) -> Result<String, AppError> {
    check_count(model.requirements.len(), MAX_NODES, "exigences")?;
    check_count(model.elements.len(), MAX_NODES, "éléments")?;
    check_count(model.relations.len(), MAX_EDGES, "relations")?;

    let mut known: HashSet<&str> = HashSet::new();
    for item in &model.requirements {
        check_identifier(&item.name, "exigence")?;
        if !known.insert(item.name.as_str()) {
            return Err(AppError::invalid(format!(
                "Le nom d'exigence « {} » est utilisé deux fois.",
                item.name
            )));
        }
        check_raw_line(&item.id, "identifiant d'exigence")?;
        check_raw_line(&item.text, "description d'exigence")?;
    }
    for element in &model.elements {
        check_identifier(&element.name, "élément")?;
        if !known.insert(element.name.as_str()) {
            return Err(AppError::invalid(format!(
                "Le nom d'élément « {} » est utilisé deux fois.",
                element.name
            )));
        }
    }

    let mut out = String::new();
    push_line(&mut out, "requirementDiagram");
    for item in &model.requirements {
        push_line(&mut out, format!("  requirement {} {{", item.name));
        push_line(&mut out, format!("    id: {}", item.id.trim()));
        push_line(&mut out, format!("    text: {}", item.text.trim()));
        push_line(&mut out, format!("    risk: {}", item.risk.as_mermaid()));
        push_line(
            &mut out,
            format!("    verifymethod: {}", item.verify.as_mermaid()),
        );
        push_line(&mut out, "  }");
    }
    for element in &model.elements {
        push_line(&mut out, format!("  element {} {{", element.name));
        push_line(&mut out, format!("    type: {}", element.kind.as_mermaid()));
        push_line(&mut out, "  }");
    }
    for relation in &model.relations {
        check_known(&known, &relation.from, "Une relation")?;
        check_known(&known, &relation.to, "Une relation")?;
        push_line(
            &mut out,
            format!(
                "  {} - {} -> {}",
                relation.from,
                relation.kind.as_mermaid(),
                relation.to
            ),
        );
    }

    Ok(out)
}

/// Génère un diagramme C4.
pub fn c4(model: &C4Diagram) -> Result<String, AppError> {
    check_count(model.elements.len(), MAX_NODES, "éléments")?;
    check_count(model.relations.len(), MAX_EDGES, "relations")?;

    let mut known: HashSet<&str> = HashSet::new();
    for element in &model.elements {
        check_identifier(&element.alias, "élément C4")?;
        if !known.insert(element.alias.as_str()) {
            return Err(AppError::invalid(format!(
                "L'alias C4 « {} » est utilisé deux fois.",
                element.alias
            )));
        }
        check_single_line(&element.label, "libellé d'élément")?;
    }

    let mut out = String::new();
    push_line(&mut out, model.variant.as_mermaid());
    if let Some(title) = optional_trim(&model.title) {
        check_single_line(title, "titre")?;
        push_line(&mut out, format!("  title {title}"));
    }

    for element in &model.elements {
        let kind = element.kind.as_mermaid();
        let label = quoted(element.label.trim());
        let description = optional_trim(&element.description);
        if let Some(description) = description {
            check_single_line(description, "description d'élément")?;
        }
        if element.kind.has_technology() {
            let technology = optional_trim(&element.technology).unwrap_or_default();
            check_single_line_compat(technology)?;
            let description = description.unwrap_or_default();
            push_line(
                &mut out,
                format!(
                    "  {kind}({}, {label}, {}, {})",
                    element.alias,
                    quoted(technology),
                    quoted(description)
                ),
            );
        } else {
            match description {
                Some(description) => push_line(
                    &mut out,
                    format!(
                        "  {kind}({}, {label}, {})",
                        element.alias,
                        quoted(description)
                    ),
                ),
                None => push_line(&mut out, format!("  {kind}({}, {label})", element.alias)),
            }
        }
    }

    for relation in &model.relations {
        check_known(&known, &relation.from, "Une relation")?;
        check_known(&known, &relation.to, "Une relation")?;
        check_single_line(&relation.label, "libellé de relation")?;
        let mut line = format!(
            "  Rel({}, {}, {})",
            relation.from,
            relation.to,
            quoted(relation.label.trim())
        );
        if let Some(technology) = optional_trim(&relation.technology) {
            check_single_line(technology, "technologie")?;
            line.truncate(line.len() - 1);
            line.push_str(&format!(", {})", quoted(technology)));
        }
        push_line(&mut out, line);
    }

    Ok(out)
}

/// Une technologie peut être vide : elle reste alors une chaîne vide.
fn check_single_line_compat(value: &str) -> Result<(), AppError> {
    if value.is_empty() {
        return Ok(());
    }
    check_single_line(value, "technologie")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagram::{
        AxisLabels, GanttTask, JourneyStep, KanbanTask, PieSlice, SequenceParticipant,
        TimelineEntry, XychartSeries,
    };

    #[test]
    fn renders_sequence_with_note_and_actor() {
        let model = SequenceDiagram {
            autonumber: true,
            participants: vec![
                SequenceParticipant {
                    id: "client".to_string(),
                    label: Some("Client".to_string()),
                    kind: ParticipantKind::Actor,
                },
                SequenceParticipant {
                    id: "api".to_string(),
                    label: None,
                    kind: ParticipantKind::Participant,
                },
            ],
            items: vec![
                SequenceItem::Message {
                    from: "client".to_string(),
                    to: "api".to_string(),
                    text: "Commander".to_string(),
                    style: MessageStyle::SolidArrow,
                },
                SequenceItem::Note {
                    over: vec!["api".to_string()],
                    text: "Vérifier le stock".to_string(),
                    placement: Default::default(),
                },
            ],
        };
        let code = sequence(&model).expect("le diagramme est valide");
        assert!(code.contains("  autonumber"));
        assert!(code.contains("  actor client as Client"));
        assert!(code.contains("  client->>api: Commander"));
        assert!(code.contains("  Note over api: Vérifier le stock"));
    }

    #[test]
    fn rejects_message_to_unknown_participant() {
        let model = SequenceDiagram {
            autonumber: false,
            participants: vec![SequenceParticipant {
                id: "a".to_string(),
                label: None,
                kind: Default::default(),
            }],
            items: vec![SequenceItem::Message {
                from: "a".to_string(),
                to: "b".to_string(),
                text: "test".to_string(),
                style: Default::default(),
            }],
        };
        assert!(sequence(&model).is_err());
    }

    #[test]
    fn renders_pie_without_decimal_for_integers() {
        let model = PieChart {
            title: Some("Répartition".to_string()),
            show_data: true,
            slices: vec![
                PieSlice {
                    label: "Chiens".to_string(),
                    value: 386.0,
                },
                PieSlice {
                    label: "Chats".to_string(),
                    value: 85.5,
                },
            ],
        };
        let code = pie(&model).expect("le diagramme est valide");
        assert!(code.contains("pie showData title Répartition"));
        assert!(code.contains("  \"Chiens\": 386"));
        assert!(code.contains("  \"Chats\": 85.5"));
    }

    #[test]
    fn renders_gantt_with_sections_grouped() {
        let model = GanttChart {
            title: None,
            date_format: None,
            tasks: vec![
                GanttTask {
                    section: "Conception".to_string(),
                    name: "Étude".to_string(),
                    id: Some("etude".to_string()),
                    start: Some("2024-01-01".to_string()),
                    duration: Some("10d".to_string()),
                    milestone: false,
                },
                GanttTask {
                    section: "Conception".to_string(),
                    name: "Validation".to_string(),
                    id: None,
                    start: Some("after etude".to_string()),
                    duration: Some("2d".to_string()),
                    milestone: false,
                },
                GanttTask {
                    section: "Livraison".to_string(),
                    name: "Mise en ligne".to_string(),
                    id: Some("live".to_string()),
                    start: Some("2024-02-01".to_string()),
                    duration: None,
                    milestone: true,
                },
            ],
        };
        let code = gantt(&model).expect("le diagramme est valide");
        assert_eq!(code.matches("section").count(), 2);
        assert!(code.contains("  Étude :etude, 2024-01-01, 10d"));
        assert!(code.contains("  Mise en ligne :milestone, live, 2024-02-01"));
    }

    #[test]
    fn rejects_gantt_task_without_timing() {
        let model = GanttChart {
            title: None,
            date_format: None,
            tasks: vec![GanttTask {
                section: String::new(),
                name: "Orpheline".to_string(),
                id: None,
                start: None,
                duration: None,
                milestone: false,
            }],
        };
        assert!(gantt(&model).is_err());
    }

    #[test]
    fn renders_timeline_grouping_same_period() {
        let model = TimelineDiagram {
            title: Some("Réseaux".to_string()),
            entries: vec![
                TimelineEntry {
                    period: "2002".to_string(),
                    event: "LinkedIn".to_string(),
                },
                TimelineEntry {
                    period: "2004".to_string(),
                    event: "Facebook".to_string(),
                },
                TimelineEntry {
                    period: "2004".to_string(),
                    event: "Flickr".to_string(),
                },
            ],
        };
        let code = timeline(&model).expect("le diagramme est valide");
        assert!(code.contains("  2004 : Facebook : Flickr"));
    }

    #[test]
    fn renders_quadrant_points() {
        let model = QuadrantChart {
            title: None,
            x_axis: AxisLabels {
                low: "Faible".to_string(),
                high: "Élevé".to_string(),
            },
            y_axis: AxisLabels {
                low: "Faible".to_string(),
                high: "Élevé".to_string(),
            },
            quadrants: vec!["Étendre".to_string()],
            points: vec![crate::diagram::QuadrantPoint {
                label: "Campagne".to_string(),
                x: 0.3,
                y: 0.6,
            }],
        };
        let code = quadrant(&model).expect("le diagramme est valide");
        assert!(code.contains("  Campagne: [0.3, 0.6]"));
        assert!(code.contains("  quadrant-1 Étendre"));
    }

    #[test]
    fn rejects_quadrant_point_out_of_bounds() {
        let model = QuadrantChart {
            title: None,
            x_axis: AxisLabels {
                low: "a".to_string(),
                high: "b".to_string(),
            },
            y_axis: AxisLabels {
                low: "a".to_string(),
                high: "b".to_string(),
            },
            quadrants: Vec::new(),
            points: vec![crate::diagram::QuadrantPoint {
                label: "Hors cadre".to_string(),
                x: 1.4,
                y: 0.6,
            }],
        };
        assert!(quadrant(&model).is_err());
    }

    #[test]
    fn rejects_xychart_series_length_mismatch() {
        let model = XychartDiagram {
            title: None,
            x_axis: vec!["jan".to_string(), "fev".to_string()],
            y_axis: None,
            series: vec![XychartSeries {
                name: None,
                kind: Default::default(),
                values: vec![1.0],
            }],
        };
        assert!(xychart(&model).is_err());
    }

    #[test]
    fn renders_kanban_with_position_identifier() {
        let model = KanbanBoard {
            tasks: vec![KanbanTask {
                column: "À faire".to_string(),
                id: None,
                label: "Écrire".to_string(),
                assigned: Some("Alex".to_string()),
            }],
        };
        let code = kanban(&model).expect("le diagramme est valide");
        assert!(code.contains("    k1[Écrire]@{ assigned: 'Alex' }"));
    }

    #[test]
    fn renders_journey_steps() {
        let model = JourneyDiagram {
            title: None,
            steps: vec![JourneyStep {
                section: "Achat".to_string(),
                name: "Payer".to_string(),
                score: 4,
                actors: vec!["Client".to_string()],
            }],
        };
        let code = journey(&model).expect("le diagramme est valide");
        assert!(code.contains("    Payer: 4: Client"));
    }
}
