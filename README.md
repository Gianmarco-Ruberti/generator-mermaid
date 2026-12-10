# generator-mermaid

Éditeur visuel qui génère du code [Mermaid](https://mermaid.js.org/intro/).
On compose le schéma à la souris (nœuds déplaçables, liens tracés au glisser-déposer)
ou dans des formulaires, et le serveur Rust — source de vérité — produit le code
Mermaid correspondant, affiché à côté de son aperçu.

## Fonctionnalités

- **Plan interactif** pour les diagrammes orientés : organigramme, états,
  classes, entité-association et carte mentale.
- **Formulaires structurés** pour les autres types : séquence, Gantt, camembert,
  parcours, frise, GitGraph, quadrant, graphique XY, Sankey, paquet réseau,
  kanban, blocs, exigences et C4.
- **Aperçu en direct** (mermaid.js, chargé depuis un CDN) et code copiable ou
  téléchargeable.
- **Interface bilingue** (français, anglais) : la langue du navigateur décide au
  premier chargement — français pour toute autre langue —, le sélecteur de
  l'en-tête permet d'en changer et le choix est mémorisé dans le navigateur.
- **Validation serveur** de chaque identifiant et libellé : les messages
  d'erreur sont en français et exploitables tels quels.

## Démarrage

Prérequis : Rust stable (MSRV 1.85) et, sous Windows, un linker C
(MSVC Build Tools ou MinGW-w64).

```bash
./run.sh
```

Le script lance `cargo run` depuis la racine du dépôt et accepte les arguments
de cargo (`./run.sh --release` pour un binaire optimisé) ; `cargo run` reste
équivalent. Le site est servi sur <http://localhost:3000>. Le port se change
avec la variable d'environnement `PORT`, le dossier des fichiers statiques avec
`STATIC_DIR`.

## Vérifications

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Le workflow [`.github/workflows/ci.yml`](.github/workflows/ci.yml) exécute ces
trois contrôles, la compilation en mode release et une vérification de syntaxe
des scripts de `static/js` (`node --check`). Sur `main`, si tout est vert, il
publie ensuite une release (voir ci-dessous).

## Publication

La version de [`Cargo.toml`](Cargo.toml) est la source de vérité des releases :
c'est en la modifiant qu'une version est publiée. Quand toutes les vérifications
passent sur `main` et que le tag `v<version>` n'existe pas encore, le workflow
compile pour `x86_64-unknown-linux-gnu` puis publie une release GitHub dont
l'unique asset est `generator-mermaid-<version>-x86_64-unknown-linux-gnu.tar.gz`,
archive également déposée comme artefact du workflow.

Une poussée sur `main` qui ne monte pas la version de `Cargo.toml` ne publie
rien : la version est déjà taguée, le job le constate et s'arrête au vert. Les
pull requests ne publient jamais, elles se contentent de lancer les contrôles.

## Architecture

| Chemin | Rôle |
| --- | --- |
| `src/main.rs` | Démarrage du serveur, journalisation, arrêt propre. |
| `src/routes.rs` | Page de l'éditeur, `POST /api/code`, fichiers statiques. |
| `src/diagram/` | Modèle de données JSON des 19 types supportés. |
| `src/validation.rs` | Contrôle des identifiants, libellés et limites de taille. |
| `src/generator/` | Génération du code Mermaid, un module par famille. |
| `templates/index.html` | Page unique, servie telle quelle (aucune donnée injectée). |
| `templates/version.html` | Page d'état `/version` : version, dernier commit, dernière release, CI. |
| `static/js/version.js` | Interroge `/api/version` et l'API GitHub, compte à rebours du rafraîchissement. |
| `static/js/i18n.js` | Langue de l'interface : détection, choix mémorisé, dictionnaire anglais. |
| `static/js/graph.js` | Éditeur SVG : glisser-déposer, création de liens. |
| `static/js/table.js` | Formulaires générés à partir de `types.js`. |
| `static/js/app.js` | Envoi du modèle à l'API, affichage du code et de l'aperçu. |
| `run.sh` | Lancement local (`cargo run`) avec vérification de la toolchain. |

Le navigateur n'écrit jamais de Mermaid lui-même : il décrit le diagramme en
JSON, le serveur valide puis génère. Les positions des nœuds restent côté
navigateur, Mermaid décidant seul de la mise en page finale.

## Choix techniques

La stack est consignée dans
[`docs/adr/0001-stack-technique.md`](docs/adr/0001-stack-technique.md) :
axum + tokio pour le serveur, aucune base de données, aucun outil de build
front, mermaid.js en CDN pour le seul aperçu.

## Limites connues

- L'aperçu dépend du CDN de mermaid.js ; sans réseau, le code reste généré
  mais l'aperçu est indisponible.
- Les types expérimentaux `radar`, `treemap`, `architecture`, `zenuml` et
  `mindmap` en dehors de l'arbre simple ne sont pas proposés.
- Aucune sauvegarde : recharger la page repart du diagramme d'exemple.
- Seule l'interface est traduite : les messages de validation renvoyés par
  l'API restent en français, même quand l'anglais est sélectionné.
