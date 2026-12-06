---
type: reference
title: "Observable : iam-role-name"
---

# Observable : iam-role-name

[Observables](../observables.md) · [Catalogue](../index.md)

Explicit IAM role occurrence, distinct from a role assignment, group or user.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | event.ecspect.observable&#95;observation | iam-role-name : Référence observable&#95;iam&#95;role&#95;name&#95;value vers entity.target.name, contexte events/identity/authentication |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| iam-role-name | [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [49 — IAM Role Object: name](../ocsf-observables/49.md) | conditionnelle&#95;sur&#95;valeur | Nom du rôle IAM sélectionné par référence iam&#95;role&#95;name avec variante cible iam&#95;role. Le type observable vise la seule propriété name : les autres propriétés de l’objet IAM Role ne sont pas nécessaires à cette correspondance. | Un groupe, un nom utilisateur ou une chaîne user.roles non qualifiée comme nom de rôle IAM ne sont pas équivalents. | objects.iam&#95;role.attributes.name |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

