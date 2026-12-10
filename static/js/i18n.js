// Langue de l'interface : détection, choix de l'utilisateur et traductions.
//
// Les textes sources restent écrits en français dans le HTML et dans le code ;
// le dictionnaire ne contient que les traductions. Une chaîne absente du
// dictionnaire s'affiche telle quelle : oublier une entrée dégrade la langue,
// jamais l'interface.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  const STORAGE_KEY = "generator-mermaid.language";

  // Langue de repli : le projet est rédigé en français, un navigateur dont la
  // langue n'est pas proposée obtient donc l'interface française.
  const FALLBACK = "fr";

  const LANGUAGES = [
    { code: "fr", label: "Français", locale: "fr-FR" },
    { code: "en", label: "English", locale: "en-GB" }
  ];

  const TRANSLATIONS = {
    en: {
      /* Interface générale */
      "Langue": "Language",
      "Prêt.": "Ready.",
      "Direction": "Direction",
      "Haut vers le bas": "Top to bottom",
      "Bas vers le haut": "Bottom to top",
      "Gauche vers la droite": "Left to right",
      "Droite vers la gauche": "Right to left",
      "Mise en page": "Layout",
      "Type de diagramme": "Diagram type",
      "Sélection": "Selection",
      "Plan du diagramme": "Diagram canvas",
      "Ajouter": "Add",
      "Supprimer": "Delete",
      "Réglages": "Settings",
      "Type": "Type",
      "Monter": "Move up",
      "Descendre": "Move down",
      "Aucun élément pour l'instant.": "No items yet.",

      /* Éditeur */
      "Générateur Mermaid visuel": "Visual Mermaid generator",
      "Générateur Mermaid": "Mermaid Generator",
      "Éditeur visuel qui génère du code Mermaid : organigrammes, séquences, classes, Gantt et plus.":
        "Visual editor that generates Mermaid code: flowcharts, sequences, classes, Gantt and more.",
      "Composez le schéma, le code s'écrit tout seul.": "Draw the diagram, the code writes itself.",
      "Copier le code": "Copy code",
      "Télécharger .mmd": "Download .mmd",
      "Ajouter un nœud": "Add a node",
      "Cet éditeur a besoin de JavaScript pour fonctionner.": "This editor needs JavaScript to work.",
      "Code Mermaid": "Mermaid code",
      "Aperçu": "Preview",
      "Le code Mermaid s'écrit ici : modifiez-le librement.":
        "Mermaid code appears here: edit it freely.",
      "Nœud": "Node",
      "Libellé": "Label",
      "Lien": "Link",
      "Libellé du lien": "Link label",
      "Génération…": "Generating…",
      "Code à jour.": "Code up to date.",
      "Code modifié.": "Code edited.",
      "Le serveur a refusé le diagramme.": "The server rejected the diagram.",
      "Le serveur ne répond pas : vérifiez qu'il est démarré.":
        "The server is not responding: check that it is running.",
      "Le serveur n'a pas répondu : vérifiez qu'il est démarré.":
        "The server did not respond: check that it is running.",
      "Code copié dans le presse-papiers.": "Code copied to the clipboard.",
      "Copie impossible : sélectionnez le code puis Ctrl+C.":
        "Copy failed: select the code and press Ctrl+C.",
      "Syntaxe invalide": "Invalid syntax",
      "Aperçu indisponible : mermaid.js n'a pas pu être chargé.":
        "Preview unavailable: mermaid.js could not be loaded.",

      /* Page d'état */
      "État du service": "Service status",
      "État du service — Générateur Mermaid": "Service status — Mermaid Generator",
      "État du service : version du binaire, dernier commit, dernière release et intégration continue.":
        "Service status: binary version, latest commit, latest release and continuous integration.",
      "Version, commits, releases et intégration continue, rafraîchis régulièrement.":
        "Version, commits, releases and continuous integration, refreshed regularly.",
      "Revérifier": "Check again",
      "Retour à l'éditeur": "Back to the editor",
      "Service en cours": "Running service",
      "Dernier commit": "Latest commit",
      "Dernière release": "Latest release",
      "Intégration continue": "Continuous integration",
      "Dépôt": "Repository",
      "Rafraîchissement": "Refresh",
      "Prochaine vérification": "Next check",
      "Dernière vérification": "Last check",
      "Quota GitHub": "GitHub quota",
      "Cette page a besoin de JavaScript pour interroger le serveur et GitHub.":
        "This page needs JavaScript to query the server and GitHub.",
      "Valeur": "Value",
      "indisponible": "unavailable",
      "Serveur": "Server",
      "injoignable": "unreachable",
      "Version du binaire": "Binary version",
      "Démarré le": "Started at",
      "Disponible depuis": "Running for",
      "Latence de la réponse": "Response latency",
      "Identifiant": "Identifier",
      "Message": "Message",
      "Auteur": "Author",
      "Date": "Date",
      "Ancienneté": "Age",
      "aucune release publiée": "no release published",
      "Version": "Version",
      "Publiée le": "Published at",
      "Téléchargements": "Downloads",
      "Archive Linux": "Linux archive",
      "Dernier passage": "Latest run",
      "aucun": "none",
      "Workflow": "Workflow",
      "Résultat": "Result",
      "Déclenché par": "Triggered by",
      "Révision": "Revision",
      "Nom": "Name",
      "Branche par défaut": "Default branch",
      "Étoiles": "Stars",
      "Forks": "Forks",
      "Issues ouvertes": "Open issues",
      "Licence": "License",
      "non précisée": "not specified",
      "Langage principal": "Main language",
      "Taille": "Size",
      "Dernière poussée": "Last push",
      "dans": "in",
      "j": "d",
      "Mo": "MB",
      "Ko": "KB",
      "GitHub limite les requêtes anonymes : les données du dépôt sont incomplètes, réessayez plus tard.":
        "GitHub limits anonymous requests: repository data is incomplete, try again later.",
      "requêtes restantes sur 60 par heure": "requests left out of 60 per hour",
      "quota inconnu": "quota unknown",
      "en attente": "queued",
      "en cours": "in progress",
      "demandé": "requested",
      "réussi": "passed",
      "échec": "failed",
      "annulé": "cancelled",
      "ignoré": "skipped",
      "expiré": "timed out",
      "sans verdict": "no verdict",
      "terminé": "completed",

      /* Types de diagrammes */
      "Organigramme": "Flowchart",
      "Diagramme d'états": "State diagram",
      "Diagramme de classes": "Class diagram",
      "Entité-association": "Entity-relationship",
      "Carte mentale": "Mind map",
      "Diagramme de séquence": "Sequence diagram",
      "Camembert": "Pie chart",
      "Parcours utilisateur": "User journey",
      "Frise chronologique": "Timeline",
      "Graphique XY": "XY chart",
      "Paquet réseau": "Packet diagram",
      "Diagramme de blocs": "Block diagram",
      "Exigences": "Requirements",

      /* Aides sous le sélecteur de type */
      "Double-cliquez sur le plan pour ajouter un nœud, puis glissez depuis le point bleu pour le relier.":
        "Double-click the canvas to add a node, then drag from the blue dot to connect it.",
      "Reliez les états entre eux. Ajoutez un état de début et un état de fin depuis l'inspecteur.":
        "Connect states together. Add a start or an end state from the inspector.",
      "Le libellé du nœud est le nom de la classe ; les membres se saisissent dans l'inspecteur, un par ligne.":
        "The node label is the class name; members are entered in the inspector, one per line.",
      "Le libellé du nœud est le nom de l'entité ; les attributs se saisissent dans l'inspecteur (ex. « string email PK »).":
        "The node label is the entity name; attributes are entered in the inspector (e.g. “string email PK”).",
      "Une seule racine : reliez chaque idée à son parent. Le plan se réorganise en arbre.":
        "One root only: connect each idea to its parent. The canvas rearranges itself as a tree.",
      "Déclarez les participants, puis ajoutez messages et notes dans l'ordre de lecture.":
        "Declare the participants, then add messages and notes in reading order.",
      "Les tâches consécutives d'une même section sont regroupées. Début : date ou « after identifiant ».":
        "Consecutive tasks in the same section are grouped. Start: a date or “after identifier”.",
      "Chaque part a un libellé et une valeur positive.":
        "Each slice has a label and a positive value.",
      "Note de satisfaction entre 0 et 5. Les étapes consécutives d'une même section sont regroupées.":
        "Satisfaction score from 0 to 5. Consecutive steps in the same section are grouped.",
      "Les événements consécutifs d'une même période sont affichés sur la même ligne.":
        "Consecutive events in the same period are shown on the same line.",
      "Les opérations s'enchaînent de haut en bas : commit, branche, changement de branche, fusion.":
        "Operations run top to bottom: commit, branch, checkout, merge.",
      "Les coordonnées vont de 0 à 1 : 0 en bas à gauche, 1 en haut à droite.":
        "Coordinates range from 0 to 1: 0 bottom left, 1 top right.",
      "Chaque série doit contenir autant de valeurs que l'axe x.":
        "Each series must hold as many values as the x axis.",
      "Chaque lien relie une source à une cible avec un débit strictement positif.":
        "Each link connects a source to a target with a strictly positive rate.",
      "Chaque champ occupe une plage de bits, par exemple 0-15.":
        "Each field covers a bit range, for example 0-15.",
      "Les cartes consécutives d'une même colonne sont regroupées.":
        "Consecutive cards in the same column are grouped.",
      "La largeur d'un bloc s'exprime en nombre de colonnes.":
        "A block's width is given in columns.",
      "Reliez un élément à une exigence (satisfait, vérifie, dérive…).":
        "Link an element to a requirement (satisfies, verifies, derives…).",
      "Contexte, conteneurs ou composants : décrivez les personnes et les systèmes puis leurs relations.":
        "Context, containers or components: describe people and systems, then their relations.",

      /* Sections et boutons d'ajout */
      "Participants": "Participants",
      "Messages et notes": "Messages and notes",
      "Tâches": "Tasks",
      "Parts": "Slices",
      "Étapes": "Steps",
      "Événements": "Events",
      "Opérations": "Operations",
      "Points": "Points",
      "Séries": "Series",
      "Flux": "Flows",
      "Champs": "Fields",
      "Cartes": "Cards",
      "Blocs": "Blocks",
      "Liens": "Links",
      "Éléments": "Elements",
      "Relations": "Relations",
      "Ajouter un participant": "Add a participant",
      "Ajouter un échange": "Add an exchange",
      "Ajouter une tâche": "Add a task",
      "Ajouter une part": "Add a slice",
      "Ajouter une étape": "Add a step",
      "Ajouter un événement": "Add an event",
      "Ajouter une opération": "Add an operation",
      "Ajouter un point": "Add a point",
      "Ajouter une série": "Add a series",
      "Ajouter un flux": "Add a flow",
      "Ajouter un champ": "Add a field",
      "Ajouter une carte": "Add a card",
      "Ajouter un bloc": "Add a block",
      "Ajouter un lien": "Add a link",
      "Ajouter une exigence": "Add a requirement",
      "Ajouter un élément": "Add an element",
      "Ajouter une relation": "Add a relation",
      "Branche": "Branch",
      "Changer de branche": "Checkout",
      "Fusion": "Merge",
      "Commit": "Commit",
      "Note": "Note",

      /* Champs de formulaire */
      "Forme": "Shape",
      "Style du lien": "Link style",
      "Nature": "Kind",
      "Membres (un par ligne)": "Members (one per line)",
      "Relation": "Relation",
      "Cardinalité (source)": "Cardinality (source)",
      "Cardinalité (cible)": "Cardinality (target)",
      "Attributs (un par ligne)": "Attributes (one per line)",
      "Relation identifiante": "Identifying relation",
      "Numéroter les messages": "Number the messages",
      "Libellé affiché": "Display label",
      "Rôle": "Role",
      "De": "From",
      "Vers": "To",
      "Texte": "Text",
      "Flèche": "Arrow",
      "Participants (séparés par une virgule)": "Participants (comma-separated)",
      "Position": "Position",
      "Titre": "Title",
      "Format de date": "Date format",
      "Section": "Section",
      "Tâche": "Task",
      "Début": "Start",
      "Durée": "Duration",
      "Jalon": "Milestone",
      "Afficher les valeurs": "Show values",
      "Étape": "Step",
      "Satisfaction (0-5)": "Satisfaction (0-5)",
      "Acteurs (séparés par une virgule)": "Actors (comma-separated)",
      "Période": "Period",
      "Événement": "Event",
      "Étiquette": "Tag",
      "Style": "Style",
      "Branche fusionnée": "Merged branch",
      "Axe x (minimum)": "X axis (minimum)",
      "Axe x (maximum)": "X axis (maximum)",
      "Axe y (minimum)": "Y axis (minimum)",
      "Axe y (maximum)": "Y axis (maximum)",
      "Quadrants 1 à 4 (séparés par une virgule)": "Quadrants 1 to 4 (comma-separated)",
      "Axe x (séparé par une virgule)": "X axis (comma-separated)",
      "Libellé de l'axe y": "Y axis label",
      "Axe y minimum": "Y axis minimum",
      "Axe y maximum": "Y axis maximum",
      "Valeurs (séparées par une virgule)": "Values (comma-separated)",
      "Source": "Source",
      "Cible": "Target",
      "Bit de début": "Start bit",
      "Bit de fin": "End bit",
      "Colonne": "Column",
      "Carte": "Card",
      "Assignée à": "Assigned to",
      "Colonnes": "Columns",
      "Largeur": "Width",
      "Depuis": "From",
      "Nom (identifiant)": "Name (identifier)",
      "Numéro": "Number",
      "Description": "Description",
      "Risque": "Risk",
      "Vérification": "Verification",
      "Alias (identifiant)": "Alias (identifier)",
      "Technologie": "Technology",
      "Niveau": "Level",

      /* Options de formulaire */
      "Rectangle": "Rectangle",
      "Arrondi": "Rounded",
      "Stade": "Stadium",
      "Sous-programme": "Subroutine",
      "Base de données": "Database",
      "Cercle": "Circle",
      "Losange": "Diamond",
      "Hexagone": "Hexagon",
      "Parallélogramme": "Parallelogram",
      "Trapèze": "Trapezoid",
      "Double cercle": "Double circle",
      "Trait simple": "Plain line",
      "Flèche pointillée": "Dotted arrow",
      "Pointillés": "Dotted",
      "Flèche épaisse": "Thick arrow",
      "Trait épais": "Thick line",
      "Flèche pleine": "Solid arrow",
      "Trait plein": "Solid line",
      "Trait pointillé": "Dotted line",
      "Croix": "Cross",
      "Croix pointillée": "Dotted cross",
      "Pointe ouverte": "Open arrow",
      "Pointe ouverte pointillée": "Dotted open arrow",
      "Au-dessus": "Over",
      "À gauche": "Left of",
      "À droite": "Right of",
      "Exactement un": "Exactly one",
      "Zéro ou un": "Zero or one",
      "Un ou plusieurs": "One or more",
      "Zéro ou plusieurs": "Zero or more",
      "Normal": "Normal",
      "Mis en avant": "Highlighted",
      "Inversé": "Reversed",
      "État": "State",
      "Début [*]": "Start [*]",
      "Fin [*]": "End [*]",
      "Association": "Association",
      "Héritage": "Inheritance",
      "Composition": "Composition",
      "Agrégation": "Aggregation",
      "Dépendance": "Dependency",
      "Réalisation": "Realization",
      "Participant": "Participant",
      "Acteur": "Actor",
      "Barres": "Bars",
      "Ligne": "Line",
      "Faible": "Low",
      "Moyen": "Medium",
      "Élevé": "High",
      "Analyse": "Analysis",
      "Inspection": "Inspection",
      "Test": "Test",
      "Démonstration": "Demonstration",
      "Simulation": "Simulation",
      "Diagramme": "Diagram",
      "Document": "Document",
      "Satisfait": "Satisfies",
      "Vérifie": "Verifies",
      "Dérive": "Derives",
      "Affine": "Refines",
      "Trace": "Traces",
      "Contient": "Contains",
      "Copie": "Copies",
      "Contexte": "Context",
      "Conteneurs": "Containers",
      "Composants": "Components",
      "Dynamique": "Dynamic",
      "Personne": "Person",
      "Personne externe": "External person",
      "Système": "System",
      "Système externe": "External system",
      "Base de données système": "System database",
      "Conteneur": "Container",
      "Base de données conteneur": "Container database",
      "Composant": "Component",

      /* Types expérimentaux et documents textuels */
      "Treemap": "Treemap",
      "Architecture": "Architecture",
      "Ishikawa": "Ishikawa",
      "Cas d'utilisation": "Use cases",
      "Event Modeling": "Event Modeling",
      "Arborescence": "Tree view",
      "Railroad (IR)": "Railroad (IR)",
      "Railroad EBNF": "Railroad EBNF",
      "Railroad ABNF": "Railroad ABNF",
      "Railroad PEG": "Railroad PEG",
      "Une valeur par axe pour chaque courbe. Les axes deviennent les branches du radar.":
        "One value per axis for each curve. Axes become the spokes of the radar.",
      "Une feuille porte une valeur, une section n'en porte pas : le parent se choisit par identifiant.":
        "A leaf carries a value, a section does not: the parent is chosen by identifier.",
      "Groupes et services, puis les liens : chaque extrémité indique le côté par lequel sort le trait.":
        "Groups and services, then links: each end names the side the line leaves from.",
      "Le problème en tête, puis les causes : une cause dont le parent est vide ouvre une branche.":
        "The problem first, then the causes: a cause with no parent starts a branch.",
      "Déclarez les acteurs et les cas, puis reliez-les. Une frontière commune regroupe les cas.":
        "Declare actors and use cases, then link them. A shared boundary groups the cases.",
      "Chaque ligne porte un numéro : précisez sa nature et, au besoin, la ligne qu'elle pointe.":
        "Each line has a number: set its kind and, if needed, the line it points to.",
      "Déclarez les ensembles, puis les intersections : chacune réunit au moins deux ensembles.":
        "Declare the sets, then the overlaps: each joins at least two sets.",
      "Une entrée par ligne : le parent se choisit par identifiant, la racine n'en a pas.":
        "One entry per line: the parent is chosen by identifier, the root has none.",
      "Visibilité de 0 (bas) à 1 (haut), maturité de 0 (gauche) à 1 (droite).":
        "Visibility from 0 (bottom) to 1 (top), maturity from 0 (left) to 1 (right).",
      "Répartissez les éléments par domaine, puis décrivez les transitions d'un domaine à l'autre.":
        "Sort items by domain, then describe the transitions between domains.",
      "Syntaxe ZenUML : déclarez les participants, puis leurs messages dans l'ordre de lecture.":
        "ZenUML syntax: declare participants, then their messages in reading order.",
      "Grammaire écrite telle quelle, sans le mot-clé du diagramme : une règle par ligne, terminée par un point-virgule.":
        "Grammar written as is, without the diagram keyword: one rule per line, ending with a semicolon.",
      "EBNF au format W3C : chaînes entre guillemets, alternatives séparées par une barre verticale.":
        "W3C-style EBNF: quoted strings, alternatives separated by a vertical bar.",
      "ABNF : éléments optionnels entre crochets, répétitions avec * et /.":
        "ABNF: optional elements in brackets, repetition with * and /.",
      "PEG : choix ordonné avec /, règles écrites sous la forme Nom <- définition ;.":
        "PEG: ordered choice with /, rules written as Name <- definition ;.",
      "Document JSON complet, sans le mot-clé : le serveur vérifie qu'il est analysable.":
        "Complete JSON document, without the keyword: the server checks that it parses.",
      "Document YAML complet, sans le mot-clé : indentez avec des espaces, jamais de tabulation.":
        "Complete YAML document, without the keyword: indent with spaces, never tabs.",
      "Axes": "Axes",
      "Courbes": "Curves",
      "Nœuds": "Nodes",
      "Groupes": "Groups",
      "Services": "Services",
      "Causes": "Causes",
      "Acteurs": "Actors",
      "Lignes": "Lines",
      "Ensembles": "Sets",
      "Intersections": "Overlaps",
      "Entrées": "Entries",
      "Composantes": "Components",
      "Évolutions": "Evolutions",
      "Transitions": "Transitions",
      "Messages": "Messages",
      "Ajouter un axe": "Add an axis",
      "Ajouter une courbe": "Add a curve",
      "Ajouter un groupe": "Add a group",
      "Ajouter un service": "Add a service",
      "Ajouter une cause": "Add a cause",
      "Ajouter un acteur": "Add an actor",
      "Ajouter un cas": "Add a use case",
      "Ajouter une ligne": "Add a line",
      "Ajouter un ensemble": "Add a set",
      "Ajouter une intersection": "Add an overlap",
      "Ajouter une entrée": "Add an entry",
      "Ajouter une composante": "Add a component",
      "Ajouter une évolution": "Add an evolution",
      "Ajouter une transition": "Add a transition",
      "Ajouter un message": "Add a message",
      "Parent (identifiant)": "Parent (identifier)",
      "Valeur (feuille)": "Value (leaf)",
      "Icône": "Icon",
      "Groupe (identifiant)": "Group (identifier)",
      "Côté de sortie": "Exit side",
      "Côté d'arrivée": "Entry side",
      "Frontière de système": "System boundary",
      "Pointe vers le numéro": "Points to number",
      "Ensembles (séparés par une virgule)": "Sets (comma-separated)",
      "Visibilité (0-1)": "Visibility (0-1)",
      "Maturité (0-1)": "Maturity (0-1)",
      "Ancrage": "Anchor",
      "Composante (identifiant)": "Component (identifier)",
      "Maturité cible (0-1)": "Target maturity (0-1)",
      "Domaine": "Domain",
      "Domaine de départ": "Source domain",
      "Domaine d'arrivée": "Target domain",
      "Problème étudié": "Problem studied",
      "Grammaire": "Grammar",
      "Valeur maximale": "Maximum value",
      "Valeur minimale": "Minimum value",
      "Graduations": "Ticks",
      "Grille": "Grid",
      "Afficher la légende": "Show legend",
      "Cercles": "Circles",
      "Polygone": "Polygon",
      "Droite": "Right",
      "Gauche": "Left",
      "Haut": "Top",
      "Bas": "Bottom",
      "Écran": "Screen",
      "Commande": "Command",
      "Vue de lecture": "Read model",
      "Processeur": "Processor",
      "Complexe": "Complex",
      "Compliqué": "Complicated",
      "Clair": "Clear",
      "Chaotique": "Chaotic"
    }
  };

  let current = FALLBACK;
  const listeners = [];

  function languageByCode(code) {
    for (let index = 0; index < LANGUAGES.length; index += 1) {
      if (LANGUAGES[index].code === code) {
        return LANGUAGES[index];
      }
    }
    return null;
  }

  /** Ramène « en-GB » ou « EN » au code proposé, ou null si la langue manque. */
  function normalise(code) {
    const base = String(code || "")
      .toLowerCase()
      .split(/[-_]/)[0];
    return languageByCode(base) ? base : null;
  }

  function storedLanguage() {
    try {
      return normalise(window.localStorage.getItem(STORAGE_KEY));
    } catch (error) {
      // Stockage refusé (navigation privée, cookies bloqués) : on se rabat sur
      // la langue du navigateur sans casser la page.
      return null;
    }
  }

  function remember(code) {
    try {
      window.localStorage.setItem(STORAGE_KEY, code);
    } catch (error) {
      // Sans mémorisation, le choix vaut pour la page en cours seulement.
    }
  }

  /** Langue de la machine, telle que le navigateur l'annonce. */
  function machineLanguage() {
    const candidates =
      navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language];
    for (let index = 0; index < candidates.length; index += 1) {
      const code = normalise(candidates[index]);
      if (code) {
        return code;
      }
    }
    return FALLBACK;
  }

  /** Traduit un texte source ; un texte inconnu est renvoyé tel quel. */
  function t(text) {
    if (!text) {
      return text;
    }
    const dictionary = TRANSLATIONS[current];
    return (dictionary && dictionary[text]) || text;
  }

  function language() {
    return current;
  }

  function locale() {
    const found = languageByCode(current);
    return found ? found.locale : "fr-FR";
  }

  /**
   * Traduit le balisage statique. Le texte français d'origine est mémorisé dans
   * l'élément : revenir au français ne dépend pas de la langue courante.
   */
  function applyAttribute(scope, selector, attribute, datasetKey) {
    scope.querySelectorAll(selector).forEach(function (element) {
      if (element.dataset[datasetKey] === undefined) {
        element.dataset[datasetKey] = element.getAttribute(attribute) || "";
      }
      element.setAttribute(attribute, t(element.dataset[datasetKey]));
    });
  }

  function applyDom(root) {
    const scope = root || document;

    scope.querySelectorAll("[data-i18n]").forEach(function (element) {
      if (element.dataset.i18nSource === undefined) {
        element.dataset.i18nSource = element.textContent.trim();
      }
      element.textContent = t(element.dataset.i18nSource);
    });

    applyAttribute(scope, "[data-i18n-placeholder]", "placeholder", "i18nPlaceholder");
    applyAttribute(scope, "[data-i18n-label]", "aria-label", "i18nLabel");
    applyAttribute(scope, "[data-i18n-title]", "title", "i18nTitle");
    applyAttribute(scope, "[data-i18n-content]", "content", "i18nContent");
  }

  /** Remplit les sélecteurs de langue : chaque langue garde son nom d'origine. */
  function fillSelectors() {
    document.querySelectorAll("[data-language-select]").forEach(function (element) {
      if (!element.options.length) {
        LANGUAGES.forEach(function (item) {
          const option = document.createElement("option");
          option.value = item.code;
          option.textContent = item.label;
          element.appendChild(option);
        });
      }
      element.value = current;
    });
  }

  function setLanguage(code) {
    const next = normalise(code) || FALLBACK;
    if (next === current) {
      return;
    }
    current = next;
    remember(current);
    document.documentElement.lang = current;
    applyDom(document);
    fillSelectors();
    listeners.forEach(function (listener) {
      listener(current);
    });
  }

  /** Prévient l'éditeur ou la page d'état qu'il faut réafficher ses textes. */
  function onLanguageChange(listener) {
    listeners.push(listener);
  }

  function init() {
    current = storedLanguage() || machineLanguage();
    document.documentElement.lang = current;
    applyDom(document);
    fillSelectors();
    document.querySelectorAll("[data-language-select]").forEach(function (element) {
      element.addEventListener("change", function () {
        setLanguage(element.value);
      });
    });
  }

  namespace.t = t;
  namespace.language = language;
  namespace.locale = locale;
  namespace.languages = LANGUAGES;
  namespace.setLanguage = setLanguage;
  namespace.onLanguageChange = onLanguageChange;

  init();
})(window.MermaidEditor);
