---
type: reference
title: "Observable : cloud-project-id"
---

# Observable : cloud-project-id

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [cloud.origin.project.id](../targets.md?field=cloud.origin.project.id) | cloud.origin | Valeur du champ |
| [cloud.project.id](../targets.md?field=cloud.project.id) | cloud | Valeur du champ |
| [cloud.target.project.id](../targets.md?field=cloud.target.project.id) | cloud.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-id | [cloud.project.id](../targets.md?field=cloud.project.id) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-id | [cloud.origin.project.id](../targets.md?field=cloud.origin.project.id) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| cloud-project-id | [cloud.target.project.id](../targets.md?field=cloud.target.project.id) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [35 — Account Object: uid](../ocsf-observables/35.md) | conditionnelle&#95;sur&#95;valeur | UID de compte cloud, de projet lorsqu’il représente le compte OCSF, ou UID système/organisation sélectionné par les contrats user&#95;account&#95;uid&#42;/cloud&#95;account&#95;uid&#95;organization. La référence vérifie binding, type et propriétaire ; conserver l’espace d’identité source. Chaque rôle a sa définition distincte : une même déclaration de champ conserve une seule autorité de référence. | account-id, user.id ou organization.id nus ne sont pas des UID de compte génériques ; un identifiant de projet exige sa qualification de compte. | objects.account.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

