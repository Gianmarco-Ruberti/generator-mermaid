# Développement

## Prérequis

- Rust stable, version minimale **1.85** (`rust-version` de `Cargo.toml`).
- Sous Windows, un linker C : MSVC Build Tools ou MinGW-w64.
- Node.js uniquement pour vérifier la syntaxe des scripts (`node --check`) ;
  aucun paquet npm n'est nécessaire.

## Lancement

```bash
./run.sh              # cargo run, port 3000
./run.sh --release    # binaire optimisé
PORT=8080 ./run.sh    # autre port
```

| Variable | Effet |
| --- | --- |
| `PORT` | Port d'écoute (3000 par défaut). |
| `STATIC_DIR` | Dossier des fichiers statiques (`static` par défaut). |
| `RUST_LOG` | Filtre de journalisation (`info` par défaut). |

## Contrôles avant de conclure

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
find static/js -name '*.js' -print0 | while IFS= read -r -d '' f; do node --check "$f"; done
```

## Intégration continue

`.github/workflows/ci.yml` exécute quatre tâches sur chaque pull request et sur
`main` : formatage, Clippy (`--locked`, avertissements refusés), tests,
compilation en release, plus la vérification de syntaxe des scripts.

Après un passage au vert sur `main`, un job `release` publie une version si le
tag `v<version>` n'existe pas encore. La version de `Cargo.toml` est la seule
source de vérité :

1. monter `version` dans `Cargo.toml` ;
2. pousser sur `main` (par pull request, fusion en squash) ;
3. le workflow compile pour `x86_64-unknown-linux-gnu`, crée
   `generator-mermaid-<version>-x86_64-unknown-linux-gnu.tar.gz` et la release
   `v<version>`.

Sans montée de version, rien n'est publié et le workflow reste vert.

## Conventions

Résumé d'[`AGENTS.md`](../AGENTS.md) :

- **Français** pour la documentation, les commentaires, les messages d'erreur,
  les libellés d'interface, les commits et les branches.
- **Anglais** pour les identifiants (variables, fonctions, types, modules,
  clés JSON), les noms de fichiers et les noms de tests.
- Commits au format Conventional Commits (`feat(portée): …`), sans mention
  d'assistant ni de co-auteur.
- Branches `type/description` en kebab-case sans accent ; jamais de commit
  direct sur `main` ; fusion en squash.
- Pas de `unwrap()`, `expect()` ni `panic!()` dans le code exposé ; `#[allow]`
  n'est pas une solution à un lint.

## Ajouter un type de diagramme

Les types vivent à deux endroits : le modèle et le générateur en Rust, la
description du formulaire en JavaScript.

1. **Modèle** — `src/diagram/extras.rs` (ou `mod.rs`) : structure `serde`,
   champs `#[serde(default)]` pour tout ce qui est optionnel, énumérations
   alignées sur les valeurs envoyées par le formulaire. Ajouter la variante à
   l'enum `Diagram` de `src/diagram/mod.rs` avec le `kind` exact, par exemple
   `#[serde(rename = "eventmodeling")]`.
2. **Générateur** — `src/generator/extras.rs` : une fonction qui valide
   (`check_count`, `check_identifier`, `check_single_line`…) puis écrit le code
   avec `push_line`, `quoted`, `number`. La brancher dans `generator::render`.
3. **Tests unitaires** — dans le même fichier, un cas qui génère et un cas qui
   refuse une entrée incohérente.
4. **Test d'intégration** — `tests/api.rs` : envoyer la charge utile réelle et
   vérifier le code produit (ou le 400 attendu).
5. **Formulaire** — `static/js/types.js` : entrée dont la clé est **le `kind`**,
   avec `label`, `mode` (`table` ou `graph`), `hint`, `header`, `sections`,
   `defaults`, puis ajouter la clé à `namespace.typeOrder`.
6. **Traductions** — `static/js/i18n.js` : libellé du type, aide, titres de
   sections, boutons d'ajout, champs et options en anglais.
7. **Documentation** — `README.md` (fonctionnalités, limites),
   `docs/types-de-diagrammes.md` (référence), `docs/checklist-exemples-mermaid.md`
   (catalogue), et `DIAGRAM_TYPES` de `src/mcp.rs` si le type doit apparaître
   dans `list_diagram_types`.
8. **Contrôles** — la liste ci-dessus, plus un essai dans le navigateur si
   l'aperçu dépend d'une version récente de Mermaid.

Pièges déjà rencontrés :

- la clé de `types.js` devient le `kind` JSON : les deux doivent être
  identiques, y compris pour les underscores (`railroad_ebnf`) ;
- les valeurs d'une énumération Rust doivent coïncider avec les options du
  formulaire (`evt`, `rmo`, `pcr`…), sinon la requête échoue en 400 sans autre
  explication ;
- une chaîne française utilisée comme clé de dictionnaire doit être recopiée
  exactement (accents, guillemets « », apostrophes droites) ;
- un type introduit par une version récente de Mermaid ne s'affichera pas avec
  un CDN plus ancien : l'aperçu charge `mermaid@12` ;
- les familles `-beta` peuvent changer de syntaxe : vérifier la documentation
  officielle avant de faire évoluer le générateur.

## Structure du dépôt

```text
src/
  main.rs            démarrage du serveur
  lib.rs             modules publics
  routes.rs          routes HTTP et pages embarquées
  mcp.rs             serveur MCP
  error.rs           AppError → réponse JSON
  validation.rs      règles de validation partagées
  diagram/
    mod.rs           enum Diagram et 19 premiers types
    extras.rs        types expérimentaux et documents
  generator/
    mod.rs           render et aides d'écriture
    graph.rs         organigramme, états, classes, ER, carte mentale
    charts.rs        séquence, Gantt, camembert … C4
    extras.rs        radar, treemap … YAML
templates/           index.html, version.html (embarqués)
static/js/           i18n, types, payload, graph, table, app, version
static/css/          app.css, version.css
tests/api.rs         tests d'intégration HTTP
docs/                cette documentation
```

## Dépendances

| Crate | Rôle |
| --- | --- |
| `axum` | Serveur HTTP et routage. |
| `tokio` | Exécuteur asynchrone, signaux. |
| `serde`, `serde_json` | Sérialisation du modèle et des réponses. |
| `thiserror` | Type d'erreur applicatif. |
| `tower-http` | Fichiers statiques, journal des requêtes. |
| `tracing`, `tracing-subscriber` | Journalisation. |
| `http-body-util`, `tower` (dev) | Tests d'intégration du routeur. |

Aucune crate front : les scripts sont chargés tels quels et vérifiés par
`node --check`. Toute nouvelle dépendance doit être justifiée (maintenance,
licence, poids de compilation) dans la pull request.
