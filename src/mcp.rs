//! Serveur MCP, en JSON-RPC 2.0 sur HTTP.
//!
//! Il expose le même modèle et la même validation que `POST /api/code` : deux
//! outils suffisent, `generate_mermaid` pour produire le code et
//! `list_diagram_types` pour découvrir les types acceptés. Aucune session,
//! aucun état : chaque requête est autonome, un assistant peut donc appeler le
//! serveur sans négociation préalable.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::diagram::Diagram;
use crate::error::AppError;
use crate::generator;

/// Version du protocole MCP annoncée par le serveur.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// Erreur de parsing JSON-RPC.
const PARSE_ERROR: i64 = -32700;
/// Méthode JSON-RPC inconnue.
const METHOD_NOT_FOUND: i64 = -32601;
/// Paramètres d'appel invalides.
const INVALID_PARAMS: i64 = -32602;

/// Types de diagrammes acceptés, dans l'ordre des formulaires de l'éditeur.
///
/// La liste est recopiée ici pour que l'outil de découverte soit lisible sans
/// charger le JavaScript : elle doit rester alignée sur `static/js/types.js`.
const DIAGRAM_TYPES: &[(&str, &str)] = &[
    ("flowchart", "Organigramme"),
    ("state", "Diagramme d'états"),
    ("class", "Diagramme de classes"),
    ("er", "Entité-association"),
    ("mindmap", "Carte mentale"),
    ("sequence", "Diagramme de séquence"),
    ("gantt", "Gantt"),
    ("pie", "Camembert"),
    ("journey", "Parcours utilisateur"),
    ("timeline", "Frise chronologique"),
    ("gitgraph", "GitGraph"),
    ("quadrant", "Quadrant"),
    ("xychart", "Graphique XY"),
    ("sankey", "Sankey"),
    ("packet", "Paquet réseau"),
    ("kanban", "Kanban"),
    ("block", "Diagramme de blocs"),
    ("requirement", "Exigences"),
    ("c4", "C4"),
    ("radar", "Radar"),
    ("treemap", "Treemap"),
    ("architecture", "Architecture"),
    ("ishikawa", "Ishikawa"),
    ("usecase", "Cas d'utilisation"),
    ("eventmodeling", "Event Modeling"),
    ("venn", "Venn"),
    ("treeview", "Arborescence"),
    ("wardley", "Wardley"),
    ("cynefin", "Cynefin"),
    ("zenuml", "ZenUML"),
    ("railroad", "Railroad (IR)"),
    ("railroad_ebnf", "Railroad EBNF"),
    ("railroad_abnf", "Railroad ABNF"),
    ("railroad_peg", "Railroad PEG"),
    ("json", "JSON"),
    ("yaml", "YAML"),
];

/// Requête JSON-RPC reçue.
#[derive(Debug, Deserialize)]
struct Request {
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

/// Réponse à renvoyer au client.
pub enum Reply {
    /// Réponse JSON-RPC.
    Json(Value),
    /// Notification : aucun corps, le client n'attend pas de réponse.
    Accepted,
}

/// Traite une requête MCP.
pub fn handle(body: &[u8]) -> Reply {
    let request: Request = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            tracing::debug!(%error, "requête MCP illisible");
            return Reply::Json(failure(
                Value::Null,
                PARSE_ERROR,
                "Requête JSON-RPC illisible.",
            ));
        }
    };

    if request.method.starts_with("notifications/") {
        return Reply::Accepted;
    }

    let outcome = match request.method.as_str() {
        "initialize" => Ok(initialize()),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => call_tool(&request.params),
        other => Err((METHOD_NOT_FOUND, format!("Méthode inconnue : « {other} »."))),
    };

    Reply::Json(match outcome {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": request.id, "result": result }),
        Err((code, message)) => failure(request.id.unwrap_or(Value::Null), code, message),
    })
}

fn failure(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message.into() }
    })
}

/// Réponse à `initialize` : version du protocole, capacités et identité.
fn initialize() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": {
            "name": "generator-mermaid",
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": "Génère du code Mermaid à partir d'un modèle JSON. Appelez list_diagram_types pour découvrir les types et leur champ kind."
    })
}

