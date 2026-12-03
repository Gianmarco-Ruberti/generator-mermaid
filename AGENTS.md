# AGENTS.md — Instructions pour les agents IA

> Fichier de référence pour les agents IA (Codebuff, Cursor, Claude Code, GitHub Copilot…) qui travaillent sur ce dépôt. Un agent doit lire ce fichier **en premier** : il contient les règles à respecter. Le `README.md` décrit le projet et son architecture ; le `CONTRIBUTING.md` détaille les conventions de collaboration.

## Contexte

- Le projet est une **application web écrite en Rust**. Il s'agit d'un site : rendu côté serveur, API, ou application compilée en WebAssembly — la stack exacte n'est pas encore figée.
- Tant que la stack n'est pas arrêtée, **ne pas choisir un framework à la place de l'équipe**. Toute décision structurante (framework HTTP, moteur de template, ORM, base de données, solution front) est d'abord proposée, puis consignée dans le `README.md` ou un ADR dans `docs/`.
- Le projet parle **français** : documentation, commentaires, messages de commit, noms de branches, libellés d'interface.

## Règles à respecter

### Langue

- **Français** pour : documentation (`README`, `CONTRIBUTING`, ADR), commentaires de code, messages de commit, noms de branches, titres d'issues et de pull requests, textes affichés dans l'interface.
- **Anglais** pour : identifiants de code (variables, fonctions, types, modules, colonnes SQL, routes d'API) et noms de tests. Les accents et caractères non ASCII sont interdits dans les identifiants, les noms de fichiers et les noms de branches.
- Ne pas mélanger les deux langues dans une même phrase de commentaire.

### Commits

- Messages en **français**, format **Conventional Commits** : `<type>(<portée>): <description>`.
- Types autorisés : `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- Titre court, à l'impératif, sans point final ; un corps n'est ajouté que pour expliquer le **pourquoi**, jamais le comment.
- Exemples :

```text
feat(auth): ajouter la connexion par mot de passe
fix(api): renvoyer 404 sur un article inexistant
docs(readme): préciser la commande de lancement
```

- **Aucun commit direct sur `main`.** Tout passe par une branche et une pull request.
- **La signature des commits n'est pas exigée.** Ne pas activer `commit.gpgsign`, ne pas ajouter `-S`, ne pas configurer de clé de signature.
- **Aucune mention de l'IA nulle part** : pas de `Co-Authored-By`, pas de « Generated with … », pas de nom d'assistant ou d'outil dans le titre, le corps ou les trailers. Le message doit pouvoir passer pour celui d'un développeur humain.

### Branches

- Convention **obligatoire** : `type/description` — le `type` suit la liste des Conventional Commits, la description est en français, en kebab-case et sans accents.
- Exemples :

```text
feat/inscription-utilisateur
fix/format-des-dates
refactor/decoupage-des-routes
docs/guide-de-deploiement
```

- Une branche part de `main` à jour et ne traite **qu'un seul sujet**. Pas de branche fourre-tout, pas de commits hors sujet.
- Avant tout travail : vérifier la branche courante (`git branch --show-current`). Si on est sur `main` ou sur une branche au nom non conforme, créer ou renommer la branche avant d'écrire du code.
- Ne jamais travailler directement sur la branche d'un autre contributeur. Ne jamais réécrire l'historique d'une branche déjà poussée (`push --force`) sans demande explicite.
- Fusion en **squash** : une pull request = un commit propre sur `main`.

### Code & commentaires

- Commentaires, doc-comments (`///`, `//!`) et messages d'erreur visibles par l'utilisateur : en **français**, orientés « pourquoi ».
- Pas de commentaire quand le code est explicite ; documenter ce qui ne l'est pas (choix d'implémentation, compromis, cas limites, contournement d'un bug connu).
- Respecter le style et les outils déjà en place. Au minimum, avant de considérer une tâche terminée :

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

- Ne pas désactiver un lint avec `#[allow(...)]` ni `#[ignore]` un test pour faire passer la vérification : corriger la cause. Si une exception est réellement justifiée, la commenter et l'expliquer dans la pull request.

### Spécificités Rust

- Édition et version minimale de Rust (MSRV) fixées dans `Cargo.toml` : ne pas les modifier sans demande explicite.
- **Pas de `unwrap()` / `expect()` / `panic!()`** dans le code exposé (requêtes HTTP, traitements de données, démarrage) : les erreurs sont remontées avec un type dédié (`thiserror` pour les erreurs métier, `anyhow` toléré dans les binaires et les tests) et traduites en réponse HTTP correcte.
- **Async** : aucun appel bloquant (fichier, réseau synchrone, calcul long) dans un handler `async` — utiliser `tokio::task::spawn_blocking` ou une API asynchrone. Ne jamais tenir un verrou (`Mutex`/`RwLock`) à travers un `await`.
- **Erreurs** : pas de détail interne (requête SQL, chemin de fichier, backtrace) renvoyé au client. Journaliser côté serveur, répondre avec un message neutre.
- **Validation** : toute entrée utilisateur (formulaire, paramètre d'URL, JSON, en-tête) est validée côté serveur. Le client n'est jamais une source de vérité.
- **Templates / HTML** : échappement automatique activé, jamais de HTML assemblé par concaténation de chaînes avec des données utilisateur.
- **Front / WebAssembly** : si le site compile du code côté navigateur, ne jamais y placer de secret — le bundle WASM est public. Séparer clairement le code client du code serveur.
- **SQL** : requêtes paramétrées uniquement, jamais de concaténation. Tout changement de schéma passe par une migration versionnée et réversible.
- **Dépendances** : préférer la bibliothèque standard et les dépendances déjà présentes. Toute nouvelle crate se justifie dans la pull request (maintenance, licence compatible, poids de compilation).

### Fichiers sensibles (`.gitignore`)

- Ne **jamais** versionner : fichiers d'environnement (`.env*`, sauf `.env.example`), clés et certificats (`*.key`, `*.pem`, `*.p12`), données des assistants de développement (`.freebuff/`, `.cursor/`, `.vscode/`, `.idea/`), artefacts compilés (`target/`, `dist/`, `build/`), bases locales (`*.sqlite`, `*.db`), journaux et caches.
- Un `.gitignore` doit exister à la racine du dépôt ; `target/` et `.env*` ne doivent jamais apparaître dans `git status`.
- Si un secret a été versionné par erreur : le signaler immédiatement, révoquer la clé, puis retirer le fichier de Git.

### Tests

- Tests unitaires dans le module concerné (`#[cfg(test)] mod tests`), tests d'intégration dans `tests/`.
- Noms de tests en anglais (`fn rejects_empty_email()`), messages d'assertion et commentaires en français.
- Tester en priorité : validation des entrées, gestion d'erreur des handlers, logique métier, migrations.
- Une correction de bug arrive avec le test qui l'aurait attrapé.
- Une modification de documentation seule exige au moins la vérification des liens et du rendu du fichier.

### Issues & signalement de bugs

- Bugs et demandes passent par les **issues** ; une pull request qui corrige un bug référence l'issue (`Corrige #123` ou `Fixes #123`).
- Un rapport utile contient : étapes de reproduction, comportement attendu, comportement observé, version (`rustc --version`, commit), journaux serveur sans secret.
- Ne pas fermer, réétiqueter ni modifier une issue sans demande explicite de l'utilisateur.

### Commits demandés par l'utilisateur

- Quand l'utilisateur demande explicitement un commit, l'IA le crée après avoir vérifié les changements et les contrôles disponibles, sans demander de confirmation supplémentaire.
- Vérifier d'abord la branche courante : si elle ne respecte pas `type/description`, le signaler et proposer la branche correcte avant de commiter.
- Ne commiter que les fichiers liés au sujet ; laisser de côté les modifications sans rapport déjà présentes dans l'arbre de travail.
- Le message ne mentionne ni l'IA, ni l'assistant, ni l'outil utilisé, et n'ajoute aucun trailer de co-auteur.

## Bonnes pratiques pour un agent

- Lire `AGENTS.md`, le `README.md` et le `CONTRIBUTING.md` avant d'éditer du code.
- Faire les changements les plus petits possibles qui répondent à la demande : pas de refactor, de renommage ou de mise à jour de dépendance non demandés.
- Vérifier la branche avant de commencer, avant de commiter et avant de pousser.
- Ne pas pousser, fusionner, taguer ni déployer sans demande explicite de l'utilisateur.
- Signaler les vérifications réellement exécutées et celles qui ont échoué ou n'ont pas pu tourner ; ne jamais présenter un contrôle non lancé comme réussi.
- En cas de doute sur une décision structurante (stack, schéma de base, API publique), demander plutôt que de deviner.
