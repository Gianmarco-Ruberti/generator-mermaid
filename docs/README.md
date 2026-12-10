# Documentation de `generator-mermaid`

Éditeur visuel qui génère du code [Mermaid](https://mermaid.js.org/) : on
compose un diagramme à la souris ou dans des formulaires, le serveur Rust valide
et produit le code, le navigateur l'affiche.

Cette documentation couvre l'application entière. Le [README](../README.md)
donne la vue d'ensemble et les commandes de démarrage ; les pages ci-dessous
entrent dans le détail.

## Sommaire

| Document | Contenu |
| --- | --- |
| [Architecture](architecture.md) | Couches, flux d'une requête, rôle de chaque fichier, choix techniques, limites. |
| [Types de diagrammes](types-de-diagrammes.md) | Les 36 types : identifiant, saisie, champs et code produit. |
| [API HTTP](api.md) | Routes, schémas de requête et de réponse, règles de validation, erreurs. |
| [Serveur MCP](mcp.md) | JSON-RPC sur HTTP, outils exposés, exemples d'appel et de configuration client. |
| [Interface](interface.md) | Écrans, plan interactif, formulaires, aperçu, langues, raccourcis. |
| [Développement](developpement.md) | Outils, contrôles, CI, publication, conventions, ajout d'un type. |

Documents liés :

- [ADR 0001 — stack technique](adr/0001-stack-technique.md) : la décision
  d'origine (axum, tokio, pas de build front, mermaid.js en CDN).
- [Liste de contrôle des exemples Mermaid](checklist-exemples-mermaid.md) :
  correspondance entre le catalogue de mermaid.live et les types supportés.
- [AGENTS.md](../AGENTS.md) : règles de contribution (langue, commits,
  branches, code, tests).

## En trois phrases

- Le **navigateur** ne génère jamais de Mermaid : il décrit le diagramme en JSON
  et l'envoie au serveur.
- Le **serveur** (axum + tokio) désérialise ce JSON, le valide, produit le code
  et le renvoie ; il sert aussi les pages et les fichiers statiques.
- L'**aperçu** est dessiné dans le navigateur par mermaid.js chargé depuis
  jsDelivr, uniquement pour l'affichage.

## Démarrage rapide

```bash
./run.sh          # équivaut à cargo run, écoute sur http://localhost:3000
```

`PORT` change le port, `STATIC_DIR` le dossier des fichiers statiques. Voir
[Développement](developpement.md) pour les prérequis et les contrôles.