/// Description des outils exposés.
fn tools() -> Value {
    json!([
        {
            "name": "generate_mermaid",
            "title": "Générer du code Mermaid",
            "description": "Génère le code Mermaid d'un diagramme décrit par un modèle JSON (champ kind et données associées, comme POST /api/code). Le code renvoyé est validé par le serveur.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "diagram": {
                        "type": "object",
                        "description": "Modèle du diagramme : un champ kind et les données du type choisi.",
                        "properties": {
                            "kind": {
                                "type": "string",
                                "description": "Type de diagramme, par exemple flowchart, pie ou radar."
                            }
                        },
                        "required": ["kind"],
                        "additionalProperties": true
                    }
                },
                "required": ["diagram"],
                "additionalProperties": false
            }
        },
        {
            "name": "list_diagram_types",
            "title": "Lister les types de diagrammes",
            "description": "Renvoie les types de diagrammes acceptés, avec leur libellé français.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        }
    ])
}

/// Réponse d'un outil qui a réussi.
fn tool_text(text: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": text.into() }],
        "isError": false
    })
}

/// Réponse d'un outil qui a échoué : l'erreur est destinée à l'assistant, pas
/// au protocole, donc elle voyage dans le contenu.
fn tool_failure(text: impl Into<String>) -> Value {
    json!({
        "content": [{ "type": "text", "text": text.into() }],
        "isError": true
    })
}

fn call_tool(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((INVALID_PARAMS, "Le nom de l'outil est absent.".to_string()))?;
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    match name {
        "list_diagram_types" => {
            let types = DIAGRAM_TYPES
                .iter()
                .map(|(kind, label)| json!({ "kind": kind, "label": label }))
                .collect::<Vec<_>>();
            Ok(tool_text(json!({ "types": types }).to_string()))
        }
        "generate_mermaid" => {
            let diagram = arguments.get("diagram").ok_or((
                INVALID_PARAMS,
                "Le champ « diagram » est absent.".to_string(),
            ))?;
            let model: Diagram = serde_json::from_value(diagram.clone()).map_err(|error| {
                // Le détail de serde décrit la structure attendue : utile aux
                // journaux, inutile au message renvoyé.
                tracing::debug!(%error, "modèle MCP illisible");
                (
                    INVALID_PARAMS,
                    "Le modèle du diagramme est illisible : vérifiez le champ kind et ses données."
                        .to_string(),
                )
            })?;
            match generator::render(&model) {
                Ok(code) => Ok(tool_text(code)),
                Err(AppError::InvalidDiagram(message)) => Ok(tool_failure(message)),
                Err(error) => Err((INVALID_PARAMS, error.to_string())),
            }
        }
        other => Err((INVALID_PARAMS, format!("Outil inconnu : « {other} »."))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(payload: Value) -> Value {
        match handle(payload.to_string().as_bytes()) {
            Reply::Json(value) => value,
            Reply::Accepted => panic!("une notification inattendue a été acceptée"),
        }
    }

    #[test]
    fn initialize_announces_protocol() {
        let reply = call(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }));
        assert_eq!(reply["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(reply["result"]["serverInfo"]["name"], "generator-mermaid");
    }

    #[test]
    fn tools_list_includes_both_tools() {
        let reply = call(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
        let tools = reply["result"]["tools"]
            .as_array()
            .expect("la liste des outils est un tableau");
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0]["name"], "generate_mermaid");
    }

    #[test]
    fn tool_call_generates_code() {
        let reply = call(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "generate_mermaid",
                "arguments": {
                    "diagram": {
                        "kind": "pie",
                        "title": "Parts",
                        "slices": [{ "label": "A", "value": 2 }]
                    }
                }
            }
        }));
        assert_eq!(reply["result"]["isError"], false);
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("le contenu texte est présent");
        assert!(text.starts_with("pie"));
    }

    #[test]
    fn tool_call_reports_validation_error_in_content() {
        let reply = call(json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "generate_mermaid",
                "arguments": {
                    "diagram": { "kind": "flowchart", "nodes": [], "edges": [
                        { "from": "a", "to": "b" }
                    ] }
                }
            }
        }));
        assert_eq!(reply["result"]["isError"], true);
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("le contenu texte est présent");
        assert!(text.contains("inconnu"));
    }

    #[test]
    fn unknown_method_is_reported() {
        let reply = call(json!({ "jsonrpc": "2.0", "id": 5, "method": "inconnue" }));
        assert_eq!(reply["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn notification_is_accepted_without_body() {
        let reply = handle(
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
                .to_string()
                .as_bytes(),
        );
        assert!(matches!(reply, Reply::Accepted));
    }

    #[test]
    fn malformed_json_is_reported() {
        let reply = handle(b"{");
        match reply {
            Reply::Json(value) => assert_eq!(value["error"]["code"], PARSE_ERROR),
            Reply::Accepted => panic!("un JSON illisible ne peut pas être accepté"),
        }
    }
}
