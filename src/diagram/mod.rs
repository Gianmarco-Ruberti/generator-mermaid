//! Modèle de données des diagrammes.
//!
//! Le navigateur envoie ce modèle en JSON, le serveur le valide puis produit le
//! code Mermaid correspondant. La mise en page (position des nœuds) reste côté
//! navigateur : elle n'a aucune traduction en Mermaid et n'est donc pas
//! modélisée ici.

use serde::{Deserialize, Serialize};

mod extras;
pub use extras::*;

/// Nombre maximal de nœuds ou d'entités dans un diagramme.
pub const MAX_NODES: usize = 200;
/// Nombre maximal de relations ou de liens.
pub const MAX_EDGES: usize = 500;
/// Nombre maximal d'enregistrements dans une liste (tâches, messages, points…).
pub const MAX_RECORDS: usize = 200;
/// Longueur maximale d'un libellé affiché.
pub const MAX_TEXT_CHARS: usize = 300;
/// Longueur maximale d'un identifiant Mermaid.
pub const MAX_IDENTIFIER_CHARS: usize = 64;

/// Sélection du type de diagramme, transmise par le champ `kind`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Diagram {
    Flowchart(Flowchart),
    State(StateDiagram),
    Class(ClassDiagram),
    Er(ErDiagram),
    Mindmap(Mindmap),
    Sequence(SequenceDiagram),
    Gantt(GanttChart),
    Pie(PieChart),
    Journey(JourneyDiagram),
    Timeline(TimelineDiagram),
    #[serde(rename = "gitgraph")]
    GitGraph(GitGraphDiagram),
    Quadrant(QuadrantChart),
    Xychart(XychartDiagram),
    Sankey(SankeyDiagram),
    Packet(PacketDiagram),
    Kanban(KanbanBoard),
    Block(BlockDiagram),
    Requirement(RequirementDiagram),
    C4(C4Diagram),
    Radar(RadarChart),
    Treemap(TreemapDiagram),
    Architecture(ArchitectureDiagram),
    Ishikawa(IshikawaDiagram),
    Usecase(UsecaseDiagram),
    Venn(VennDiagram),
    Treeview(TreeViewDiagram),
    Wardley(WardleyMap),
    Cynefin(CynefinDiagram),
    #[serde(rename = "zenuml")]
    Zenuml(ZenumlDiagram),
    #[serde(rename = "eventmodeling")]
    EventModeling(EventModelingDiagram),
    Railroad(TextDocument),
    #[serde(rename = "railroad_ebnf")]
    RailroadEbnf(TextDocument),
    #[serde(rename = "railroad_abnf")]
    RailroadAbnf(TextDocument),
    #[serde(rename = "railroad_peg")]
    RailroadPeg(TextDocument),
    Json(TextDocument),
    Yaml(TextDocument),
}

/// Sens de lecture d'un diagramme orienté.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Direction {
    #[default]
    #[serde(rename = "TD")]
    TopDown,
    #[serde(rename = "BT")]
    BottomUp,
    #[serde(rename = "LR")]
    LeftRight,
    #[serde(rename = "RL")]
    RightLeft,
}

impl Direction {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::TopDown => "TD",
            Self::BottomUp => "BT",
            Self::LeftRight => "LR",
            Self::RightLeft => "RL",
        }
    }
}

/// Forme d'un nœud de flowchart.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NodeShape {
    #[default]
    Rectangle,
    Round,
    Stadium,
    Subroutine,
    Cylinder,
    Circle,
    Rhombus,
    Hexagon,
    Parallelogram,
    Trapezoid,
    DoubleCircle,
}

/// Style d'un lien de flowchart.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EdgeStyle {
    #[default]
    Arrow,
    Open,
    DottedArrow,
    Dotted,
    ThickArrow,
    Thick,
}

