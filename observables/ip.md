---
type: reference
title: "Observable : ip"
---

# Observable : ip

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : ip.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.ip | client | Valeur du champ |
| client.nat.ip | client.nat | Valeur du champ |
| [destination.ip](../targets.md?field=destination.ip) | destination | Valeur du champ |
| [destination.nat.ip](../targets.md?field=destination.nat.ip) | destination.nat | Valeur du champ |
| dns.resolved&#95;ip | dns | Valeur du champ |
| [host.ip](../targets.md?field=host.ip) | host | Valeur du champ |
| [host.target.ip](../targets.md?field=host.target.ip) | host.target | Valeur du champ |
| [related.ip](../targets.md?field=related.ip) | related | Valeur du champ |
| server.ip | server | Valeur du champ |
| server.nat.ip | server.nat | Valeur du champ |
| [source.ip](../targets.md?field=source.ip) | source | Valeur du champ |
| [source.nat.ip](../targets.md?field=source.nat.ip) | source.nat | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [source.ip](../targets.md?field=source.ip) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [source.nat.ip](../targets.md?field=source.nat.ip) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [destination.ip](../targets.md?field=destination.ip) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [destination.nat.ip](../targets.md?field=destination.nat.ip) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | client.ip | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | client.nat.ip | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | server.ip | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | server.nat.ip | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [host.ip](../targets.md?field=host.ip) | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [host.target.ip](../targets.md?field=host.target.ip) | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | dns.resolved&#95;ip | Requis |


### Alternative 12 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [related.ip](../targets.md?field=related.ip) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [2 — IP Address](../ocsf-observables/2.md) | conditionnelle&#95;sur&#95;valeur | Adresses IP ; préserver rôle, NAT, occurrence et éventuelle résolution de référence. Un CIDR n’est pas une adresse IP seule. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.ip&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

