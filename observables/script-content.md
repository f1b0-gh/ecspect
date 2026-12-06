---
type: reference
title: "Observable : script-content"
---

# Observable : script-content

[Observables](../observables.md) · [Catalogue](../index.md)

Observed script text only; it may be truncated. OCSF long&#95;string metadata is not part of this scalar; select script for declared truncation context.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.script.content](../targets.md?field=ecspect.target.script.content) | ecspect.target.script | Valeur du champ |
| [entity.target.ecspect.script.content](../targets.md?field=entity.target.ecspect.script.content) | entity.target.ecspect.script | Valeur du champ |
| [event.ecspect.observable&#95;observation.script&#95;content](../targets.md?field=event.ecspect.observable_observation.script_content) | event.ecspect.observable&#95;observation | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| script-content | [ecspect.target.script.content](../targets.md?field=ecspect.target.script.content) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| script-content | [entity.target.ecspect.script.content](../targets.md?field=entity.target.ecspect.script.content) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| script-content | [event.ecspect.observable&#95;observation.script&#95;content](../targets.md?field=event.ecspect.observable_observation.script_content) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [36 — Script Content](../ocsf-observables/36.md) | non&#95;objet&#95;complet | OCSF script&#95;content est un objet long&#95;string. script-content sélectionne seulement le texte observé ; script conserve les indicateurs de troncature et tailles déclarées pour les trois propriétaires, y compris event.ecspect.observable&#95;observation. Les métadonnées neutres exigent script&#95;content ; les formes entière et décimale de taille sont exclusives. La forme décimale conserve exactement un entier source signé, y compris hors de la plage du long natif, sans conversion flottante. Aucun contenu complet ni encodage original n’est reconstitué. Une métadonnée absente reste absente ; la présence du contexte n’établit pas que le texte est non tronqué. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.long&#95;string.attributes.value |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

