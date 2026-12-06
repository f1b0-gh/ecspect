---
type: reference
title: "Observable : user-name"
---

# Observable : user-name

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [client.user.name](../targets.md?field=client.user.name) | client.user | Valeur du champ |
| [destination.user.name](../targets.md?field=destination.user.name) | destination.user | Valeur du champ |
| [process.parent.user.name](../targets.md?field=process.parent.user.name) | process.parent.user | Valeur du champ |
| [process.user.name](../targets.md?field=process.user.name) | process.user | Valeur du champ |
| [server.user.name](../targets.md?field=server.user.name) | server.user | Valeur du champ |
| [source.user.name](../targets.md?field=source.user.name) | source.user | Valeur du champ |
| [user.effective.name](../targets.md?field=user.effective.name) | user.effective | Valeur du champ |
| [user.name](../targets.md?field=user.name) | user | Valeur du champ |
| [user.target.name](../targets.md?field=user.target.name) | user.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [user.name](../targets.md?field=user.name) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [user.target.name](../targets.md?field=user.target.name) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [user.effective.name](../targets.md?field=user.effective.name) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [source.user.name](../targets.md?field=source.user.name) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [destination.user.name](../targets.md?field=destination.user.name) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [client.user.name](../targets.md?field=client.user.name) | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [server.user.name](../targets.md?field=server.user.name) | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [process.user.name](../targets.md?field=process.user.name) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-name | [process.parent.user.name](../targets.md?field=process.parent.user.name) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [4 — User Name](../ocsf-observables/4.md) | conditionnelle&#95;sur&#95;valeur | Noms d’utilisateur dans leur rôle natif ; ne pas substituer un identifiant. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.username&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

