---
type: reference
title: "Observable : host-id"
---

# Observable : host-id

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [host.id](../targets.md?field=host.id) | host | Valeur du champ |
| [host.target.id](../targets.md?field=host.target.id) | host.target | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| host-id | [host.id](../targets.md?field=host.id) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| host-id | [host.target.id](../targets.md?field=host.target.id) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [47 — Device Object: uid](../ocsf-observables/47.md) | conditionnelle&#95;sur&#95;valeur | host.id/host.target.id lorsque le Device OCSF représente cet hôte ; device.id via la référence mobile&#95;device&#95;uid lorsque l’observation désigne cet appareil. La garde référence ne certifie pas à elle seule la vérité du rôle producteur. | Un UID de ressource non qualifié comme Device, un numéro de série ou une adresse IP ne sont pas substitués au device UID. | objects.device.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

