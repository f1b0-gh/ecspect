---
type: reference
title: "Observable : filepath"
---

# Observable : filepath

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [dll.path](../targets.md?field=dll.path) | dll | Valeur du champ |
| [file.path](../targets.md?field=file.path) | file | Valeur du champ |
| [threat.enrichments.indicator.file.path](../targets.md?field=threat.enrichments.indicator.file.path) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.indicator.file.path](../targets.md?field=threat.indicator.file.path) | threat.indicator.file | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filepath | [file.path](../targets.md?field=file.path) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filepath | [dll.path](../targets.md?field=dll.path) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filepath | [threat.indicator.file.path](../targets.md?field=threat.indicator.file.path) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filepath | [threat.enrichments.indicator.file.path](../targets.md?field=threat.enrichments.indicator.file.path) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [45 — File Path](../ocsf-observables/45.md) | conditionnelle&#95;sur&#95;valeur | Chemins de fichiers, avec rôle exécutable conservé. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.file&#95;path&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

