---
type: reference
title: "Observable : user"
---

# Observable : user

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [client.user.id](../targets.md?field=client.user.id) | client.user | Valeur du champ |
| [client.user.name](../targets.md?field=client.user.name) | client.user | Valeur du champ |
| [destination.user.id](../targets.md?field=destination.user.id) | destination.user | Valeur du champ |
| [destination.user.name](../targets.md?field=destination.user.name) | destination.user | Valeur du champ |
| [related.user](../targets.md?field=related.user) | related | Valeur du champ |
| [server.user.id](../targets.md?field=server.user.id) | server.user | Valeur du champ |
| [server.user.name](../targets.md?field=server.user.name) | server.user | Valeur du champ |
| [source.user.id](../targets.md?field=source.user.id) | source.user | Valeur du champ |
| [source.user.name](../targets.md?field=source.user.name) | source.user | Valeur du champ |
| [user.effective.id](../targets.md?field=user.effective.id) | user.effective | Valeur du champ |
| [user.effective.name](../targets.md?field=user.effective.name) | user.effective | Valeur du champ |
| [user.id](../targets.md?field=user.id) | user | Valeur du champ |
| [user.name](../targets.md?field=user.name) | user | Valeur du champ |
| [user.target.id](../targets.md?field=user.target.id) | user.target | Valeur du champ |
| [user.target.name](../targets.md?field=user.target.name) | user.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.name](../targets.md?field=user.name) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.id](../targets.md?field=user.id) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.target.name](../targets.md?field=user.target.name) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.target.id](../targets.md?field=user.target.id) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.effective.name](../targets.md?field=user.effective.name) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [user.effective.id](../targets.md?field=user.effective.id) | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [source.user.name](../targets.md?field=source.user.name) | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [source.user.id](../targets.md?field=source.user.id) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [destination.user.name](../targets.md?field=destination.user.name) | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [destination.user.id](../targets.md?field=destination.user.id) | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [client.user.name](../targets.md?field=client.user.name) | Requis |


### Alternative 12 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [client.user.id](../targets.md?field=client.user.id) | Requis |


### Alternative 13 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [server.user.name](../targets.md?field=server.user.name) | Requis |


### Alternative 14 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [server.user.id](../targets.md?field=server.user.id) | Requis |


### Alternative 15 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user | [related.user](../targets.md?field=related.user) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [21 — User](../ocsf-observables/21.md) | non&#95;objet&#95;complet | Facettes d’un utilisateur et de son compte qualifié par domaine. Les composites account-&#42; ne désignent pas implicitement l’objet Account cloud/tenant OCSF. Pour user, related.user sans qualification reste exclu. account-&#42; projette les composants name/uid/domain sans les concaténer. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.user.attributes.name, objects.user.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

