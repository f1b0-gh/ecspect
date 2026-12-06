---
type: reference
title: "Observable : http-host"
---

# Observable : http-host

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

- [event.ecspect.http&#95;request&#95;headers.name](../targets.md?field=event.ecspect.http_request_headers.name) = host ; comparaison ASCII sans casse.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Nom DNS, domaine d’endpoint, SNI ou autorité HTTP selon le champ : aucune identité automatique avec un hostname de machine. HTTP Host peut aussi porter un port ; conserver le sens natif sans lui attribuer le type Hostname par défaut..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

