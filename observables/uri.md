---
type: reference
title: "Observable : uri"
---

# Observable : uri

[Observables](../observables.md) · [Catalogue](../index.md)

Observed URL/URI or request target according to native field meaning; never invent a full URL.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| threat.enrichments.indicator.url.full | threat.enrichments.indicator.url | Valeur du champ |
| threat.enrichments.indicator.url.original | threat.enrichments.indicator.url | Valeur du champ |
| [threat.indicator.url.full](../targets.md?field=threat.indicator.url.full) | threat.indicator.url | Valeur du champ |
| threat.indicator.url.original | threat.indicator.url | Valeur du champ |
| [url.full](../targets.md?field=url.full) | url | Valeur du champ |
| [url.original](../targets.md?field=url.original) | url | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | [url.original](../targets.md?field=url.original) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | [url.full](../targets.md?field=url.full) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | threat.indicator.url.original | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | [threat.indicator.url.full](../targets.md?field=threat.indicator.url.full) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | threat.enrichments.indicator.url.original | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| uri | threat.enrichments.indicator.url.full | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Valeur originale pouvant être relative ou être un request-target. Seules uri-full et email-link-full sont retenues pour la correspondance URL String ; aucune reconstruction implicite de schéma/hôte..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

