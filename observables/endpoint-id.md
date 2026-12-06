---
type: reference
title: "Observable : endpoint-id"
---

# Observable : endpoint-id

[Observables](../observables.md) · [Catalogue](../index.md)

Explicit endpoint identity reference. Neither an IP/port pair nor an unqualified host ID establishes this role.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | event.ecspect.observable&#95;observation | endpoint-id : Référence observable&#95;target&#95;endpoint&#95;uid&#95;value vers entity.target.id, contexte events/identity/authentication |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| endpoint-id | [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [48 — Network Endpoint Object: uid](../ocsf-observables/48.md) | conditionnelle&#95;sur&#95;valeur | Références qualifiées target&#95;endpoint&#95;uid, host&#95;device&#95;uid et endpoint&#95;instance&#95;uid &#40;cloud/origin/target&#41;. Le même propriétaire est contrôlé ; les bindings multitypes exigent en plus la qualification sémantique Network Endpoint de la source. Le type source observable&#95;type reste distinct du discriminant value&#95;binding. | IP/port, host.id et cloud.instance.id nus ne prouvent pas ce rôle ; aucun rapprochement de deux endpoints distincts. | objects.network&#95;endpoint.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

