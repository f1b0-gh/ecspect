---
type: reference
title: "Observable : domain"
---

# Observable : domain

[Observables](../observables.md) · [Catalogue](../index.md)

Domain or DNS name in its declared owner. URL hosts, which may be IP literals, are exposed separately as uri-host.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.domain | client | Valeur du champ |
| [destination.domain](../targets.md?field=destination.domain) | destination | Valeur du champ |
| [dns.answers.name](../targets.md?field=dns.answers.name) | dns.answers | Valeur du champ |
| [dns.question.name](../targets.md?field=dns.question.name) | dns.question | Valeur du champ |
| server.domain | server | Valeur du champ |
| [source.domain](../targets.md?field=source.domain) | source | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | [source.domain](../targets.md?field=source.domain) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | [destination.domain](../targets.md?field=destination.domain) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | client.domain | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | server.domain | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | [dns.question.name](../targets.md?field=dns.question.name) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain | [dns.answers.name](../targets.md?field=dns.answers.name) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Nom DNS, domaine d’endpoint, SNI ou autorité HTTP selon le champ : aucune identité automatique avec un hostname de machine. HTTP Host peut aussi porter un port ; conserver le sens natif sans lui attribuer le type Hostname par défaut..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

