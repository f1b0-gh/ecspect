---
type: reference
title: "Observable : uri-full"
---

# Observable : uri-full

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| threat.enrichments.indicator.url.full | threat.enrichments.indicator.url | Valeur du champ |
| [threat.indicator.url.full](../targets.md?field=threat.indicator.url.full) | threat.indicator.url | Valeur du champ |
| [url.full](../targets.md?field=url.full) | url | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri-full | [url.full](../targets.md?field=url.full) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri-full | [threat.indicator.url.full](../targets.md?field=threat.indicator.url.full) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri-full | threat.enrichments.indicator.url.full | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [6 — URL String](../ocsf-observables/6.md) | conditionnelle&#95;sur&#95;valeur | URL complète observée dans un champ url.full, directement ou par référence email vérifiant la même occurrence. Le producteur doit respecter le sens URL complète du champ et le type url&#95;t amont. | url.original, request-target relatif, email-link original et Referer ne sont pas déclarés équivalents par leur seule présence ; aucun schéma/hôte n’est reconstitué. | dictionary.types.attributes.url&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

