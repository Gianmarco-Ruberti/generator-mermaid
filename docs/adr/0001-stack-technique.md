# ADR 0001 — Stack technique de l'éditeur

- Statut : accepté
- Date : 2026-12-03
- Contexte : dépôt `generator-mermaid`, AGENTS.md impose de documenter toute
  décision structurante (framework HTTP, moteur de template, base, front).

## Contexte

Le projet est un site Rust qui génère du code Mermaid à partir d'un diagramme
construit visuellement. Les besoins réels sont limités :

- une page unique et une API de génération ;
- aucune persistance, aucun compte utilisateur ;
- une génération de texte déterministe, testable en unité ;
- un aperçu qui exige la bibliothèque mermaid.js dans le navigateur.

## Décision

1. **Serveur : axum 0.8 sur tokio.** Router minimal, extraction JSON,
   intégration directe avec `tower-http` pour les fichiers statiques et les
   journaux de requêtes. Aucune couche d'abstraction supplémentaire.
2. **Rendu : page HTML statique embarquée (`include_str!`).** La page ne reçoit
   aucune donnée serveur ; un moteur de template (askama, minijinja) n'apporte
   rien pour l'instant. Il sera introduit si une page doit afficher des données
   calculées, avec échappement automatique activé.
3. **Front : JavaScript classique, sans outil de build.** Trois scripts
   (`graph.js`, `table.js`, `app.js`) chargés en fin de page, vérifiés en CI par
   `node --check`. Pas de bundler, donc pas de dépendance npm à maintenir dans
   un dépôt Rust.
4. **Aperçu : mermaid.js 11 chargé depuis jsDelivr.** C'est la seule dépendance
   réseau du navigateur ; elle sert uniquement à dessiner, jamais à générer.
5. **Génération : côté serveur, en Rust.** Le modèle JSON est validé puis
   traduit en Mermaid ; le navigateur ne peut pas produire du code hors du
   modèle. Cela garde une seule implémentation, testable par `cargo test`.
6. **Pas de base de données.** Rien à persister : l'état du diagramme vit dans
   le navigateur.

## Conséquences

- Le binaire est autonome (page et assets statiques servis depuis le dossier
  `static/`), déployable derrière n'importe quel hébergeur Rust.
- L'aperçu nécessite un accès réseau au CDN ; sans lui, le code reste
  disponible. Si le hors-ligne devient un besoin, mermaid.js sera vendu dans
  `static/vendor/`, au prix de plusieurs mégaoctets dans le dépôt.
- Ajouter un type de diagramme demande deux endroits : le modèle et le
  générateur en Rust, la description visuelle dans `static/js/types.js`.

## Alternatives écartées

- **Leptos/Yew en WebAssembly** : génération côté navigateur, binaire plus
  lourd, chaîne de build supplémentaire (`trunk`, cible `wasm32`) pour un
  intérêt nul ici, la génération étant instantanée côté serveur.
- **Actix-web** : équivalent fonctionnel ; axum a été retenu pour son
  intégration directe avec `tower`/`hyper` et une surface d'API plus petite.
- **Base de données (SQLite/Postgres)** : aucun besoin de persistance identifié.

## Mise à jour (10 décembre 2026)

L'aperçu charge désormais mermaid.js 12 : les familles `-beta` et les
 diagrammes JSON/YAML n'existent pas en version 11. Le front compte sept
scripts au lieu de trois (`i18n.js`, `types.js`, `payload.js`, `graph.js`,
`table.js`, `app.js`, `version.js`), et un serveur MCP (`src/mcp.rs`) réutilise
le même pipeline de génération. Les autres décisions restent inchangées.
