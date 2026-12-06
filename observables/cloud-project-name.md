---
type: reference
title: "Observable : cloud-project-name"
---

# Observable : cloud-project-name

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [cloud.origin.project.name](../targets.md?field=cloud.origin.project.name) | cloud.origin | Valeur du champ |
| [cloud.project.name](../targets.md?field=cloud.project.name) | cloud | Valeur du champ |
| [cloud.target.project.name](../targets.md?field=cloud.target.project.name) | cloud.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-name | [cloud.project.name](../targets.md?field=cloud.project.name) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-name | [cloud.origin.project.name](../targets.md?field=cloud.origin.project.name) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-name | [cloud.target.project.name](../targets.md?field=cloud.target.project.name) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [34 — Account Object: name](../ocsf-observables/34.md) | conditionnelle&#95;sur&#95;valeur | Nom de compte cloud, de projet lorsqu’il représente le compte OCSF, ou nom système/organisation sélectionné par les contrats user&#95;account&#95;name&#42;/cloud&#95;account&#95;name&#95;organization. Les références exigent le binding et native&#95;ref du même propriétaire. Compte et utilisateur restent distincts sans cette qualification. Chaque rôle a sa définition distincte : une même déclaration de champ conserve une seule autorité de référence. | account-name &#40;nom utilisateur + domaine&#41;, user.name et organization.name nus ne suffisent pas ; un projet quelconque ne devient pas automatiquement un compte. | objects.account.attributes.name |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

