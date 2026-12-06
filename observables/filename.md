---
type: reference
title: "Observable : filename"
---

# Observable : filename

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [dll.name](../targets.md?field=dll.name) | dll | Valeur du champ |
| [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | email.attachments.file | Valeur du champ |
| [file.name](../targets.md?field=file.name) | file | Valeur du champ |
| [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | threat.indicator.file | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [7 — File Name](../ocsf-observables/7.md) | conditionnelle&#95;sur&#95;valeur | Nom de fichier distinct de son chemin. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.file&#95;name&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

