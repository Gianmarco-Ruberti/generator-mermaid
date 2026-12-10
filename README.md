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
  kanban, blocs, exigences et C4, plus les familles expérimentales de Mermaid
  (radar, treemap, architecture, Ishikawa, cas d'utilisation, Event Modeling,
  Venn, arborescence, Wardley, Cynefin, ZenUML) et les grammaires railroad.
- **Documents textuels** pour ce qui n'a pas de formulaire : JSON, YAML et les
  quatre notations railroad s'écrivent tels quels ; le serveur vérifie le JSON
  et garantit le mot-clé du diagramme.
- **Aperçu en direct** (mermaid.js, chargé depuis un CDN) et code copiable ou
  téléchargeable.
- **Interface multilingue** (24 langues, dont la plupart du classement
  Ethnologue des langues les plus parlées) : la langue du navigateur décide au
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

## Documentation

La référence complète est dans [`docs/`](docs/README.md) :

- [Architecture](docs/architecture.md) — couches, flux, limites, sécurité.
- [Types de diagrammes](docs/types-de-diagrammes.md) — les 36 types, leurs
  champs et le code produit.
- [API HTTP](docs/api.md) — routes, schémas, validation, erreurs.
- [Serveur MCP](docs/mcp.md) — outils, exemples d'appel, configuration client.
- [Interface](docs/interface.md) — écrans, gestes, aperçu, langues.
- [Développement](docs/developpement.md) — outils, CI, conventions, ajout d'un
  type de diagramme.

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
| `src/routes.rs` | Page de l'éditeur, `POST /api/code`, `POST /mcp`, fichiers statiques. |
| `src/mcp.rs` | Serveur MCP (JSON-RPC 2.0) : outils `generate_mermaid` et `list_diagram_types`. |
| `src/diagram/` | Modèle de données JSON des 36 types supportés. |
| `src/validation.rs` | Contrôle des identifiants, libellés et limites de taille. |
| `src/generator/` | Génération du code Mermaid, un module par famille. |
| `templates/index.html` | Page unique, servie telle quelle (aucune donnée injectée). |
| `templates/version.html` | Page d'état `/version` : version, dernier commit, dernière release, CI. |
| `static/js/version.js` | Interroge `/api/version` et l'API GitHub, compte à rebours du rafraîchissement. |
| `static/js/i18n.js` | Langue de l'interface : détection, choix mémorisé, dictionnaires des 24 langues. |
| `static/js/graph.js` | Éditeur SVG : glisser-déposer, création de liens. |
| `static/js/table.js` | Formulaires générés à partir de `types.js`. |
| `static/js/app.js` | Envoi du modèle à l'API, affichage du code et de l'aperçu. |
| `run.sh` | Lancement local (`cargo run`) avec vérification de la toolchain. |

Le navigateur n'écrit jamais de Mermaid lui-même : il décrit le diagramme en
JSON, le serveur valide puis génère. Les positions des nœuds restent côté
navigateur, Mermaid décidant seul de la mise en page finale.

## Serveur MCP

Le site expose aussi un serveur [MCP](https://modelcontextprotocol.io) sur
`POST /mcp`, en JSON-RPC 2.0 sur HTTP, sans authentification ni session. Il
permet à un assistant de générer du code Mermaid avec le même modèle et la même
validation que l'éditeur.

| Méthode JSON-RPC | Rôle |
| --- | --- |
| `initialize` | Négocie la version du protocole et annonce les outils. |
| `tools/list` | Décrit `generate_mermaid` et `list_diagram_types`. |
| `tools/call` | Génère le code, ou renvoie l'erreur de validation en français. |

`generate_mermaid` prend un objet `diagram` identique à la charge utile de
`POST /api/code` (un champ `kind` et ses données). Exemple :

```bash
curl -s http://localhost:3000/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"generate_mermaid","arguments":{"diagram":{"kind":"pie","title":"Parts","slices":[{"label":"A","value":2}]}}}}'
```

Le serveur répond en JSON simple (pas de flux SSE) ; `GET /mcp` renvoie 405.

## Choix techniques

La stack est consignée dans
[`docs/adr/0001-stack-technique.md`](docs/adr/0001-stack-technique.md) :
axum + tokio pour le serveur, aucune base de données, aucun outil de build
front, mermaid.js en CDN pour le seul aperçu.

## Limites connues

- L'aperçu dépend du CDN de mermaid.js ; sans réseau, le code reste généré
  mais l'aperçu est indisponible.
- Les familles expérimentales (`-beta`) suivent Mermaid : leur syntaxe peut
  changer d'une version à l'autre, et l'aperçu exige mermaid.js 12.
- Une carte mentale en dehors de l'arbre simple (plusieurs racines) n'est pas
  proposée.
- Le document YAML n'est pas analysé : seules les tabulations sont refusées.
- Aucune sauvegarde : recharger la page repart du diagramme d'exemple.
- Seule l'interface est traduite : les messages de validation renvoyés par
  l'API restent en français, même quand l'anglais est sélectionné.
