---
type: reference
title: "Observable : registry-value"
---

# Observable : registry-value

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [registry-hive](../observables/registry-hive.md) | Requis |
| [registry-key](../observables/registry-key.md) | Requis |
| [registry-value-name](../observables/registry-value-name.md) | Requis |
| [registry-value-type](../observables/registry-value-type.md) | Facultatif |
| [registry-data-string](../observables/registry-data-string.md) | Facultatif |
| [registry-data-bytes](../observables/registry-data-bytes.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [registry.data.bytes](../targets.md?field=registry.data.bytes) | registry | Valeur du champ |
| [registry.data.strings](../targets.md?field=registry.data.strings) | registry | Valeur du champ |
| [registry.data.type](../targets.md?field=registry.data.type) | registry | Valeur du champ |
| [registry.hive](../targets.md?field=registry.hive) | registry | Valeur du champ |
| [registry.key](../targets.md?field=registry.key) | registry | Valeur du champ |
| [registry.value](../targets.md?field=registry.value) | registry | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| registry-hive | [registry.hive](../targets.md?field=registry.hive) | Requis |
| registry-key | [registry.key](../targets.md?field=registry.key) | Requis |
| registry-value-name | [registry.value](../targets.md?field=registry.value) | Requis |
| registry-data-bytes | [registry.data.bytes](../targets.md?field=registry.data.bytes) | Facultatif |
| registry-data-string | [registry.data.strings](../targets.md?field=registry.data.strings) | Facultatif |
| registry-value-type | [registry.data.type](../targets.md?field=registry.data.type) | Facultatif |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [29 — Registry Value](../ocsf-observables/29.md) | non&#95;objet&#95;complet | Composition ruche/clé/nom de valeur, avec type/données facultatifs ; pas une conversion complète de l’objet Registry Value. path exige un assemblage explicite ruche/clé ; type requiert la correspondance des vocabulaires source. Les données binaires exigent un encodage compatible. Cet export ne réalise pas ces conversions. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.win/reg&#95;value.attributes.path, objects.win/reg&#95;value.attributes.name, objects.win/reg&#95;value.attributes.type, objects.win/reg&#95;value.attributes.reg&#95;string&#95;list&#95;data, objects.win/reg&#95;value.attributes.reg&#95;binary&#95;data |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

