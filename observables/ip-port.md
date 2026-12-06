---
type: reference
title: "Observable : ip-port"
---

# Observable : ip-port

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [ip](../observables/ip.md) | Requis |
| [port](../observables/port.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.ip | client | Valeur du champ |
| client.nat.ip | client.nat | Valeur du champ |
| client.nat.port | client.nat | Valeur du champ |
| client.port | client | Valeur du champ |
| [destination.ip](../targets.md?field=destination.ip) | destination | Valeur du champ |
| [destination.nat.ip](../targets.md?field=destination.nat.ip) | destination.nat | Valeur du champ |
| [destination.nat.port](../targets.md?field=destination.nat.port) | destination.nat | Valeur du champ |
| [destination.port](../targets.md?field=destination.port) | destination | Valeur du champ |
| server.ip | server | Valeur du champ |
| server.nat.ip | server.nat | Valeur du champ |
| server.nat.port | server.nat | Valeur du champ |
| server.port | server | Valeur du champ |
| [source.ip](../targets.md?field=source.ip) | source | Valeur du champ |
| [source.nat.ip](../targets.md?field=source.nat.ip) | source.nat | Valeur du champ |
| [source.nat.port](../targets.md?field=source.nat.port) | source.nat | Valeur du champ |
| [source.port](../targets.md?field=source.port) | source | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [source.ip](../targets.md?field=source.ip) | Requis |
| port | [source.port](../targets.md?field=source.port) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [source.nat.ip](../targets.md?field=source.nat.ip) | Requis |
| port | [source.nat.port](../targets.md?field=source.nat.port) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [destination.ip](../targets.md?field=destination.ip) | Requis |
| port | [destination.port](../targets.md?field=destination.port) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | [destination.nat.ip](../targets.md?field=destination.nat.ip) | Requis |
| port | [destination.nat.port](../targets.md?field=destination.nat.port) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | client.ip | Requis |
| port | client.port | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | client.nat.ip | Requis |
| port | client.nat.port | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | server.ip | Requis |
| port | server.port | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ip | server.nat.ip | Requis |
| port | server.nat.port | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [20 — Endpoint](../ocsf-observables/20.md) | non&#95;objet&#95;complet | ip-port projette IP/port d’un même endpoint, pas un flux à deux endpoints. Pour host, seuls host/host.target.hostname et .id qualifiés sont projetés vers Device.hostname/uid ; related.hosts et host.name ne prouvent pas ces deux propriétés. La sélection distincte host-name projette Device.name lorsque le producteur qualifie ce nom alternatif/administratif, jamais hostname. domain-src/dst/client/server projettent Network Endpoint.domain du propriétaire correspondant, sous la qualification du domaine d’endpoint, sans déduire une identité de machine. Ces sélections ne reconstruisent aucun objet complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.network&#95;endpoint.attributes.ip, objects.network&#95;endpoint.attributes.port |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

