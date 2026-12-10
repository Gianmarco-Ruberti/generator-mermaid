# Serveur MCP

Le site expose un serveur [MCP](https://modelcontextprotocol.io) sur
`POST /mcp`. Il permet à un assistant (Claude Desktop, un agent, un script) de
générer du code Mermaid avec le même modèle, la même validation et les mêmes
messages d'erreur que l'éditeur.

## Caractéristiques

| Point | Valeur |
| --- | --- |
| Transport | HTTP, JSON-RPC 2.0, une requête = une réponse JSON. |
| Session | Aucune : chaque appel est autonome. |
| Authentification | Aucune. |
| Flux SSE | Non : `GET /mcp` renvoie 405. |
| Version du protocole | `2025-06-18`. |
| Notifications | Acceptées et ignorées (202 sans corps). |
| Taille maximale | 1 Mio (limite du corps HTTP). |

## Cycle d'appel

1. `initialize` : le client annonce sa version, le serveur répond avec la sienne
   et ses capacités.
2. `notifications/initialized` : notification, sans réponse.
3. `tools/list` : découverte des outils.
4. `tools/call` : exécution.

Aucun état n'est conservé entre les appels ; un client peut aussi appeler
directement `tools/list` ou `tools/call`.

## Méthodes

### `initialize`

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": { "protocolVersion": "2025-06-18", "capabilities": {} }
}
```

Réponse :

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocolVersion": "2025-06-18",
    "capabilities": { "tools": { "listChanged": false } },
    "serverInfo": { "name": "generator-mermaid", "version": "0.1.2" },
    "instructions": "Génère du code Mermaid à partir d'un modèle JSON. …"
  }
}
```

### `ping`

Répond `{}`. Utile pour vérifier que le serveur est joignable.

### `tools/list`

Deux outils : `generate_mermaid` et `list_diagram_types`.

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/list"
}
```

### `tools/call` — `generate_mermaid`

Argument unique : `diagram`, un objet identique à la charge utile de
`POST /api/code` (champ `kind` et données du type).

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "tools/call",
  "params": {
    "name": "generate_mermaid",
    "arguments": {
      "diagram": {
        "kind": "pie",
        "title": "Parts",
        "slices": [{ "label": "A", "value": 2 }]
      }
    }
  }
}
```

Succès :

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "content": [{ "type": "text", "text": "pie title Parts\n  \"A\": 2\n" }],
    "isError": false
  }
}
```

Diagramme invalide : l'erreur de validation est renvoyée dans le contenu, avec
`isError: true`, pour que l'assistant puisse la lire et corriger sa demande :

```json
{
  "result": {
    "content": [
      { "type": "text", "text": "Un lien référence un élément inconnu : « zzz »." }
    ],
    "isError": true
  }
}
```

### `tools/call` — `list_diagram_types`

Aucun argument. Renvoie un JSON en texte, avec les 36 types dans l'ordre de
l'éditeur :

```json
{ "types": [
  { "kind": "flowchart", "label": "Organigramme" },
  { "kind": "state", "label": "Diagramme d'états" }
] }
```

### Erreurs JSON-RPC

| Code | Cas |
| --- | --- |
| `-32700` | Corps illisible (JSON invalide). |
| `-32601` | Méthode inconnue. |
| `-32602` | Nom d'outil absent ou inconnu, modèle illisible, paramètres manquants. |

```json
{
  "jsonrpc": "2.0",
  "id": 5,
  "error": { "code": -32601, "message": "Méthode inconnue : « inconnue »." }
}
```

Une erreur de validation métier n'est pas une erreur de protocole : elle
apparaît dans `result.content` avec `isError: true` (voir plus haut).

## Configuration d'un client

La plupart des clients MCP acceptent une entrée HTTP de ce genre :

```json
{
  "mcpServers": {
    "generator-mermaid": {
      "type": "http",
      "url": "http://localhost:3000/mcp"
    }
  }
}
```

## Exemples en ligne de commande

```bash
# Découverte
curl -s http://localhost:3000/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'

# Génération
curl -s http://localhost:3000/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"generate_mermaid","arguments":{"diagram":{"kind":"usecase","actors":[{"id":"client","label":"Client"}],"cases":[{"id":"payer","label":"Payer"}],"relations":[{"from":"client","to":"payer"}]}}}}'
```

## Étendre le serveur

Les outils sont déclarés dans `src/mcp.rs` (`fn tools`) et exécutés dans
`fn call_tool`. Un nouvel outil se contente de réutiliser `generator::render` ou
une fonction de `crate::diagram` : il n'a pas besoin de connaître HTTP.

La liste `DIAGRAM_TYPES` de ce module est recopiée de `static/js/types.js` et
doit rester alignée sur elle (même ordre, mêmes libellés).
