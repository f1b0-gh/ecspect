---
type: reference
title: "Observable : group-name"
---

# Observable : group-name

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [group.name](../targets.md?field=group.name) | group | Valeur du champ |
| process.group.name | process.group | Valeur du champ |
| process.parent.group.name | process.parent.group | Valeur du champ |
| [user.effective.group.name](../targets.md?field=user.effective.group.name) | user.effective.group | Valeur du champ |
| [user.group.name](../targets.md?field=user.group.name) | user.group | Valeur du champ |
| [user.target.group.name](../targets.md?field=user.target.group.name) | user.target.group | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | [group.name](../targets.md?field=group.name) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | [user.group.name](../targets.md?field=user.group.name) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | [user.target.group.name](../targets.md?field=user.target.group.name) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | [user.effective.group.name](../targets.md?field=user.effective.group.name) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | process.group.name | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| group-name | process.parent.group.name | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [32 — Group Object: name](../ocsf-observables/32.md) | conditionnelle&#95;sur&#95;valeur | Noms de groupes natifs avec propriétaires group, user, cible/effectif et processus/parent distincts ; ni rôle IAM ni nom utilisateur. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.group.attributes.name |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

