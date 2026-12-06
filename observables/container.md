---
type: reference
title: "Observable : container"
---

# Observable : container

[Observables](../observables.md) · [Catalogue](../index.md)

Observed container instance and optional same-owner image context. Does not reconstruct a complete OCSF Container object.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [container-id](../observables/container-id.md) | Requis |
| [container-name](../observables/container-name.md) | Facultatif |
| [container-image-name](../observables/container-image-name.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [container.id](../targets.md?field=container.id) | container | Valeur du champ |
| [container.image.hash.all](../targets.md?field=container.image.hash.all) | container | Valeur du champ |
| [container.image.name](../targets.md?field=container.image.name) | container | Valeur du champ |
| [container.image.tag](../targets.md?field=container.image.tag) | container | Valeur du champ |
| [container.name](../targets.md?field=container.name) | container | Valeur du champ |
| [container.runtime](../targets.md?field=container.runtime) | container | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| container-id | [container.id](../targets.md?field=container.id) | Requis |
| container-image-name | [container.image.name](../targets.md?field=container.image.name) | Facultatif |
| container-name | [container.name](../targets.md?field=container.name) | Facultatif |


Contexte déclaré :

- [container.image.hash.all](../targets.md?field=container.image.hash.all) ; propriétaire container ; Valeur du champ.
- [container.image.tag](../targets.md?field=container.image.tag) ; propriétaire container ; Valeur du champ.
- [container.runtime](../targets.md?field=container.runtime) ; propriétaire container ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [27 — Container](../ocsf-observables/27.md) | non&#95;objet&#95;complet | Le composite exige un container.id et conserve nom, runtime et image du même propriétaire. Les primitives restent disponibles sans cet ID. Identité du conteneur et identité de son image restent distinctes ; l’objet OCSF complet n’est pas reconstruit. La propriété image est une projection de nom/digests/tag uniquement, pas un objet Image complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.container.attributes.uid, objects.container.attributes.name, objects.container.attributes.runtime, objects.container.attributes.image |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

