---
type: reference
title: "Observable : regkey"
---

# Observable : regkey

[Observables](../observables.md) · [Catalogue](../index.md)

Native key and full registry path have distinct meanings; preserve field identity and hive/value context.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [registry.key](../targets.md?field=registry.key) | registry | Valeur du champ |
| [registry.path](../targets.md?field=registry.path) | registry | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| regkey | [registry.key](../targets.md?field=registry.key) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| regkey | [registry.path](../targets.md?field=registry.path) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : contexte&#95;de&#95;composition. Motif : Ruche, clé sans ruche et chemin éventuellement suffixé par une valeur gardent des sens distincts. registry-key-path qualifie le chemin complet de clé ; registry-value conserve séparément ruche/clé/nom. Aucun assemblage implicite..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

