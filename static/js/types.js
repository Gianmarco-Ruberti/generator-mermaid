// Description des types de diagrammes supportés : libellés, champs de saisie
// et exemple affiché au premier chargement.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  const SHAPES = [
    ["rectangle", "Rectangle"],
    ["round", "Arrondi"],
    ["stadium", "Stade"],
    ["subroutine", "Sous-programme"],
    ["cylinder", "Base de données"],
    ["circle", "Cercle"],
    ["rhombus", "Losange"],
    ["hexagon", "Hexagone"],
    ["parallelogram", "Parallélogramme"],
    ["trapezoid", "Trapèze"],
    ["double_circle", "Double cercle"]
  ];

  const EDGE_STYLES = [
    ["arrow", "Flèche"],
    ["open", "Trait simple"],
    ["dotted_arrow", "Flèche pointillée"],
    ["dotted", "Pointillés"],
    ["thick_arrow", "Flèche épaisse"],
    ["thick", "Trait épais"]
  ];

  const MESSAGE_STYLES = [
    ["solid_arrow", "Flèche pleine"],
    ["dotted_arrow", "Flèche pointillée"],
    ["solid_line", "Trait plein"],
    ["dotted_line", "Trait pointillé"],
    ["cross", "Croix"],
    ["dotted_cross", "Croix pointillée"],
    ["open_arrow", "Pointe ouverte"],
    ["dotted_open", "Pointe ouverte pointillée"]
  ];

  const NOTE_PLACEMENTS = [
    ["over", "Au-dessus"],
    ["left_of", "À gauche"],
    ["right_of", "À droite"]
  ];

  const CARDINALITIES = [
    ["one", "Exactement un"],
    ["zero_or_one", "Zéro ou un"],
    ["one_or_many", "Un ou plusieurs"],
    ["zero_or_many", "Zéro ou plusieurs"]
  ];

  const COMMIT_STYLES = [
    ["normal", "Normal"],
    ["highlight", "Mis en avant"],
    ["reverse", "Inversé"]
  ];

  const nodes = (items) => items;

  const types = {
    flowchart: {
      label: "Organigramme",
      mode: "graph",
      hint: "Double-cliquez sur le plan pour ajouter un nœud, puis glissez depuis le point bleu pour le relier.",
      nodeFields: [{ key: "shape", label: "Forme", type: "select", options: SHAPES }],
      edgeFields: [{ key: "style", label: "Style du lien", type: "select", options: EDGE_STYLES }],
      defaults: {
        direction: "TD",
        nodes: [
          { id: "n1", label: "Commande reçue", extra: { shape: "round" } },
          { id: "n2", label: "Stock disponible ?", extra: { shape: "rhombus" } },
          { id: "n3", label: "Expédition", extra: { shape: "rectangle" } },
          { id: "n4", label: "Rupture de stock", extra: { shape: "rectangle" } }
        ],
        edges: [
          { from: "n1", to: "n2", label: "", extra: { style: "arrow" } },
          { from: "n2", to: "n3", label: "oui", extra: { style: "arrow" } },
          { from: "n2", to: "n4", label: "non", extra: { style: "dotted_arrow" } }
        ]
      }
    },

    state: {
      label: "Diagramme d'états",
      mode: "graph",
      hint: "Reliez les états entre eux. Ajoutez un état de début et un état de fin depuis l'inspecteur.",
      nodeFields: [
        {
          key: "kind",
          label: "Nature",
          type: "select",
          options: [["normal", "État"], ["start", "Début [*]"], ["end", "Fin [*]"]]
        }
      ],
      edgeFields: [],
      defaults: {
        direction: "TD",
        nodes: [
          { id: "debut", label: "", extra: { kind: "start" } },
          { id: "attente", label: "En attente", extra: { kind: "normal" } },
          { id: "payee", label: "Payée", extra: { kind: "normal" } },
          { id: "fin", label: "", extra: { kind: "end" } }
        ],
        edges: [
          { from: "debut", to: "attente", label: "", extra: {} },
          { from: "attente", to: "payee", label: "paiement validé", extra: {} },
          { from: "payee", to: "fin", label: "", extra: {} }
        ]
      }
    },

    class: {
      label: "Diagramme de classes",
      mode: "graph",
      hint: "Le libellé du nœud est le nom de la classe ; les membres se saisissent dans l'inspecteur, un par ligne.",
      nodeFields: [
        {
          key: "members",
          label: "Membres (un par ligne)",
          type: "textarea",
          placeholder: "+String nom\n+seDeplacer() void"
        }
      ],
      edgeFields: [
        {
          key: "kind",
          label: "Relation",
          type: "select",
          options: [
            ["association", "Association"],
            ["inheritance", "Héritage"],
            ["composition", "Composition"],
            ["aggregation", "Agrégation"],
            ["dependency", "Dépendance"],
            ["realization", "Réalisation"],
            ["link", "Lien"]
          ]
        },
        { key: "from_cardinality", label: "Cardinalité (source)", type: "text" },
        { key: "to_cardinality", label: "Cardinalité (cible)", type: "text" }
      ],
      defaults: {
        direction: "TD",
        nodes: [
          { id: "Animal", label: "Animal", extra: { members: "+String nom\n+seDeplacer() void" } },
          { id: "Chien", label: "Chien", extra: { members: "+aboyer() void" } }
        ],
        edges: [
          {
            from: "Animal",
            to: "Chien",
            label: "hérite",
            extra: { kind: "inheritance", from_cardinality: "", to_cardinality: "" }
          }
        ]
      }
    },

    er: {
      label: "Entité-association",
      mode: "graph",
      hint: "Le libellé du nœud est le nom de l'entité ; les attributs se saisissent dans l'inspecteur (ex. « string email PK »).",
      nodeFields: [
        {
          key: "attributes",
          label: "Attributs (un par ligne)",
          type: "textarea",
          placeholder: "string email PK\nstring nom"
        }
      ],
      edgeFields: [
        { key: "from_side", label: "Cardinalité (source)", type: "select", options: CARDINALITIES },
        { key: "to_side", label: "Cardinalité (cible)", type: "select", options: CARDINALITIES },
        { key: "identifying", label: "Relation identifiante", type: "bool" }
      ],
      defaults: {
        direction: "TD",
        nodes: [
          { id: "CLIENT", label: "CLIENT", extra: { attributes: "string email PK\nstring nom" } },
          { id: "COMMANDE", label: "COMMANDE", extra: { attributes: "int numero PK\ndate creee_le" } }
        ],
        edges: [
          {
            from: "CLIENT",
            to: "COMMANDE",
            label: "passe",
            extra: {
              from_side: "one",
              to_side: "zero_or_many",
              identifying: true
            }
          }
        ]
      }
    },

    mindmap: {
      label: "Carte mentale",
      mode: "graph",
      mindmap: true,
      hint: "Une seule racine : reliez chaque idée à son parent. Le plan se réorganise en arbre.",
      nodeFields: [],
      edgeFields: [],
      defaults: {
        direction: "LR",
        nodes: [
          { id: "racine", label: "Projet", extra: {} },
          { id: "idees", label: "Idées", extra: {} },
          { id: "planning", label: "Planning", extra: {} },
          { id: "api", label: "API", extra: {} }
        ],
        edges: [
          { from: "racine", to: "idees", label: "", extra: {} },
          { from: "racine", to: "planning", label: "", extra: {} },
          { from: "idees", to: "api", label: "", extra: {} }
        ]
      }
    },

    sequence: {
      label: "Diagramme de séquence",
      mode: "table",
      hint: "Déclarez les participants, puis ajoutez messages et notes dans l'ordre de lecture.",
      header: [{ key: "autonumber", label: "Numéroter les messages", type: "bool", default: true }],
      sections: [
        {
          key: "participants",
          title: "Participants",
          addLabel: "Ajouter un participant",
          fields: [
            { key: "id", label: "Identifiant", type: "text", placeholder: "client" },
            { key: "label", label: "Libellé affiché", type: "text" },
            { key: "kind", label: "Rôle", type: "select", options: [["participant", "Participant"], ["actor", "Acteur"]] }
          ],
          defaults: { id: "", label: "", kind: "participant" }
        },
        {
          key: "items",
          title: "Messages et notes",
          addLabel: "Ajouter un échange",
          variantKey: "kind",
          variants: {
            message: {
              label: "Message",
              fields: [
                { key: "from", label: "De", type: "text" },
                { key: "to", label: "Vers", type: "text" },
                { key: "text", label: "Texte", type: "text" },
                { key: "style", label: "Flèche", type: "select", options: MESSAGE_STYLES }
              ],
              defaults: { from: "", to: "", text: "", style: "solid_arrow" }
            },
            note: {
              label: "Note",
              fields: [
                { key: "over", label: "Participants (séparés par une virgule)", type: "list" },
                { key: "text", label: "Texte", type: "text" },
                { key: "placement", label: "Position", type: "select", options: NOTE_PLACEMENTS }
              ],
              defaults: { over: [], text: "", placement: "over" }
            }
          },
          defaults: { kind: "message" }
        }
      ],
      defaults: {
        rows: {
          participants: [
            { id: "client", label: "Client", kind: "actor" },
            { id: "serveur", label: "Serveur", kind: "participant" }
          ],
          items: [
            { kind: "message", from: "client", to: "serveur", text: "Commander", style: "solid_arrow" },
            { kind: "note", over: ["serveur"], text: "Vérifier le stock", placement: "over" },
            { kind: "message", from: "serveur", to: "client", text: "Confirmation", style: "dotted_arrow" }
          ]
        }
      }
    },

    gantt: {
      label: "Gantt",
      mode: "table",
      hint: "Les tâches consécutives d'une même section sont regroupées. Début : date ou « after identifiant ».",
      header: [
        { key: "title", label: "Titre", type: "text" },
        { key: "date_format", label: "Format de date", type: "text", default: "YYYY-MM-DD" }
      ],
      sections: [
        {
          key: "tasks",
          title: "Tâches",
          addLabel: "Ajouter une tâche",
          fields: [
            { key: "section", label: "Section", type: "text" },
            { key: "name", label: "Tâche", type: "text" },
            { key: "id", label: "Identifiant", type: "text" },
            { key: "start", label: "Début", type: "text", placeholder: "2026-01-05" },
            { key: "duration", label: "Durée", type: "text", placeholder: "10d" },
            { key: "milestone", label: "Jalon", type: "bool" }
          ],
          defaults: { section: "", name: "", id: "", start: "", duration: "", milestone: false }
        }
      ],
      defaults: {
        header: { title: "Lancement du projet", date_format: "YYYY-MM-DD" },
        rows: {
          tasks: [
            { section: "Conception", name: "Cadrage", id: "cadrage", start: "2026-01-05", duration: "5d", milestone: false },
            { section: "Conception", name: "Maquettes", id: "maquettes", start: "after cadrage", duration: "10d", milestone: false },
            { section: "Réalisation", name: "Développement", id: "dev", start: "after maquettes", duration: "20d", milestone: false },
            { section: "Réalisation", name: "Mise en ligne", id: "live", start: "2026-02-20", duration: "", milestone: true }
          ]
        }
      }
    },

    pie: {
      label: "Camembert",
      mode: "table",
      hint: "Chaque part a un libellé et une valeur positive.",
      header: [
        { key: "title", label: "Titre", type: "text" },
        { key: "show_data", label: "Afficher les valeurs", type: "bool", default: true }
      ],
      sections: [
        {
          key: "slices",
          title: "Parts",
          addLabel: "Ajouter une part",
          fields: [
            { key: "label", label: "Libellé", type: "text" },
            { key: "value", label: "Valeur", type: "number" }
          ],
          defaults: { label: "", value: 10 }
        }
      ],
      defaults: {
        header: { title: "Canaux d'acquisition", show_data: true },
        rows: {
          slices: [
            { label: "Recherche", value: 42 },
            { label: "Réseaux sociaux", value: 28 },
            { label: "Direct", value: 30 }
          ]
        }
      }
    },

    journey: {
      label: "Parcours utilisateur",
      mode: "table",
      hint: "Note de satisfaction entre 0 et 5. Les étapes consécutives d'une même section sont regroupées.",
      header: [{ key: "title", label: "Titre", type: "text" }],
      sections: [
        {
          key: "steps",
          title: "Étapes",
          addLabel: "Ajouter une étape",
          fields: [
            { key: "section", label: "Section", type: "text" },
            { key: "name", label: "Étape", type: "text" },
            { key: "score", label: "Satisfaction (0-5)", type: "number" },
            { key: "actors", label: "Acteurs (séparés par une virgule)", type: "list" }
          ],
          defaults: { section: "", name: "", score: 3, actors: [] }
        }
      ],
      defaults: {
        header: { title: "Parcours d'achat" },
        rows: {
          steps: [
            { section: "Découverte", name: "Voir la fiche produit", score: 4, actors: ["Client"] },
            { section: "Commande", name: "Payer", score: 3, actors: ["Client"] },
            { section: "Commande", name: "Recevoir la confirmation", score: 5, actors: ["Client", "Support"] }
          ]
        }
      }
    },

    timeline: {
      label: "Frise chronologique",
      mode: "table",
      hint: "Les événements consécutifs d'une même période sont affichés sur la même ligne.",
      header: [{ key: "title", label: "Titre", type: "text" }],
      sections: [
        {
          key: "entries",
          title: "Événements",
          addLabel: "Ajouter un événement",
          fields: [
            { key: "period", label: "Période", type: "text" },
            { key: "event", label: "Événement", type: "text" }
          ],
          defaults: { period: "", event: "" }
        }
      ],
      defaults: {
        header: { title: "Historique du produit" },
        rows: {
          entries: [
            { period: "2023", event: "Première version" },
            { period: "2024", event: "Ouverture des comptes" },
            { period: "2024", event: "Application mobile" },
            { period: "2025", event: "Offre entreprise" }
          ]
        }
      }
    },

    gitgraph: {
      label: "GitGraph",
      mode: "table",
      hint: "Les opérations s'enchaînent de haut en bas : commit, branche, changement de branche, fusion.",
      sections: [
        {
          key: "items",
          title: "Opérations",
          addLabel: "Ajouter une opération",
          variantKey: "kind",
          variants: {
            commit: {
              label: "Commit",
              fields: [
                { key: "id", label: "Identifiant", type: "text" },
                { key: "message", label: "Message", type: "text" },
                { key: "tag", label: "Étiquette", type: "text" },
                { key: "style", label: "Style", type: "select", options: COMMIT_STYLES }
              ],
              defaults: { id: "", message: "", tag: "", style: "normal" }
            },
            branch: {
              label: "Branche",
              fields: [{ key: "name", label: "Nom", type: "text" }],
              defaults: { name: "" }
            },
            checkout: {
              label: "Changer de branche",
              fields: [{ key: "name", label: "Nom", type: "text" }],
              defaults: { name: "" }
            },
            merge: {
              label: "Fusion",
              fields: [
                { key: "branch", label: "Branche fusionnée", type: "text" },
                { key: "id", label: "Identifiant", type: "text" },
                { key: "tag", label: "Étiquette", type: "text" },
                { key: "style", label: "Style", type: "select", options: COMMIT_STYLES }
              ],
              defaults: { branch: "", id: "", tag: "", style: "normal" }
            }
          },
          defaults: { kind: "commit" }
        }
      ],
      defaults: {
        rows: {
          items: [
            { kind: "commit", id: "1", message: "Initialisation", tag: "v0.1", style: "highlight" },
            { kind: "branch", name: "develop" },
            { kind: "checkout", name: "develop" },
            { kind: "commit", id: "2", message: "Ajout de l'éditeur", tag: "", style: "normal" },
            { kind: "checkout", name: "main" },
            { kind: "merge", branch: "develop", id: "3", tag: "v1.0", style: "normal" }
          ]
        }
      }
    },

    quadrant: {
      label: "Quadrant",
      mode: "table",
      hint: "Les coordonnées vont de 0 à 1 : 0 en bas à gauche, 1 en haut à droite.",
      header: [
        { key: "title", label: "Titre", type: "text" },
        { key: "x_axis.low", label: "Axe x (minimum)", type: "text", default: "Faible" },
        { key: "x_axis.high", label: "Axe x (maximum)", type: "text", default: "Élevé" },
        { key: "y_axis.low", label: "Axe y (minimum)", type: "text", default: "Faible" },
        { key: "y_axis.high", label: "Axe y (maximum)", type: "text", default: "Élevé" },
        { key: "quadrants", label: "Quadrants 1 à 4 (séparés par une virgule)", type: "list" }
      ],
      sections: [
        {
          key: "points",
          title: "Points",
          addLabel: "Ajouter un point",
          fields: [
            { key: "label", label: "Libellé", type: "text" },
            { key: "x", label: "x (0-1)", type: "number" },
            { key: "y", label: "y (0-1)", type: "number" }
          ],
          defaults: { label: "", x: 0.5, y: 0.5 }
        }
      ],
      defaults: {
        header: {
          title: "Priorisation produit",
          "x_axis.low": "Faible portée",
          "x_axis.high": "Forte portée",
          "y_axis.low": "Faible valeur",
          "y_axis.high": "Forte valeur",
          quadrants: ["À développer", "Quick wins", "À surveiller", "À abandonner"]
        },
        rows: {
          points: [
            { label: "Mode sombre", x: 0.3, y: 0.4 },
            { label: "Recherche avancée", x: 0.75, y: 0.8 }
          ]
        }
      }
    },

    xychart: {
      label: "Graphique XY",
      mode: "table",
      hint: "Chaque série doit contenir autant de valeurs que l'axe x.",
      header: [
        { key: "title", label: "Titre", type: "text" },
        { key: "x_axis", label: "Axe x (séparé par une virgule)", type: "list" },
        { key: "y_axis.label", label: "Libellé de l'axe y", type: "text" },
        { key: "y_axis.min", label: "Axe y minimum", type: "number", default: 0 },
        { key: "y_axis.max", label: "Axe y maximum", type: "number", default: 100 }
      ],
      sections: [
        {
          key: "series",
          title: "Séries",
          addLabel: "Ajouter une série",
          fields: [
            { key: "name", label: "Nom", type: "text" },
            { key: "kind", label: "Type", type: "select", options: [["bar", "Barres"], ["line", "Ligne"]] },
            { key: "values", label: "Valeurs (séparées par une virgule)", type: "list" }
          ],
          defaults: { name: "", kind: "bar", values: [] }
        }
      ],
      defaults: {
        header: {
          title: "Ventes mensuelles",
          x_axis: ["jan", "fev", "mar", "avr"],
          "y_axis.label": "Commandes",
          "y_axis.min": 0,
          "y_axis.max": 30
        },
        rows: {
          series: [
            { name: "2025", kind: "bar", values: [12, 19, 14, 22] },
            { name: "2026", kind: "line", values: [10, 15, 18, 21] }
          ]
        }
      }
    },

    sankey: {
      label: "Sankey",
      mode: "table",
      hint: "Chaque lien relie une source à une cible avec un débit strictement positif.",
      sections: [
        {
          key: "links",
          title: "Flux",
          addLabel: "Ajouter un flux",
          fields: [
            { key: "source", label: "Source", type: "text" },
            { key: "target", label: "Cible", type: "text" },
            { key: "value", label: "Valeur", type: "number" }
          ],
          defaults: { source: "", target: "", value: 10 }
        }
      ],
      defaults: {
        rows: {
          links: [
            { source: "Visiteurs", target: "Inscriptions", value: 1200 },
            { source: "Inscriptions", target: "Actifs", value: 420 },
            { source: "Actifs", target: "Abonnés", value: 130 }
          ]
        }
      }
    },

    packet: {
      label: "Paquet réseau",
      mode: "table",
      hint: "Chaque champ occupe une plage de bits, par exemple 0-15.",
      header: [{ key: "title", label: "Titre", type: "text" }],
      sections: [
        {
          key: "fields",
          title: "Champs",
          addLabel: "Ajouter un champ",
          fields: [
            { key: "start", label: "Bit de début", type: "number" },
            { key: "end", label: "Bit de fin", type: "number" },
            { key: "label", label: "Libellé", type: "text" }
          ],
          defaults: { start: 0, end: 15, label: "" }
        }
      ],
      defaults: {
        header: { title: "En-tête TCP simplifié" },
        rows: {
          fields: [
            { start: 0, end: 15, label: "Port source" },
            { start: 16, end: 31, label: "Port destination" },
            { start: 32, end: 63, label: "Numéro de séquence" }
          ]
        }
      }
    },

    kanban: {
      label: "Kanban",
      mode: "table",
      hint: "Les cartes consécutives d'une même colonne sont regroupées.",
      sections: [
        {
          key: "tasks",
          title: "Cartes",
          addLabel: "Ajouter une carte",
          fields: [
            { key: "column", label: "Colonne", type: "text" },
            { key: "id", label: "Identifiant", type: "text" },
            { key: "label", label: "Carte", type: "text" },
            { key: "assigned", label: "Assignée à", type: "text" }
          ],
          defaults: { column: "", id: "", label: "", assigned: "" }
        }
      ],
      defaults: {
        rows: {
          tasks: [
            { column: "À faire", id: "cahier", label: "Rédiger le cahier des charges", assigned: "Camille" },
            { column: "À faire", id: "hebergement", label: "Choisir l'hébergement", assigned: "" },
            { column: "En cours", id: "editeur", label: "Intégrer l'éditeur", assigned: "Alex" },
            { column: "Terminé", id: "ci", label: "Mettre en place le CI", assigned: "Alex" }
          ]
        }
      }
    },

    block: {
      label: "Diagramme de blocs",
      mode: "table",
      hint: "La largeur d'un bloc s'exprime en nombre de colonnes.",
      header: [{ key: "columns", label: "Colonnes", type: "number", default: 3 }],
      sections: [
        {
          key: "nodes",
          title: "Blocs",
          addLabel: "Ajouter un bloc",
          fields: [
            { key: "id", label: "Identifiant", type: "text" },
            { key: "label", label: "Libellé", type: "text" },
            { key: "width", label: "Largeur", type: "number", default: 1 }
          ],
          defaults: { id: "", label: "", width: 1 }
        },
        {
          key: "edges",
          title: "Liens",
          addLabel: "Ajouter un lien",
          fields: [
            { key: "from", label: "Depuis", type: "text" },
            { key: "to", label: "Vers", type: "text" },
            { key: "label", label: "Libellé", type: "text" }
          ],
          defaults: { from: "", to: "", label: "" }
        }
      ],
      defaults: {
        header: { columns: 3 },
        rows: {
          nodes: [
            { id: "web", label: "Application web", width: 1 },
            { id: "api", label: "API", width: 1 },
            { id: "db", label: "Base de données", width: 1 }
          ],
          edges: [{ from: "web", to: "api", label: "HTTPS" }]
        }
      }
    },

    requirement: {
      label: "Exigences",
      mode: "table",
      hint: "Reliez un élément à une exigence (satisfait, vérifie, dérive…).",
      sections: [
        {
          key: "requirements",
          title: "Exigences",
          addLabel: "Ajouter une exigence",
          fields: [
            { key: "name", label: "Nom (identifiant)", type: "text" },
            { key: "id", label: "Numéro", type: "text" },
            { key: "text", label: "Description", type: "textarea" },
            {
              key: "risk",
              label: "Risque",
              type: "select",
              options: [["low", "Faible"], ["medium", "Moyen"], ["high", "Élevé"]]
            },
            {
              key: "verify",
              label: "Vérification",
              type: "select",
              options: [
                ["analysis", "Analyse"],
                ["inspection", "Inspection"],
                ["test", "Test"],
                ["demonstration", "Démonstration"]
              ]
            }
          ],
          defaults: { name: "", id: "", text: "", risk: "medium", verify: "test" }
        },
        {
          key: "elements",
          title: "Éléments",
          addLabel: "Ajouter un élément",
          fields: [
            { key: "name", label: "Nom (identifiant)", type: "text" },
            {
              key: "kind",
              label: "Type",
              type: "select",
              options: [
                ["simulation", "Simulation"],
                ["diagram", "Diagramme"],
                ["document", "Document"],
                ["analysis", "Analyse"]
              ]
            }
          ],
          defaults: { name: "", kind: "simulation" }
        },
        {
          key: "relations",
          title: "Relations",
          addLabel: "Ajouter une relation",
          fields: [
            { key: "from", label: "Depuis", type: "text" },
            { key: "to", label: "Vers", type: "text" },
            {
              key: "kind",
              label: "Type",
              type: "select",
              options: [
                ["satisfies", "Satisfait"],
                ["verifies", "Vérifie"],
                ["derives", "Dérive"],
                ["refines", "Affine"],
                ["traces", "Trace"],
                ["contains", "Contient"],
                ["copies", "Copie"]
              ]
            }
          ],
          defaults: { from: "", to: "", kind: "satisfies" }
        }
      ],
      defaults: {
        rows: {
          requirements: [
            { name: "connexion", id: "1", text: "L'utilisateur peut se connecter.", risk: "high", verify: "test" },
            { name: "hors_ligne", id: "2", text: "Le site reste lisible sans JavaScript.", risk: "low", verify: "inspection" }
          ],
          elements: [{ name: "module_auth", kind: "simulation" }],
          relations: [{ from: "module_auth", to: "connexion", kind: "satisfies" }]
        }
      }
    },

    c4: {
      label: "C4",
      mode: "table",
      hint: "Contexte, conteneurs ou composants : décrivez les personnes et les systèmes puis leurs relations.",
      header: [
        {
          key: "variant",
          label: "Niveau",
          type: "select",
          options: [
            ["context", "Contexte"],
            ["container", "Conteneurs"],
            ["component", "Composants"],
            ["dynamic", "Dynamique"]
          ],
          default: "context"
        },
        { key: "title", label: "Titre", type: "text" }
      ],
      sections: [
        {
          key: "elements",
          title: "Éléments",
          addLabel: "Ajouter un élément",
          fields: [
            { key: "alias", label: "Alias (identifiant)", type: "text" },
            { key: "label", label: "Libellé", type: "text" },
            {
              key: "kind",
              label: "Type",
              type: "select",
              options: [
                ["person", "Personne"],
                ["person_ext", "Personne externe"],
                ["system", "Système"],
                ["system_ext", "Système externe"],
                ["system_db", "Base de données système"],
                ["container", "Conteneur"],
                ["container_db", "Base de données conteneur"],
                ["component", "Composant"]
              ]
            },
            { key: "technology", label: "Technologie", type: "text" },
            { key: "description", label: "Description", type: "text" }
          ],
          defaults: { alias: "", label: "", kind: "system", technology: "", description: "" }
        },
        {
          key: "relations",
          title: "Relations",
          addLabel: "Ajouter une relation",
          fields: [
            { key: "from", label: "Depuis", type: "text" },
            { key: "to", label: "Vers", type: "text" },
            { key: "label", label: "Libellé", type: "text" },
            { key: "technology", label: "Technologie", type: "text" }
          ],
          defaults: { from: "", to: "", label: "", technology: "" }
        }
      ],
      defaults: {
        header: { variant: "context", title: "Système de réservation" },
        rows: {
          elements: [
            {
              alias: "client",
              label: "Client",
              kind: "person",
              technology: "",
              description: "Réserve un séjour en ligne."
            },
            {
              alias: "reservation",
              label: "Système de réservation",
              kind: "system",
              technology: "",
              description: "Gère les disponibilités et les paiements."
            }
          ],
          relations: [
            { from: "client", to: "reservation", label: "Réserve via", technology: "HTTPS" }
          ]
        }
      }
    }
  };

  namespace.types = types;
  namespace.typeOrder = [
    "flowchart",
    "state",
    "class",
    "er",
    "mindmap",
    "sequence",
    "gantt",
    "pie",
    "journey",
    "timeline",
    "gitgraph",
    "quadrant",
    "xychart",
    "sankey",
    "packet",
    "kanban",
    "block",
    "requirement",
    "c4"
  ];
})(window.MermaidEditor);
