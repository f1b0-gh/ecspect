---
type: reference
title: "Observable : http-user-agent-header"
---

# Observable : http-user-agent-header

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : request.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [http-request-header](../observables/http-request-header.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.http&#95;request&#95;headers.name](../targets.md?field=event.ecspect.http_request_headers.name) | event.ecspect.http&#95;request&#95;headers | Valeur du champ |
| [event.ecspect.http&#95;request&#95;headers.value](../targets.md?field=event.ecspect.http_request_headers.value) | event.ecspect.http&#95;request&#95;headers | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| http-request-header-name | [event.ecspect.http&#95;request&#95;headers.name](../targets.md?field=event.ecspect.http_request_headers.name) | Requis |
| http-request-header-value | [event.ecspect.http&#95;request&#95;headers.value](../targets.md?field=event.ecspect.http_request_headers.value) | Requis |

Conditions :

- [event.ecspect.http&#95;request&#95;headers.name](../targets.md?field=event.ecspect.http_request_headers.name) = user-agent ; comparaison ASCII sans casse.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [16 — HTTP User-Agent](../ocsf-observables/16.md) | conditionnelle&#95;sur&#95;valeur | Valeur native ou en-tête HTTP spécialisé par condition sur son nom ; conserver cette condition. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.attributes.user&#95;agent |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

