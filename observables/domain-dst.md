---
type: reference
title: "Observable : domain-dst"
---

# Observable : domain-dst

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : destination.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [destination.domain](../targets.md?field=destination.domain) | destination | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-dst | [destination.domain](../targets.md?field=destination.domain) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [20 — Endpoint](../ocsf-observables/20.md) | non&#95;objet&#95;complet | ip-port projette IP/port d’un même endpoint, pas un flux à deux endpoints. Pour host, seuls host/host.target.hostname et .id qualifiés sont projetés vers Device.hostname/uid ; related.hosts et host.name ne prouvent pas ces deux propriétés. La sélection distincte host-name projette Device.name lorsque le producteur qualifie ce nom alternatif/administratif, jamais hostname. domain-src/dst/client/server projettent Network Endpoint.domain du propriétaire correspondant, sous la qualification du domaine d’endpoint, sans déduire une identité de machine. Ces sélections ne reconstruisent aucun objet complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.network&#95;endpoint.attributes.domain |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

