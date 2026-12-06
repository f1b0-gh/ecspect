---
type: reference
title: "Observable : geo-region"
---

# Observable : geo-region

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.geo.region&#95;name | client.geo | Valeur du champ |
| destination.geo.region&#95;name | destination.geo | Valeur du champ |
| host.geo.region&#95;name | host.geo | Valeur du champ |
| host.target.geo.region&#95;name | host.target.geo | Valeur du champ |
| observer.geo.region&#95;name | observer.geo | Valeur du champ |
| server.geo.region&#95;name | server.geo | Valeur du champ |
| source.geo.region&#95;name | source.geo | Valeur du champ |
| threat.enrichments.indicator.geo.region&#95;name | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.indicator.geo.region&#95;name](../targets.md?field=threat.indicator.geo.region_name) | threat.indicator.geo | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | source.geo.region&#95;name | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | destination.geo.region&#95;name | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | client.geo.region&#95;name | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | server.geo.region&#95;name | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | host.geo.region&#95;name | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | host.target.geo.region&#95;name | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | observer.geo.region&#95;name | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | [threat.indicator.geo.region&#95;name](../targets.md?field=threat.indicator.geo.region_name) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-region | threat.enrichments.indicator.geo.region&#95;name | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Nom lisible de région ; location.region OCSF attend le code de subdivision. La sélection correspondante est geo-region-code..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

