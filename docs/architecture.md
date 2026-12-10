# Architecture

## Vue d'ensemble

```text
navigateur                                   serveur Rust (axum + tokio)
┌───────────────────────────────┐            ┌──────────────────────────────┐
│ plan / formulaires (JS)       │            │ routes.rs                    │
│  └─ modèle JSON ──────────────────POST──▶ │  └─ serde : diagram::Diagram │
│                               │  /api/code │       └─ validation.rs       │
│ aperçu (mermaid.js, CDN) ◀────┼──── code ──│       └─ generator::render    │
└───────────────────────────────┘            └──────────────────────────────┘
```

Le serveur est la source de vérité : le navigateur ne produit jamais de Mermaid.
Il envoie un modèle structuré (`kind` + données), le serveur le valide puis le
traduit en code. Une même requête peut aussi venir du serveur MCP
(`POST /mcp`), qui réutilise exactement le même pipeline.

## Couches

| Couche | Fichier | Responsabilité |
| --- | --- | --- |
| Démarrage | `src/main.rs` | Lit `PORT`, journalise, sert le routeur, arrêt propre sur Ctrl+C. |
| Bibliothèque | `src/lib.rs` | Expose `diagram`, `error`, `generator`, `mcp`, `routes`, `validation`. |
| HTTP | `src/routes.rs` | Routes, pages embarquées, extraction du corps, limites de taille. |
| Protocole MCP | `src/mcp.rs` | JSON-RPC 2.0, outils `generate_mermaid` et `list_diagram_types`. |
| Modèle | `src/diagram/mod.rs`, `src/diagram/extras.rs` | Structures `serde` des 36 types et constantes de limites. |
| Validation | `src/validation.rs` | Identifiants, libellés, lignes libres, compteurs. |
| Génération | `src/generator/mod.rs`, `charts.rs`, `graph.rs`, `extras.rs` | Traduction du modèle en code Mermaid. |
| Erreurs | `src/error.rs` | `AppError` → réponse JSON `{ "error": "…" }` et code HTTP. |
| Interface | `templates/index.html`, `static/js/*.js`, `static/css/app.css` | Éditeur, formulaires, aperçu, traductions. |
| Page d'état | `templates/version.html`, `static/js/version.js`, `static/css/version.css` | Version, uptime, commits, release, CI. |

## Flux d'une génération

1. L'utilisateur modifie le plan ou un formulaire.
2. `static/js/payload.js` construit le JSON : `{ kind, … }`.
3. `static/js/app.js` l'envoie à `POST /api/code` (anti-rebond de 140 ms, requête
   précédente annulée par `AbortController`).
4. `routes::generate` désérialise en `diagram::Diagram` (enum étiqueté par
   `kind`).
5. `generator::render` appelle le module du type, qui valide et écrit le code.
6. La réponse `{ "code": "…" }` remplit le panneau de code ; l'aperçu est
   redessiné par mermaid.js après `mermaid.parse`.

En cas d'erreur, le serveur répond 400 avec un message français destiné à
l'utilisateur ; le navigateur l'affiche tel quel dans la barre d'état.

## Modèle et génération

- Un type = une variante de l'enum `Diagram` et une structure de données.
- Les diagrammes orientés (organigramme, états, classes, entité-association,
  carte mentale) partagent une entrée « plan » : `direction`, `nodes`, `edges`.
  La mise en page (positions) reste dans le navigateur, elle n'a pas
  d'équivalent Mermaid.
- Les autres types passent par des formulaires : sections de lignes, réglages.
- Deux familles sont des documents : grammaires railroad et JSON/YAML. Le
  serveur impose le mot-clé du diagramme et vérifie ce qui est vérifiable (JSON).

`generator::render` ajoute toujours un saut de ligne final et refuse un code de
plus de 512 Kio.

## Limites appliquées côté serveur

| Constante | Valeur | Portée |
| --- | --- | --- |
| `MAX_NODES` | 200 | nœuds, entités, classes, participants, blocs… |
| `MAX_EDGES` | 500 | liens, relations, messages. |
| `MAX_RECORDS` | 200 | lignes de formulaire (tâches, parts, points…). |
| `MAX_TEXT_CHARS` | 300 | un libellé ou une ligne libre. |
| `MAX_IDENTIFIER_CHARS` | 64 | identifiant Mermaid. |
| `MAX_DOCUMENT_CHARS` | 20 000 | document railroad, JSON ou YAML. |
| `MAX_CODE_BYTES` | 512 Kio | code produit. |
| `MAX_BODY_BYTES` | 1 Mio | corps de requête accepté. |

## Sécurité

- Toute entrée est validée côté serveur : le client n'est jamais une source de
  vérité, même pour les documents textuels.
- Les identifiants sont restreints à `[A-Za-z0-9_]`, ce qui empêche de sortir du
  contexte Mermaid ; les libellés sont échappés (guillemets, retours à la ligne).
- Les messages d'erreur ne contiennent aucun détail interne (ni chemin, ni
  requête, ni trace) : le détail part dans les journaux (`tracing`).
- Aucun secret côté navigateur, aucun état côté serveur : tout est recalculé à
  chaque requête.
- La page d'état interroge l'API GitHub depuis le navigateur, sans jeton.

## Choix techniques

La stack est consignée dans [l'ADR 0001](adr/0001-stack-technique.md) : axum +
tokio, pas de moteur de template (pages HTML embarquées par `include_str!`), pas
de base de données, front en JavaScript classique sans outil de build, aperçu
mermaid.js depuis un CDN.

Évolutions depuis l'ADR : l'aperçu utilise mermaid 12 (les familles `-beta` et
JSON/YAML n'existent pas en 11) et le front compte sept scripts
(`i18n.js`, `types.js`, `payload.js`, `graph.js`, `table.js`, `app.js`,
`version.js`).

## Tests

- Tests unitaires dans chaque module (`#[cfg(test)] mod tests`) : validation,
  générateurs, MCP, gabarits embarqués.
- Tests d'intégration dans `tests/api.rs` : les types récents produisent leur
  code de bout en bout, les erreurs renvoient 400, les pages et `/mcp`
  répondent.
- Les noms de tests sont en anglais, les messages d'assertion en français.

## Limites connues

- L'aperçu dépend du CDN de mermaid.js ; hors ligne, le code reste produit mais
  l'aperçu est indisponible.
- Les syntaxes `-beta` suivent Mermaid et peuvent changer.
- Le YAML n'est pas analysé : seules les tabulations sont refusées.
- Aucune sauvegarde : recharger la page repart du diagramme d'exemple.
- Seule l'interface est traduite : les messages de l'API restent en français.
