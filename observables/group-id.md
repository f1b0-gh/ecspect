---
type: reference
title: "Observable : group-id"
---

# Observable : group-id

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [group.id](../targets.md?field=group.id) | group | Valeur du champ |
| [process.group.id](../targets.md?field=process.group.id) | process.group | Valeur du champ |
| [process.parent.group.id](../targets.md?field=process.parent.group.id) | process.parent.group | Valeur du champ |
| [user.effective.group.id](../targets.md?field=user.effective.group.id) | user.effective.group | Valeur du champ |
| [user.group.id](../targets.md?field=user.group.id) | user.group | Valeur du champ |
| [user.target.group.id](../targets.md?field=user.target.group.id) | user.target.group | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [group.id](../targets.md?field=group.id) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [user.group.id](../targets.md?field=user.group.id) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [user.target.group.id](../targets.md?field=user.target.group.id) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [user.effective.group.id](../targets.md?field=user.effective.group.id) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [process.group.id](../targets.md?field=process.group.id) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-id | [process.parent.group.id](../targets.md?field=process.parent.group.id) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [33 — Group Object: uid](../ocsf-observables/33.md) | conditionnelle&#95;sur&#95;valeur | Identifiants de groupes natifs avec propriétaires distincts ; l’espace d’identification dépend de la source, sans unicité globale supposée. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.group.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

