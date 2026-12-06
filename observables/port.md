---
type: reference
title: "Observable : port"
---

# Observable : port

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : port.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.nat.port | client.nat | Valeur du champ |
| client.port | client | Valeur du champ |
| [destination.nat.port](../targets.md?field=destination.nat.port) | destination.nat | Valeur du champ |
| [destination.port](../targets.md?field=destination.port) | destination | Valeur du champ |
| server.nat.port | server.nat | Valeur du champ |
| server.port | server | Valeur du champ |
| [source.nat.port](../targets.md?field=source.nat.port) | source.nat | Valeur du champ |
| [source.port](../targets.md?field=source.port) | source | Valeur du champ |
| threat.enrichments.indicator.url.port | threat.enrichments.indicator.url | Valeur du champ |
| [threat.indicator.url.port](../targets.md?field=threat.indicator.url.port) | threat.indicator.url | Valeur du champ |
| [url.port](../targets.md?field=url.port) | url | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [source.port](../targets.md?field=source.port) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [source.nat.port](../targets.md?field=source.nat.port) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [destination.port](../targets.md?field=destination.port) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [destination.nat.port](../targets.md?field=destination.nat.port) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | client.port | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | client.nat.port | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | server.port | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | server.nat.port | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [url.port](../targets.md?field=url.port) | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | [threat.indicator.url.port](../targets.md?field=threat.indicator.url.port) | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| port | threat.enrichments.indicator.url.port | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [11 — Port](../ocsf-observables/11.md) | conditionnelle&#95;sur&#95;valeur | Ports avec rôle et contexte NAT conservés. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.port&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

