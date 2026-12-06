---
type: reference
title: "Observable : observed-hostname"
---

# Observable : observed-hostname

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | event.ecspect.observable&#95;observation | observed-hostname : Référence observable&#95;seen&#95;hostname&#95;value vers related.hosts, contexte events/identity/authentication |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| observed-hostname | [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [1 — Hostname](../ocsf-observables/1.md) | conditionnelle&#95;sur&#95;valeur | Nom réseau de l’hôte dans host.hostname/host.target.hostname, ou related.hosts sélectionné par la référence qualifiée seen&#95;hostname. Qualification du producteur et syntaxe hostname OCSF nécessaires ; aucune normalisation implicite. | host.name libre, domaines DNS quelconques, propriétaires de réponses DNS, SNI et related.hosts sans référence seen&#95;hostname ne prouvent pas un nom de machine. | dictionary.types.attributes.hostname&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

