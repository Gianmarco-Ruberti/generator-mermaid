# Types de diagrammes

L'éditeur produit les 36 types ci-dessous. Chaque entrée donne l'identifiant
envoyé dans le champ `kind` (le même dans l'API et dans MCP), la saisie
proposée, les champs attendus et un exemple de code réellement généré à partir
des valeurs par défaut.

## Sommaire

| # | Type | `kind` | Saisie |
| --- | --- | --- | --- |
| 1 | Organigramme | `flowchart` | plan |
| 2 | Diagramme d'états | `state` | plan |
| 3 | Diagramme de classes | `class` | plan |
| 4 | Entité-association | `er` | plan |
| 5 | Carte mentale | `mindmap` | plan |
| 6 | Diagramme de séquence | `sequence` | formulaire |
| 7 | Gantt | `gantt` | formulaire |
| 8 | Camembert | `pie` | formulaire |
| 9 | Parcours utilisateur | `journey` | formulaire |
| 10 | Frise chronologique | `timeline` | formulaire |
| 11 | GitGraph | `gitgraph` | formulaire |
| 12 | Quadrant | `quadrant` | formulaire |
| 13 | Graphique XY | `xychart` | formulaire |
| 14 | Sankey | `sankey` | formulaire |
| 15 | Paquet réseau | `packet` | formulaire |
| 16 | Kanban | `kanban` | formulaire |
| 17 | Diagramme de blocs | `block` | formulaire |
| 18 | Exigences | `requirement` | formulaire |
| 19 | C4 | `c4` | formulaire |
| 20 | Radar | `radar` | formulaire |
| 21 | Treemap | `treemap` | formulaire |
| 22 | Architecture | `architecture` | formulaire |
| 23 | Ishikawa | `ishikawa` | formulaire |
| 24 | Cas d'utilisation | `usecase` | formulaire |
| 25 | Event Modeling | `eventmodeling` | formulaire |
| 26 | Venn | `venn` | formulaire |
| 27 | Arborescence | `treeview` | formulaire |
| 28 | Wardley | `wardley` | formulaire |
| 29 | Cynefin | `cynefin` | formulaire |
| 30 | ZenUML | `zenuml` | formulaire |
| 31 | Railroad (IR) | `railroad` | document |
| 32 | Railroad EBNF | `railroad_ebnf` | document |
| 33 | Railroad ABNF | `railroad_abnf` | document |
| 34 | Railroad PEG | `railroad_peg` | document |
| 35 | JSON | `json` | document |
| 36 | YAML | `yaml` | document |

## Diagrammes orientés (plan interactif)

Ces cinq types partagent la même charge utile :

```json
{
  "kind": "flowchart",
  "direction": "TD",
  "nodes": [{ "id": "a", "label": "Début" }],
  "edges": [{ "from": "a", "to": "b", "label": "oui" }]
}
```

`direction` vaut `TD`, `BT`, `LR` ou `RL`. Les champs propres au type sont
ajoutés dans chaque nœud ou lien (voir plus bas). La position des nœuds sur le
plan reste dans le navigateur et n'est jamais envoyée.

### Organigramme — `flowchart`

- **Nœud** : `shape` (Forme) — `rectangle`, `round`, `stadium`, `subroutine`,
  `cylinder`, `circle`, `rhombus`, `hexagon`, `parallelogram`, `trapezoid`,
  `double_circle`.
- **Lien** : `style` (Style du lien) — `arrow`, `open`, `dotted_arrow`,
  `dotted`, `thick_arrow`, `thick`.

```text
flowchart TD
n1("Commande reçue")
n2{"Stock disponible ?"}
n3["Expédition"]
n4["Rupture de stock"]
n1 --> n2
n2 -->|"oui"| n3
n2 -.->|"non"| n4
```

### Diagramme d'états — `state`

- **Nœud** : `kind` (Nature) — `normal`, `start`, `end`. Un nœud `start` ou
  `end` n'a pas de libellé et devient `[*]`.

```text
stateDiagram-v2
state "En attente" as attente
state "Payée" as payee
[*] --> attente
attente --> payee : paiement validé
payee --> [*]
```

### Diagramme de classes — `class`

- **Nœud** : `members` (Membres, un par ligne).
- **Lien** : `kind` (Relation) — `association`, `inheritance`, `composition`,
  `aggregation`, `dependency`, `realization`, `link` —, `from_cardinality`,
  `to_cardinality`.

Le libellé du nœud devient le nom de la classe ; les liens sont résolus par nom.

```text
classDiagram
class Animal {
  +String nom
  +seDeplacer() void
}
class Chien {
  +aboyer() void
}
Animal <|-- Chien : hérite
```

### Entité-association — `er`

- **Entité** : `attributes` (Attributs, un par ligne, format Mermaid
  `type nom PK`).
- **Relation** : `from_side`, `to_side` (cardinalités) — `one`, `zero_or_one`,
  `one_or_many`, `zero_or_many` — et `identifying` (Relation identifiante).

```text
erDiagram
  CLIENT {
    string email PK
    string nom
  }
  COMMANDE {
    int numero PK
    date creee_le
  }
  CLIENT ||--o{ COMMANDE : passe
```

### Carte mentale — `mindmap`

- Pas de champ propre. Chaque nœud a un `parent` ; une seule racine est
  attendue, l'arbre est réorganisé automatiquement.

```text
mindmap
  racine(("Projet"))
    idees["Idées"]
      api["API"]
    planning["Planning"]
```

## Diagrammes à formulaire

### Diagramme de séquence — `sequence`

Réglages : `autonumber` (Numéroter les messages).
Section **Participants** : `id`, `label`, `kind` (`participant`, `actor`).
Section **Messages et notes**, deux variantes :

- `message` : `from`, `to`, `text`, `style` (`solid_arrow`, `dotted_arrow`,
  `solid_line`, `dotted_line`, `cross`, `dotted_cross`, `open_arrow`,
  `dotted_open`) ;
- `note` : `over` (liste), `text`, `placement` (`over`, `left_of`, `right_of`).

```text
sequenceDiagram
  autonumber
  actor client as Client
  participant serveur as Serveur
  client->>serveur: Commander
  Note over serveur: Vérifier le stock
  serveur-->>client: Confirmation
```

### Gantt — `gantt`

Réglages : `title`, `date_format`.
Section **Tâches** : `section`, `name`, `id`, `start` (date ou
`after <id>`), `duration` (`10d`, `2w`…), `milestone`. Les tâches consécutives
d'une même section sont regroupées.

```text
gantt
  title Lancement du projet
  dateFormat YYYY-MM-DD
  section Conception
  Cadrage :cadrage, 2026-01-05, 5d
  Maquettes :maquettes, after cadrage, 10d
  section Réalisation
  Développement :dev, after maquettes, 20d
  Mise en ligne :milestone, live, 2026-02-20
```

### Camembert — `pie`

Réglages : `title`, `show_data`.
Section **Parts** : `label`, `value` (nombre positif).

```text
pie showData title Canaux d'acquisition
  "Recherche": 42
  "Réseaux sociaux": 28
  "Direct": 30
```

### Parcours utilisateur — `journey`

Réglage : `title`.
Section **Étapes** : `section`, `name`, `score` (0 à 5), `actors` (liste).

```text
journey
  title Parcours d'achat
  section Découverte
    Voir la fiche produit: 4: Client
  section Commande
    Payer: 3: Client
    Recevoir la confirmation: 5: Client, Support
```

### Frise chronologique — `timeline`

Réglage : `title`.
Section **Événements** : `period`, `event`. Les événements consécutifs d'une
même période sont fusionnés sur une ligne.

```text
timeline
  title Historique du produit
  2023 : Première version
  2024 : Ouverture des comptes : Application mobile
  2025 : Offre entreprise
```

### GitGraph — `gitgraph`

Section **Opérations**, quatre variantes : `commit` (`id`, `message`, `tag`,
`style`), `branch` (`name`), `checkout` (`name`), `merge` (`branch`, `id`,
`tag`, `style`). `style` vaut `normal`, `highlight` ou `reverse`.

```text
gitGraph
  commit id: "1" msg: "Initialisation" tag: "v0.1" type: HIGHLIGHT
  branch develop
  checkout develop
  commit id: "2" msg: "Ajout de l'éditeur"
  checkout main
  merge develop id: "3" tag: "v1.0"
```

### Quadrant — `quadrant`

Réglages : `title`, `x_axis.low`, `x_axis.high`, `y_axis.low`, `y_axis.high`,
`quadrants` (quatre libellés).
Section **Points** : `label`, `x`, `y` (entre 0 et 1).

```text
quadrantChart
  title Priorisation produit
  x-axis Faible portée --> Forte portée
  y-axis Faible valeur --> Forte valeur
  quadrant-1 À développer
  quadrant-2 Quick wins
  quadrant-3 À surveiller
  quadrant-4 À abandonner
  Mode sombre: [0.3, 0.4]
  Recherche avancée: [0.75, 0.8]
```

### Graphique XY — `xychart`

Réglages : `title`, `x_axis` (liste), `y_axis.label`, `y_axis.min`,
`y_axis.max`.
Section **Séries** : `name`, `kind` (`bar`, `line`), `values` (liste). Chaque
série doit avoir autant de valeurs que l'axe x.

```text
xychart-beta
  title "Ventes mensuelles"
  x-axis [jan, fev, mar, avr]
  y-axis "Commandes" 0 --> 30
  bar "2025" [12, 19, 14, 22]
  line "2026" [10, 15, 18, 21]
```

### Sankey — `sankey`

Section **Flux** : `source`, `target`, `value` (strictement positive).

```text
sankey-beta
Visiteurs,Inscriptions,1200
Inscriptions,Actifs,420
Actifs,Abonnés,130
```

### Paquet réseau — `packet`

Réglage : `title`.
Section **Champs** : `start`, `end` (numéros de bits), `label`.

```text
packet-beta
  title En-tête TCP simplifié
  0-15: "Port source"
  16-31: "Port destination"
  32-63: "Numéro de séquence"
```

### Kanban — `kanban`

Section **Cartes** : `column`, `id` (facultatif, généré sinon), `label`,
`assigned`. Les cartes consécutives d'une même colonne sont regroupées.

```text
kanban
  À faire
    cahier[Rédiger le cahier des charges]@{ assigned: 'Camille' }
    hebergement[Choisir l'hébergement]
  En cours
    editeur[Intégrer l'éditeur]@{ assigned: 'Alex' }
  Terminé
    ci[Mettre en place le CI]@{ assigned: 'Alex' }
```

### Diagramme de blocs — `block`

Réglage : `columns` (1 à 12).
Section **Blocs** : `id`, `label`, `width`.
Section **Liens** : `from`, `to`, `label`.

```text
block-beta
  columns 3
  web["Application web"]
  api["API"]
  db["Base de données"]
  web-- "HTTPS" -->api
```

### Exigences — `requirement`

Section **Exigences** : `name`, `id`, `text`, `risk` (`low`, `medium`, `high`),
`verify` (`analysis`, `inspection`, `test`, `demonstration`).
Section **Éléments** : `name`, `kind` (`simulation`, `diagram`, `document`,
`analysis`).
Section **Relations** : `from`, `to`, `kind` (`satisfies`, `verifies`,
`derives`, `refines`, `traces`, `contains`, `copies`).

```text
requirementDiagram
  requirement connexion {
    id: 1
    text: L'utilisateur peut se connecter.
    risk: high
    verifymethod: test
  }
  requirement hors_ligne {
    id: 2
    text: Le site reste lisible sans JavaScript.
    risk: low
    verifymethod: inspection
  }
  element module_auth {
    type: simulation
  }
  module_auth - satisfies -> connexion
```

### C4 — `c4`

Réglages : `variant` (`context`, `container`, `component`, `dynamic`), `title`.
Section **Éléments** : `alias`, `label`, `kind` (`person`, `person_ext`,
`system`, `system_ext`, `system_db`, `container`, `container_db`,
`component`), `technology`, `description`.
Section **Relations** : `from`, `to`, `label`, `technology`.

```text
C4Context
  title Système de réservation
  Person(client, "Client", "Réserve un séjour en ligne.")
  System(reservation, "Système de réservation", "Gère les disponibilités et les paiements.")
  Rel(client, reservation, "Réserve via", "HTTPS")
```

## Familles expérimentales de Mermaid

### Radar — `radar`

Réglages : `title`, `max`, `min`, `ticks` (entier de 1 à 20), `graticule`
(`circle`, `polygon`), `show_legend`.
Section **Axes** : `id`, `label`.
Section **Courbes** : `id`, `label`, `values` (une valeur par axe).

```text
radar-beta
  title Comparaison des restaurants
  axis cuisine["Cuisine"]
  axis service["Service"]
  axis prix["Prix"]
  curve a["Restaurant A"]{4, 3, 2}
  curve b["Restaurant B"]{3, 4, 3}
  graticule circle
  max 5
  min 0
  ticks 5
```

### Treemap — `treemap`

Section **Nœuds** : `id`, `label`, `value`, `parent`. Une feuille (sans enfant)
doit porter une valeur strictement positive ; la valeur d'une section est
ignorée.

```text
treemap-beta
"Ventes"
  "Livres": 12
  "Jeux": 8
"Services"
  "Conseil": 20
```

### Architecture — `architecture`

Section **Groupes** : `id`, `label`, `icon`, `parent`.
Section **Services** : `id`, `label`, `icon`, `group`.
Section **Liens** : `from`, `from_side`, `to`, `to_side` (`right`, `left`,
`top`, `bottom`), `arrow`.

Icônes fournies par Mermaid : `cloud`, `database`, `disk`, `internet`,
`server`. Une icône vide prend `cloud` (groupe) ou `server` (service). Un nom
de paquet iconify (`logos:aws-s3`) est accepté.

```text
architecture-beta
  group api(cloud)[API]
  service web(server)[Application] in api
  service db(database)[Base] in api
  web:R --> L:db
```

### Ishikawa — `ishikawa`

Réglage : `problem` (Problème étudié).
Section **Causes** : `id`, `label`, `parent`. Une cause sans parent ouvre une
branche ; les autres s'y imbriquent.

```text
ishikawa-beta
Livraison en retard
  Procédé
    Contrôle qualité
  Transport
```

### Cas d'utilisation — `usecase`

Section **Acteurs** : `id`, `label`.
Section **Cas d'utilisation** : `id`, `label`, `boundary`. Les cas consécutifs
partageant la même frontière sont encadrés par `systemBoundary` … `end`.
Section **Relations** : `from`, `to`, `label`.

```text
usecase-beta
actor client("Client")
systemBoundary "Boutique"
  commander("Commander")
  payer("Payer")
end
client --> commander
```

### Event Modeling — `eventmodeling`

Section **Lignes** : `number` (unique), `kind` (`ui`, `cmd`, `evt`, `rmo`,
`pcr`), `label`, `link` (numéro d'une autre ligne).

```text
eventmodeling
tf 01 ui Panier
tf 02 cmd Ajouter un article
tf 03 evt Article ajouté
tf 04 rmo Panier ->> 03
```

### Venn — `venn`

Réglage : `title`.
Section **Ensembles** : `id`, `label`, `size`.
Section **Intersections** : `members` (au moins deux ensembles), `label`,
`size`.

```text
venn-beta
  title "Chevauchement des équipes"
  set front["Frontend"]:20
  set back["Backend"]:12
  union front,back["API"]:3
```

### Arborescence — `treeview`

Section **Entrées** : `id`, `label`, `parent`. Les noms simples restent nus,
les autres sont mis entre guillemets.

```text
treeView-beta
mon-projet/
  src/
    main.rs
  README.md
```

### Wardley — `wardley`

Réglage : `title`.
Section **Composantes** : `id`, `label`, `visibility` (0 à 1), `evolution`
(0 à 1), `anchor`.
Section **Liens** : `from`, `to` (identifiants).
Section **Évolutions** : `component`, `target` (0 à 1).

```text
wardley-beta
title Boutique de thé
anchor Besoin [0.95, 0.6]
component Tasse de thé [0.8, 0.45]
Besoin -> Tasse de thé
evolve Tasse de thé 0.7
```

### Cynefin — `cynefin`

Réglage : `title`.
Section **Éléments** : `domain` (`complex`, `complicated`, `clear`, `chaotic`,
`confusion`), `label`.
Section **Transitions** : `from`, `to`, `label`.

```text
cynefin-beta
  title Réponse à incident
  complex
    "Explorer la cause"
  clear
    "Redémarrer le service"
  complex --> clear : "Schéma compris"
```

### ZenUML — `zenuml`

Réglage : `title`.
Section **Participants** : `id`, `label`.
Section **Messages** : `from`, `to`, `text`.

```text
zenuml
  title Démo
  alice as Alice
  bob as Bob
  alice->bob: Bonjour Bob
```

## Documents textuels

Ces types n'ont pas de formulaire : le texte est écrit tel quel, sans le
mot-clé du diagramme (le serveur l'ajoute). Le contenu est limité à 20 000
caractères.

### Railroad — `railroad`, `railroad_ebnf`, `railroad_abnf`, `railroad_peg`

Quatre notations, un seul champ `source` (Grammaire). Une règle par
instruction, terminée par un point-virgule.

```text
railroad-beta
expression = sequence(
  terminal("a"),
  zeroOrMore(terminal("b"))
) ;
```

```text
railroad-ebnf-beta
digit = "0" | "1" | "2" ;
number = digit+ ;
```

```text
railroad-abnf-beta
phone = [ "+" country-code ] subscriber ;
country-code = 1*DIGIT ;
```

```text
railroad-peg-beta
Digit <- "0" / "1" / "2" ;
Number <- Digit+ ;
```

### JSON — `json`

Champ `source` (Document). Le serveur analyse le JSON (`serde_json`) : un
document invalide est refusé avec un message explicite.

```text
json
{
  "service": "facturation",
  "port": 8080,
  "base": { "hote": "db.interne", "pool": 16 }
}
```

### YAML — `yaml`

Champ `source` (Document). Le YAML n'est pas analysé : seules les tabulations
d'indentation sont refusées.

```text
yaml
service: facturation
replicas: 3
database:
  host: db.interne
  port: 5432
```
