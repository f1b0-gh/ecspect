---
type: reference
title: "Observable : registry-key-path"
---

# Observable : registry-key-path

[Observables](../observables.md) · [Catalogue](../index.md)

Full key path explicitly classified by the source reference. A bare registry.key or registry.path may omit the hive or include a value suffix and is not selected.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | event.ecspect.observable&#95;observation | registry-key-path : Référence observable&#95;registry&#95;key&#95;path&#95;value vers registry.path, contexte events/identity/authentication |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| registry-key-path | [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [28 — Registry Key](../ocsf-observables/28.md) | non&#95;objet&#95;complet | Projection de reg&#95;key.path via registry-key-path et sa référence qualifiée, sans suffixe de valeur ; les métadonnées de clé restent hors projection. | registry.key seul exclut la ruche ; registry.path nu peut désigner une valeur. Aucun retrait de suffixe ni assemblage de chemin n’est deviné. | objects.win/reg&#95;key.attributes.path |
| [46 — Registry Key Path](../ocsf-observables/46.md) | conditionnelle&#95;sur&#95;valeur | Chemin complet de clé sélectionné par observable&#95;registry&#95;key&#95;path&#95;value vers registry.path avec garde native&#95;ref. Le producteur doit avoir qualifié un chemin de clé incluant la ruche, sans suffixe de nom de valeur. | registry.key seul exclut la ruche ; registry.path nu peut désigner une valeur. Aucun retrait de suffixe ni assemblage de chemin n’est deviné. | dictionary.types.attributes.reg&#95;key&#95;path&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

