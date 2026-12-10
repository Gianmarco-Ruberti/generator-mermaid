# API HTTP

Base : `http://localhost:3000` (ou la valeur de `PORT`). Toutes les réponses
sont en UTF-8 ; l'API ne pose aucun en-tête CORS, elle est prévue pour la même
origine que le site.

## Routes

| Méthode | Chemin | Réponse |
| --- | --- | --- |
| `GET` | `/` | Page de l'éditeur (HTML). |
| `GET` | `/version` | Page d'état (HTML). |
| `GET` | `/api/version` | Version compilée, date de démarrage, durée de service (JSON). |
| `GET` | `/sante` | Sonde de disponibilité : `ok` en texte brut. |
| `POST` | `/api/code` | Génère le code Mermaid du diagramme (JSON). |
| `POST` | `/mcp` | Serveur MCP, voir [mcp.md](mcp.md). |
| `GET` | `/static/*` | Fichiers de `static/` (ou de `STATIC_DIR`). |
| autre | inconnu | 404 avec `{ "error": "Ressource introuvable." }`. |

`GET /mcp` renvoie 405 : le transport MCP n'expose pas de flux SSE ici.

## `GET /api/version`

```json
{
  "version": "0.1.2",
  "started_at_unix": 1765363200,
  "uptime_seconds": 42
}
```

`version` vient de `Cargo.toml` au moment de la compilation (`env!`).

## `POST /api/code`

Corps : un objet JSON décrivant le diagramme.

- `Content-Type: application/json` attendu.
- Taille maximale du corps : **1 Mio** (au-delà : 413).
- Champ obligatoire : `kind`, qui sélectionne le type (voir
  [types-de-diagrammes.md](types-de-diagrammes.md)).

### Réponse

```json
{ "code": "flowchart TD\nn1[\"Début\"]\n" }
```

Le code se termine toujours par un saut de ligne.

### Trois formes de charge utile

**1. Plan interactif** (`flowchart`, `state`, `class`, `er`, `mindmap`) :

```json
{
  "kind": "flowchart",
  "direction": "TD",
  "nodes": [{ "id": "n1", "label": "Début", "shape": "round" }],
  "edges": [{ "from": "n1", "to": "n2", "label": null, "style": "arrow" }]
}
```

**2. Formulaire** (`sequence`, `gantt`, `pie`, … `zenuml`) : un objet avec les
réglages (`title`, …) et les sections nommées :

```json
{
  "kind": "pie",
  "title": "Canaux",
  "show_data": true,
  "slices": [
    { "label": "Recherche", "value": 42 },
    { "label": "Direct", "value": 30 }
  ]
}
```

**3. Document** (`railroad*`, `json`, `yaml`) :

```json
{ "kind": "yaml", "source": "service: facturation\nreplicas: 3" }
```

`source` ne contient pas le mot-clé du diagramme : le serveur l'ajoute
(`railroad-ebnf-beta`, `json`, `yaml`…).

### Exemples

```bash
curl -s http://localhost:3000/api/code \
  -H 'Content-Type: application/json' \
  -d '{"kind":"flowchart","nodes":[{"id":"a","label":"Début"}],"edges":[]}'
```

```bash
curl -s http://localhost:3000/api/code \
  -H 'Content-Type: application/json' \
  -d '{"kind":"gantt","tasks":[{"name":"Cadrage","start":"2026-01-05","duration":"5d"}]}'
```

## Erreurs

Format constant :

```json
{ "error": "Un lien référence un élément inconnu : « zzz »." }
```

| Code | Cas |
| --- | --- |
| 400 | JSON illisible, `kind` inconnu, diagramme incohérent, limites dépassées. |
| 404 | Route inconnue. |
| 405 | `GET /mcp`. |
| 413 | Corps de plus de 1 Mio. |

Les messages sont en français, destinés à l'utilisateur, et ne contiennent
aucun détail interne.

## Règles de validation

Appliquées dans `src/validation.rs` et dans chaque générateur, quel que soit
l'appelant (navigateur ou MCP).

| Règle | Détail |
| --- | --- |
| Identifiant | 1 à 64 caractères, `[A-Za-z0-9_]` uniquement (pas d'accent, pas d'espace). |
| Unicité | Deux nœuds, participants ou blocs ne peuvent pas partager un identifiant. |
| Libellé | Non vide après `trim`, 300 caractères au maximum. |
| Ligne libre | Une seule ligne, sans accolade `{` `}`. |
| Références | Toute référence (`from`, `to`, `parent`, `over`, `link`, `component`) doit désigner un élément déclaré. |
| Hiérarchies | Parent inconnu ou cycle refusés (treemap, arborescence, Ishikawa, groupes d'architecture). |
| Nombres | Finis ; bornes propres au type (coordonnées 0–1, notes 0–5, valeurs positives…). |
| Compteurs | 200 nœuds, 500 liens, 200 lignes de formulaire au maximum. |
| Documents | 20 000 caractères ; JSON analysé par `serde_json` ; YAML sans tabulation. |
| Code produit | 512 Kio au maximum. |
| Corps | 1 Mio au maximum. |

## Comportement du client

Pour information, l'éditeur envoie une requête à chaque modification, avec un
anti-rebond de 140 ms, et annule la requête précédente (`AbortController`). Les
valeurs vides d'un champ texte sont envoyées en `null` ou en chaîne vide : le
serveur traite les deux de la même façon.
