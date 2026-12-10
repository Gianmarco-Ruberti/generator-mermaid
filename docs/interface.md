# Interface

Écran unique, sans compte ni sauvegarde. Trois zones : la barre latérale de
configuration, l'espace de travail (plan ou formulaires) et la sortie (code et
aperçu).

## En-tête

| Élément | Rôle |
| --- | --- |
| Sélecteur de langue | Change de langue sans recharger la page. |
| `Copier le code` | Copie le code Mermaid dans le presse-papiers. |
| `Télécharger .mmd` | Enregistre le code sous `<type>.mmd` (`pie.mmd`, `radar.mmd`…). |
| `État du service` | Ouvre la page `/version`. |

## Barre latérale

- **Type de diagramme** : les 36 types, suivis d'une aide qui change avec le
  type choisi.
- **Mise en page** (types à plan uniquement) : direction (`TD`, `BT`, `LR`,
  `RL`), `Ajouter un nœud`, `Supprimer`. La direction est désactivée pour la
  carte mentale, qui impose un arbre.
- **Sélection** : inspecteur du nœud ou du lien sélectionné. Il affiche le
  libellé puis les champs propres au type (forme, membres, attributs…).

## Plan interactif

Cinq types utilisent le plan : organigramme, états, classes, entité-association
et carte mentale.

| Geste | Effet |
| --- | --- |
| Double-clic sur le fond | Ajoute un nœud. |
| Glisser depuis le point bleu d'un nœud | Crée un lien vers un autre nœud. |
| Clic sur un nœud ou un lien | Sélectionne et ouvre l'inspecteur. |
| Touche `Suppr` / `Retour arrière` | Supprime la sélection (ignorée dans les champs de saisie). |
| `Ajouter un nœud` | Même effet que le double-clic. |

Les positions restent côté navigateur : elles n'ont pas d'équivalent Mermaid,
seul le graphe (nœuds, liens, direction) part au serveur. Changer de type
conserve le modèle de chaque type pendant la session.

## Formulaires

Chaque type tabulaire décrit ses champs dans `static/js/types.js` ; l'interface
les génère.

| Champ | Rendu |
| --- | --- |
| `text`, `number`, `list` | Champ simple (une liste se sépare par des virgules). |
| `bool` | Case à cocher. |
| `select` | Liste déroulante avec libellés traduits. |
| `textarea` | Zone de texte (membres, attributs, documents). |

Chaque ligne dispose de `↑`, `↓` et `×`. Le bouton d'ajout d'une section crée
une ligne préremplie. Les sections à variantes (messages et notes d'un diagramme
de séquence, opérations GitGraph) proposent d'abord le choix du type de ligne.

Les documents (railroad, JSON, YAML) n'affichent qu'une zone de texte : elle est
transmise telle quelle, le serveur ajoutant le mot-clé du diagramme.

## Code et aperçu

- Onglets `Code Mermaid` et `Aperçu`.
- Le code est **modifiable** : la frappe met à jour l'aperçu sans repasser par
  le serveur, jusqu'à la prochaine modification du diagramme.
- L'aperçu est dessiné par mermaid.js 12, chargé en module ES depuis jsDelivr.
  Le code est d'abord validé par `mermaid.parse` ; en cas d'échec, une pastille
  « Syntaxe invalide » remplace le dessin.
- Sans accès au CDN, l'aperçu affiche un message et le code reste disponible.
- La ligne d'état annonce `Génération…`, `Code à jour.`, `Code modifié.` ou le
  message d'erreur du serveur.

## Langues

- Ordre de décision : choix mémorisé (`localStorage`, clé
  `generator-mermaid.language`), puis langues du navigateur, puis français.
- Vingt-quatre langues sont proposées : français, anglais, allemand, arabe
  standard, bengali, chinois (mandarin), espagnol, hindi, indonésien, italien,
  japonais, latin, marathi, ourdou, persan, pidgin nigérian, portugais, russe,
  tagalog, tamoul, télougou, turc, ukrainien et vietnamien ; toute autre langue
  obtient le français, langue du projet.
- Vingt-trois langues du classement Ethnologue restent à traduire : cantonais,
  wu, coréen, haoussa, swahili, javanais, pendjabi occidental, pendjabi
  oriental, kannada, goudjarati, thaï, amharique, bhodjpouri, minnan, jinyu,
  yoruba, hakka, birman, arabe égyptien, arabe soudanais, arabe algérien,
  polonais et lingala.
- La bascule ne recharge pas la page : le balisage est retraduit
  (`data-i18n`, `data-i18n-placeholder`, `data-i18n-label`, `data-i18n-title`,
  `data-i18n-content`) et le JavaScript reconstruit les parties dynamiques
  (liste des types, formulaires, inspecteur, page d'état).
- Chaque langue a son dictionnaire ; une chaîne absente reste en français. Les
  messages de validation de l'API restent en français, quelle que soit la
  langue choisie.
- La page d'état réaffiche les données déjà reçues lors d'un changement de
  langue, sans nouvelle requête.
- Les langues qui s'écrivent de droite à gauche (persan, arabe, ourdou)
  s'affichent encore de gauche à droite : la mise en page n'est pas adaptée à
  ce sens de lecture.

## Page d'état (`/version`)

Affiche la version du binaire, la date de démarrage et la durée de service
(`/api/version`), puis, depuis l'API GitHub : dépôt, dernier commit, dernière
release, dernier passage de la CI et quota restant. Un compte à rebours annonce
la prochaine vérification ; `Revérifier` la déclenche immédiatement. En cas de
quota épuisé, un avertissement s'affiche et les données incomplètes sont
signalées.

## Accessibilité et compatibilité

- Zone de plan annoncée `role="application"`, ligne d'état en `aria-live`.
- Champs associés à un libellé, boutons icônes avec `title`.
- Navigateur récent requis : modules ES, `fetch`, `AbortController`,
  `navigator.clipboard` (le presse-papiers a un repli par message d'erreur).
- `localStorage` peut être refusé (navigation privée) : le choix de langue vaut
  alors pour la page en cours.
- Sans JavaScript, un message explique que l'éditeur ne peut pas fonctionner ;
  l'API et MCP restent utilisables.
