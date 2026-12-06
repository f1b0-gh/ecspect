---
type: reference
title: "Observable : user-role-name"
---

# Observable : user-role-name

[Observables](../observables.md) · [Catalogue](../index.md)

Assigned role names; assignment alone does not establish a standalone IAM role object or identifier.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [user.effective.roles](../targets.md?field=user.effective.roles) | user.effective | Valeur du champ |
| [user.roles](../targets.md?field=user.roles) | user | Valeur du champ |
| [user.target.roles](../targets.md?field=user.target.roles) | user.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-role-name | [user.roles](../targets.md?field=user.roles) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-role-name | [user.target.roles](../targets.md?field=user.target.roles) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| user-role-name | [user.effective.roles](../targets.md?field=user.effective.roles) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Rôle attribué dans user.roles sans qualification autonome IAM. La route iam-role-name exige la référence et la variante IAM Role ; ne pas convertir une chaîne de rôle arbitraire en ce type..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