impl EdgeStyle {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Arrow => "-->",
            Self::Open => "---",
            Self::DottedArrow => "-.->",
            Self::Dotted => "-.-",
            Self::ThickArrow => "==>",
            Self::Thick => "===",
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Flowchart {
    #[serde(default)]
    pub direction: Direction,
    pub nodes: Vec<FlowNode>,
    #[serde(default)]
    pub edges: Vec<FlowEdge>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FlowNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub shape: NodeShape,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FlowEdge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub style: EdgeStyle,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct StateDiagram {
    #[serde(default)]
    pub direction: Direction,
    pub nodes: Vec<StateNode>,
    #[serde(default)]
    pub edges: Vec<StateEdge>,
}

/// Nature d'un nœud d'un diagramme d'états.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StateNodeKind {
    #[default]
    Normal,
    Start,
    End,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StateNode {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub kind: StateNodeKind,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StateEdge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ClassDiagram {
    #[serde(default)]
    pub direction: Direction,
    pub classes: Vec<ClassNode>,
    #[serde(default)]
    pub relations: Vec<ClassEdge>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClassNode {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub members: Vec<String>,
}

/// Type de relation UML entre deux classes.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClassRelation {
    #[default]
    Association,
    Inheritance,
    Composition,
    Aggregation,
    Dependency,
    Realization,
    Link,
}

impl ClassRelation {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Association => "-->",
            Self::Inheritance => "<|--",
            Self::Composition => "*--",
            Self::Aggregation => "o--",
            Self::Dependency => "..>",
            Self::Realization => "..|>",
            Self::Link => "--",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClassEdge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub kind: ClassRelation,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub from_cardinality: Option<String>,
    #[serde(default)]
    pub to_cardinality: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ErDiagram {
    pub entities: Vec<ErEntity>,
    #[serde(default)]
    pub relations: Vec<ErRelation>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ErEntity {
    pub id: String,
    #[serde(default)]
    pub attributes: Vec<String>,
}

/// Cardinalité d'une extrémité de relation entité-association.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErCardinality {
    #[default]
    One,
    ZeroOrOne,
    OneOrMany,
    ZeroOrMany,
}

impl ErCardinality {
    /// Symbole côté source (`||`, `|o`, `}|`, `}o`).
    pub fn as_left(self) -> &'static str {
        match self {
            Self::One => "||",
            Self::ZeroOrOne => "|o",
            Self::OneOrMany => "}|",
            Self::ZeroOrMany => "}o",
        }
    }

    /// Symbole côté cible (`||`, `o|`, `|{`, `o{`).
    pub fn as_right(self) -> &'static str {
        match self {
            Self::One => "||",
            Self::ZeroOrOne => "o|",
            Self::OneOrMany => "|{",
            Self::ZeroOrMany => "o{",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ErRelation {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub from_side: ErCardinality,
    #[serde(default)]
    pub to_side: ErCardinality,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub identifying: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Mindmap {
    pub nodes: Vec<MindNode>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MindNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct SequenceDiagram {
    #[serde(default)]
    pub autonumber: bool,
    #[serde(default)]
    pub participants: Vec<SequenceParticipant>,
    #[serde(default)]
    pub items: Vec<SequenceItem>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantKind {
    #[default]
    Participant,
    Actor,
}

impl ParticipantKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Participant => "participant",
            Self::Actor => "actor",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SequenceParticipant {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub kind: ParticipantKind,
}

/// Style de flèche d'un message.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MessageStyle {
    #[default]
    SolidArrow,
    DottedArrow,
    SolidLine,
    DottedLine,
    Cross,
    DottedCross,
    OpenArrow,
    DottedOpen,
}

impl MessageStyle {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::SolidArrow => "->>",
            Self::DottedArrow => "-->>",
            Self::SolidLine => "->",
            Self::DottedLine => "-->",
            Self::Cross => "-x",
            Self::DottedCross => "--x",
            Self::OpenArrow => "-)",
            Self::DottedOpen => "--)",
        }
    }
}

/// Placement d'une note dans un diagramme de séquence.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotePlacement {
    #[default]
    Over,
    LeftOf,
    RightOf,
}

impl NotePlacement {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Over => "over",
            Self::LeftOf => "left of",
            Self::RightOf => "right of",
        }
    }
}

/// Élément ordonné d'un diagramme de séquence : un message ou une note.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SequenceItem {
    Message {
        from: String,
        to: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        style: MessageStyle,
    },
    Note {
        /// Une cible pour `left of`/`right of`, deux cibles pour `over`.
        #[serde(default)]
        over: Vec<String>,
        #[serde(default)]
        text: String,
        #[serde(default)]
        placement: NotePlacement,
    },
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct GanttChart {
    #[serde(default)]
    pub title: Option<String>,
    /// Format de date Mermaid, `YYYY-MM-DD` par défaut.
    #[serde(default)]
    pub date_format: Option<String>,
    pub tasks: Vec<GanttTask>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GanttTask {
    /// Section affichée avant la tâche ; les tâches consécutives partagent la même.
    #[serde(default)]
    pub section: String,
    pub name: String,
    #[serde(default)]
    pub id: Option<String>,
    /// Date de début ou référence `after <id>`.
    #[serde(default)]
    pub start: Option<String>,
    /// Durée Mermaid (`10d`, `2w`…).
    #[serde(default)]
    pub duration: Option<String>,
    #[serde(default)]
    pub milestone: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct PieChart {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub show_data: bool,
    pub slices: Vec<PieSlice>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PieSlice {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct JourneyDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub steps: Vec<JourneyStep>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JourneyStep {
    #[serde(default)]
    pub section: String,
    pub name: String,
    /// Note de 1 à 5.
    pub score: i64,
    #[serde(default)]
    pub actors: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TimelineDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub entries: Vec<TimelineEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TimelineEntry {
    pub period: String,
    pub event: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GitItem {
    Commit {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default)]
        style: CommitStyle,
    },
    Branch {
        name: String,
    },
    Checkout {
        name: String,
    },
    Merge {
        branch: String,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default)]
        style: CommitStyle,
    },
}

/// Rendu visuel d'un commit dans un gitGraph.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CommitStyle {
    #[default]
    Normal,
    Highlight,
    Reverse,
}

impl CommitStyle {
    /// Suffixe `type: …` du code Mermaid, vide pour un commit normal.
    pub fn as_mermaid_type(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Highlight => Some("HIGHLIGHT"),
            Self::Reverse => Some("REVERSE"),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct GitGraphDiagram {
    pub items: Vec<GitItem>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct QuadrantChart {
    #[serde(default)]
    pub title: Option<String>,
    pub x_axis: AxisLabels,
    pub y_axis: AxisLabels,
    /// Libellés des quadrants 1 à 4, du plus prioritaire au moins prioritaire.
    #[serde(default)]
    pub quadrants: Vec<String>,
    pub points: Vec<QuadrantPoint>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AxisLabels {
    pub low: String,
    pub high: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QuadrantPoint {
    pub label: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct XychartDiagram {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub x_axis: Vec<String>,
    #[serde(default)]
    pub y_axis: Option<YAxis>,
    #[serde(default)]
    pub series: Vec<XychartSeries>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct YAxis {
    pub label: String,
    pub min: f64,
    pub max: f64,
}

/// Type de série d'un xychart.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeriesKind {
    #[default]
    Bar,
    Line,
}

impl SeriesKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Bar => "bar",
            Self::Line => "line",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct XychartSeries {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub kind: SeriesKind,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct SankeyDiagram {
    pub links: Vec<SankeyLink>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SankeyLink {
    pub source: String,
    pub target: String,
    pub value: f64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct PacketDiagram {
    #[serde(default)]
    pub title: Option<String>,
    pub fields: Vec<PacketField>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PacketField {
    pub start: u32,
    pub end: u32,
    pub label: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct KanbanBoard {
    pub tasks: Vec<KanbanTask>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct KanbanTask {
    /// Colonne affichée avant la tâche ; les tâches consécutives partagent la même.
    #[serde(default)]
    pub column: String,
    /// Identifiant de la carte ; un identifiant de position est utilisé si vide.
    #[serde(default)]
    pub id: Option<String>,
    pub label: String,
    #[serde(default)]
    pub assigned: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct BlockDiagram {
    #[serde(default)]
    pub columns: u32,
    pub nodes: Vec<BlockNode>,
    #[serde(default)]
    pub edges: Vec<BlockEdge>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BlockNode {
    pub id: String,
    pub label: String,
    /// Largeur du bloc en nombre de colonnes (1 par défaut).
    #[serde(default)]
    pub width: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BlockEdge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct RequirementDiagram {
    #[serde(default)]
    pub requirements: Vec<RequirementItem>,
    #[serde(default)]
    pub elements: Vec<RequirementElement>,
    #[serde(default)]
    pub relations: Vec<RequirementRelation>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    #[default]
    Low,
    Medium,
    High,
}

impl RiskLevel {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VerifyMethod {
    #[default]
    Analysis,
    Inspection,
    Test,
    Demonstration,
}

impl VerifyMethod {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Analysis => "analysis",
            Self::Inspection => "inspection",
            Self::Test => "test",
            Self::Demonstration => "demonstration",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RequirementItem {
    pub name: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub risk: RiskLevel,
    #[serde(default)]
    pub verify: VerifyMethod,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    #[default]
    Simulation,
    Diagram,
    Document,
    Analysis,
}

impl ElementKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Simulation => "simulation",
            Self::Diagram => "diagram",
            Self::Document => "document",
            Self::Analysis => "analysis",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RequirementElement {
    pub name: String,
    #[serde(default)]
    pub kind: ElementKind,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequirementRelationKind {
    #[default]
    Satisfies,
    Contains,
    Derives,
    Verifies,
    Refines,
    Traces,
    Copies,
}

impl RequirementRelationKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Satisfies => "satisfies",
            Self::Contains => "contains",
            Self::Derives => "derives",
            Self::Verifies => "verifies",
            Self::Refines => "refines",
            Self::Traces => "traces",
            Self::Copies => "copies",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RequirementRelation {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub kind: RequirementRelationKind,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum C4Variant {
    #[default]
    Context,
    Container,
    Component,
    Dynamic,
}

impl C4Variant {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Context => "C4Context",
            Self::Container => "C4Container",
            Self::Component => "C4Component",
            Self::Dynamic => "C4Dynamic",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum C4ElementKind {
    #[default]
    Person,
    PersonExt,
    System,
    SystemExt,
    SystemDb,
    Container,
    ContainerDb,
    Component,
}

impl C4ElementKind {
    pub fn as_mermaid(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::PersonExt => "Person_Ext",
            Self::System => "System",
            Self::SystemExt => "System_Ext",
            Self::SystemDb => "SystemDb",
            Self::Container => "Container",
            Self::ContainerDb => "ContainerDb",
            Self::Component => "Component",
        }
    }

    /// `Container` et `Component` attendent un argument de technologie
    /// supplémentaire, contrairement aux personnes et aux systèmes.
    pub fn has_technology(self) -> bool {
        matches!(self, Self::Container | Self::ContainerDb | Self::Component)
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct C4Diagram {
    #[serde(default)]
    pub variant: C4Variant,
    #[serde(default)]
    pub title: Option<String>,
    pub elements: Vec<C4Element>,
    #[serde(default)]
    pub relations: Vec<C4Relation>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct C4Element {
    pub alias: String,
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub technology: Option<String>,
    #[serde(default)]
    pub kind: C4ElementKind,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct C4Relation {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub technology: Option<String>,
}
