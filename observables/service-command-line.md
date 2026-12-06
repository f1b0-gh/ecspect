---
type: reference
title: "Observable : service-command-line"
---

# Observable : service-command-line

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.service.command&#95;line](../targets.md?field=ecspect.target.service.command_line) | ecspect.target.service | Valeur du champ |
| [ecspect.target.service&#95;observation.command&#95;line](../targets.md?field=ecspect.target.service_observation.command_line) | ecspect.target.service&#95;observation | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| service-command-line | [ecspect.target.service.command&#95;line](../targets.md?field=ecspect.target.service.command_line) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| service-command-line | [ecspect.target.service&#95;observation.command&#95;line](../targets.md?field=ecspect.target.service_observation.command_line) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [13 — Command Line](../ocsf-observables/13.md) | conditionnelle&#95;sur&#95;valeur | Lignes de commande conservées dans leur propriétaire : processus/parent, service/service&#95;observation et job&#95;action. Une absence ne devient jamais la chaîne vide qu’OCSF peut utiliser pour une commande inconnue. | Aucune reconstruction depuis executable/args ; les autres propriétaires non sélectionnés restent hors périmètre. | dictionary.attributes.cmd&#95;line |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

