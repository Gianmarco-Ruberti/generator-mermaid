//! Modèle de données des types de diagrammes ajoutés après les dix-neuf
//! premiers : familles expérimentales de Mermaid et documents textuels.
//!
//! Les mêmes règles tiennent : le navigateur envoie un modèle, le serveur le
//! valide et produit le code. Les positions libres (Wardley, treemap…) sont
//! saisies, la mise en page reste à Mermaid.

use serde::{Deserialize, Serialize};

/// Longueur maximale d'un document envoyé tel quel (railroad, JSON, YAML).
pub const MAX_DOCUMENT_CHARS: usize = 20_000;

/// Valeur par défaut d'un booléen activé dans l'éditeur.
fn default_true() -> bool {
    true
}

/* ------------------------------------------------------------------ */
/* Radar                                                               */
/* ------------------------------------------------------------------ */

/// Forme de la grille d'un diagramme radar.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RadarGraticule {
    #[default]
    Circle,
    Polygon,
}

impl RadarGraticule {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Polygon => "polygon",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RadarAxis {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RadarCurve {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct RadarChart {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    /// Nombre de graduations : un entier saisi comme un nombre.
    #[serde(default)]
    pub ticks: Option<f64>,
    #[serde(default)]
    pub graticule: RadarGraticule,
    #[serde(default = "default_true")]
    pub show_legend: bool,
    pub axes: Vec<RadarAxis>,
    #[serde(default)]
    pub curves: Vec<RadarCurve>,
}

/* ------------------------------------------------------------------ */
/* Treemap                                                             */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TreemapNode {
    pub id: String,
    pub label: String,
    /// Valeur d'une feuille ; une section (nœud avec enfants) n'en porte pas.
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TreemapDiagram {
    pub nodes: Vec<TreemapNode>,
}

/* ------------------------------------------------------------------ */
/* Architecture                                                        */
/* ------------------------------------------------------------------ */

/// Côté d'un service par lequel sort un lien.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArchSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

impl ArchSide {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Right => "R",
            Self::Left => "L",
            Self::Top => "T",
            Self::Bottom => "B",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArchitectureGroup {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArchitectureService {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArchitectureEdge {
    pub from: String,
    #[serde(default)]
    pub from_side: ArchSide,
    pub to: String,
    #[serde(default)]
    pub to_side: ArchSide,
    /// Lien fléché vers le service cible plutôt qu'un simple trait.
    #[serde(default)]
    pub arrow: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ArchitectureDiagram {
    pub groups: Vec<ArchitectureGroup>,
    pub services: Vec<ArchitectureService>,
    #[serde(default)]
    pub edges: Vec<ArchitectureEdge>,
}

/* ------------------------------------------------------------------ */
/* Ishikawa                                                            */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IshikawaCause {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct IshikawaDiagram {
    pub problem: String,
    pub causes: Vec<IshikawaCause>,
}

/* ------------------------------------------------------------------ */
/* Cas d'utilisation                                                   */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UsecaseActor {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UsecaseCase {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    /// Frontière de système affichée autour des cas consécutifs.
    #[serde(default)]
    pub boundary: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UsecaseRelation {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct UsecaseDiagram {
    pub actors: Vec<UsecaseActor>,
    pub cases: Vec<UsecaseCase>,
    #[serde(default)]
    pub relations: Vec<UsecaseRelation>,
}

/* ------------------------------------------------------------------ */
/* Event Modeling                                                      */
/* ------------------------------------------------------------------ */

/// Nature d'une ligne d'un diagramme Event Modeling.
///
/// Les variantes reprennent les mots-clés Mermaid (`ui`, `cmd`, `evt`, `rmo`,
/// `pcr`) : c'est aussi ce que le formulaire envoie.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum EventFrameKind {
    #[default]
    #[serde(rename = "ui")]
    Ui,
    #[serde(rename = "cmd")]
    Command,
    #[serde(rename = "evt")]
    Event,
    #[serde(rename = "rmo")]
    ReadModel,
    #[serde(rename = "pcr")]
    Processor,
}

impl EventFrameKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Ui => "ui",
            Self::Command => "cmd",
            Self::Event => "evt",
            Self::ReadModel => "rmo",
            Self::Processor => "pcr",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventFrame {
    /// Numéro de position, unique, affiché en tête de ligne (`01`, `02`…).
    pub number: String,
    #[serde(default)]
    pub kind: EventFrameKind,
    pub label: String,
    /// Numéro d'une autre ligne vers laquelle pointe une flèche.
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct EventModelingDiagram {
    pub frames: Vec<EventFrame>,
}

/* ------------------------------------------------------------------ */
/* Venn                                                                */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VennSet {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VennUnion {
    #[serde(default)]
    pub members: Vec<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VennDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub sets: Vec<VennSet>,
    #[serde(default)]
    pub unions: Vec<VennUnion>,
}

/* ------------------------------------------------------------------ */
/* Arborescence                                                        */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TreeViewNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TreeViewDiagram {
    pub nodes: Vec<TreeViewNode>,
}

/* ------------------------------------------------------------------ */
/* Wardley                                                             */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WardleyComponent {
    pub id: String,
    pub label: String,
    /// Visibilité du besoin (0 en bas, 1 en haut).
    pub visibility: f64,
    /// Maturité de la composante (0 à gauche, 1 à droite).
    pub evolution: f64,
    /// Un ancrage représente un besoin utilisateur, pas une composante.
    #[serde(default)]
    pub anchor: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WardleyLink {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WardleyEvolution {
    pub component: String,
    pub target: f64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WardleyMap {
    #[serde(default)]
    pub title: Option<String>,
    pub components: Vec<WardleyComponent>,
    #[serde(default)]
    pub links: Vec<WardleyLink>,
    #[serde(default)]
    pub evolutions: Vec<WardleyEvolution>,
}

/* ------------------------------------------------------------------ */
/* Cynefin                                                             */
/* ------------------------------------------------------------------ */

/// Domaine du cadre Cynefin.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CynefinDomain {
    #[default]
    Complex,
    Complicated,
    Clear,
    Chaotic,
    Confusion,
}

impl CynefinDomain {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Complex => "complex",
            Self::Complicated => "complicated",
            Self::Clear => "clear",
            Self::Chaotic => "chaotic",
            Self::Confusion => "confusion",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CynefinItem {
    #[serde(default)]
    pub domain: CynefinDomain,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CynefinTransition {
    #[serde(default)]
    pub from: CynefinDomain,
    #[serde(default)]
    pub to: CynefinDomain,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CynefinDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub items: Vec<CynefinItem>,
    #[serde(default)]
    pub transitions: Vec<CynefinTransition>,
}

/* ------------------------------------------------------------------ */
/* ZenUML                                                              */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ZenumlParticipant {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ZenumlMessage {
    pub from: String,
    pub to: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ZenumlDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub participants: Vec<ZenumlParticipant>,
    #[serde(default)]
    pub messages: Vec<ZenumlMessage>,
}

/* ------------------------------------------------------------------ */
/* Documents textuels                                                  */
/* ------------------------------------------------------------------ */

/// Document écrit tel quel : grammaires railroad, JSON et YAML n'ont pas de
/// formulaire possible, l'utilisateur en saisit le texte.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextDocument {
    #[serde(default)]
    pub source: String,
}
