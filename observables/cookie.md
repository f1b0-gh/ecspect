---
type: reference
title: "Observable : cookie"
---

# Observable : cookie

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [cookie-name](../observables/cookie-name.md) | Requis |
| [cookie-value](../observables/cookie-value.md) | Requis |
| [cookie-domain](../observables/cookie-domain.md) | Facultatif |
| [cookie-path](../observables/cookie-path.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.http&#95;cookies.domain](../targets.md?field=event.ecspect.http_cookies.domain) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.http&#95;only](../targets.md?field=event.ecspect.http_cookies.http_only) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.name](../targets.md?field=event.ecspect.http_cookies.name) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.path](../targets.md?field=event.ecspect.http_cookies.path) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.samesite](../targets.md?field=event.ecspect.http_cookies.samesite) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.secure](../targets.md?field=event.ecspect.http_cookies.secure) | event.ecspect.http&#95;cookies | Valeur du champ |
| [event.ecspect.http&#95;cookies.value](../targets.md?field=event.ecspect.http_cookies.value) | event.ecspect.http&#95;cookies | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cookie-name | [event.ecspect.http&#95;cookies.name](../targets.md?field=event.ecspect.http_cookies.name) | Requis |
| cookie-value | [event.ecspect.http&#95;cookies.value](../targets.md?field=event.ecspect.http_cookies.value) | Requis |
| cookie-domain | [event.ecspect.http&#95;cookies.domain](../targets.md?field=event.ecspect.http_cookies.domain) | Facultatif |
| cookie-path | [event.ecspect.http&#95;cookies.path](../targets.md?field=event.ecspect.http_cookies.path) | Facultatif |


Contexte déclaré :

- [event.ecspect.http&#95;cookies.http&#95;only](../targets.md?field=event.ecspect.http_cookies.http_only) ; propriétaire event.ecspect.http&#95;cookies ; Valeur du champ.
- [event.ecspect.http&#95;cookies.samesite](../targets.md?field=event.ecspect.http_cookies.samesite) ; propriétaire event.ecspect.http&#95;cookies ; Valeur du champ.
- [event.ecspect.http&#95;cookies.secure](../targets.md?field=event.ecspect.http_cookies.secure) ; propriétaire event.ecspect.http&#95;cookies ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Cookies et composants HTTP : aucun type observable Cookie autonome dans l’énumération OCSF 1.9. Leur éventuelle présence dans un objet HTTP ne rend pas ce composite équivalent à un Endpoint ou à une URL..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

