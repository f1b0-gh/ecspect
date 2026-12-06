---
type: reference
title: "Observable : domain-public-suffix"
---

# Observable : domain-public-suffix

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| dns.question.top&#95;level&#95;domain | dns.question | Valeur du champ |
| threat.enrichments.indicator.url.top&#95;level&#95;domain | threat.enrichments.indicator.url | Valeur du champ |
| threat.indicator.url.top&#95;level&#95;domain | threat.indicator.url | Valeur du champ |
| url.top&#95;level&#95;domain | url | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-public-suffix | url.top&#95;level&#95;domain | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-public-suffix | threat.indicator.url.top&#95;level&#95;domain | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-public-suffix | threat.enrichments.indicator.url.top&#95;level&#95;domain | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-public-suffix | dns.question.top&#95;level&#95;domain | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Suffixe public/effectif ; ni un domaine enregistré ni un hostname. L’objet URL OCSF n’a pas de propriété TLD/public suffix dédiée..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

