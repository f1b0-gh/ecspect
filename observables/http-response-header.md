---
type: reference
title: "Observable : http-response-header"
---

# Observable : http-response-header

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [http-response-header-name](../observables/http-response-header-name.md) | Requis |
| [http-response-header-value](../observables/http-response-header-value.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.http&#95;response&#95;headers.name](../targets.md?field=event.ecspect.http_response_headers.name) | event.ecspect.http&#95;response&#95;headers | Valeur du champ |
| [event.ecspect.http&#95;response&#95;headers.value](../targets.md?field=event.ecspect.http_response_headers.value) | event.ecspect.http&#95;response&#95;headers | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| http-response-header-name | [event.ecspect.http&#95;response&#95;headers.name](../targets.md?field=event.ecspect.http_response_headers.name) | Requis |
| http-response-header-value | [event.ecspect.http&#95;response&#95;headers.value](../targets.md?field=event.ecspect.http_response_headers.value) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Méthode ou en-tête HTTP et composants ; pas de type observable HTTP Header autonome. La spécialisation conditionnelle User-Agent est rapprochée séparément ; un en-tête arbitraire ne reçoit pas son type..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

