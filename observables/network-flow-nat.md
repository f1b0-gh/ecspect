---
type: reference
title: "Observable : network-flow-nat"
---

# Observable : network-flow-nat

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [ip-src-nat](../observables/ip-src-nat.md) | Requis |
| [ip-dst-nat](../observables/ip-dst-nat.md) | Requis |
| [network-transport](../observables/network-transport.md) | Requis |
| [port-src-nat](../observables/port-src-nat.md) | Facultatif |
| [port-dst-nat](../observables/port-dst-nat.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [destination.nat.ip](../targets.md?field=destination.nat.ip) | destination.nat | Valeur du champ |
| [destination.nat.port](../targets.md?field=destination.nat.port) | destination.nat | Valeur du champ |
| [network.protocol](../targets.md?field=network.protocol) | network | Valeur du champ |
| [network.transport](../targets.md?field=network.transport) | network | Valeur du champ |
| [source.nat.ip](../targets.md?field=source.nat.ip) | source.nat | Valeur du champ |
| [source.nat.port](../targets.md?field=source.nat.port) | source.nat | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même flux réseau

| Composant | Champ | Présence |
| --- | --- | --- |
| ip-dst-nat | [destination.nat.ip](../targets.md?field=destination.nat.ip) | Requis |
| ip-src-nat | [source.nat.ip](../targets.md?field=source.nat.ip) | Requis |
| network-transport | [network.transport](../targets.md?field=network.transport) | Requis |
| port-dst-nat | [destination.nat.port](../targets.md?field=destination.nat.port) | Facultatif |
| port-src-nat | [source.nat.port](../targets.md?field=source.nat.port) | Facultatif |


Contexte déclaré :

- [network.protocol](../targets.md?field=network.protocol) ; propriétaire network ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Composition orientée de deux endpoints, avec leurs rôles et NAT ; OCSF propose le type Endpoint, pas un type observable de flux composite. Ne pas réduire deux endpoints à un seul..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

