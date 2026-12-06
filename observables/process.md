---
type: reference
title: "Observable : process"
---

# Observable : process

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [process-id](../observables/process-id.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [process.entity&#95;id](../targets.md?field=process.entity_id) | process | Valeur du champ |
| [process.parent.entity&#95;id](../targets.md?field=process.parent.entity_id) | process.parent | Valeur du champ |
| [process.parent.pid](../targets.md?field=process.parent.pid) | process.parent | Valeur du champ |
| [process.parent.start](../targets.md?field=process.parent.start) | process.parent | Valeur du champ |
| [process.pid](../targets.md?field=process.pid) | process | Valeur du champ |
| [process.start](../targets.md?field=process.start) | process | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| process-id | [process.entity&#95;id](../targets.md?field=process.entity_id) | Requis |


Contexte déclaré :

- [process.pid](../targets.md?field=process.pid) ; propriétaire process ; Valeur du champ.
- [process.start](../targets.md?field=process.start) ; propriétaire process ; Valeur du champ.

### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| process-id | [process.parent.entity&#95;id](../targets.md?field=process.parent.entity_id) | Requis |


Contexte déclaré :

- [process.parent.pid](../targets.md?field=process.parent.pid) ; propriétaire process.parent ; Valeur du champ.
- [process.parent.start](../targets.md?field=process.parent.start) ; propriétaire process.parent ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [25 — Process](../ocsf-observables/25.md) | non&#95;objet&#95;complet | Identité d’instance avec PID/début en contexte ; ne représente pas tout l’objet Process. process.start exige une conversion explicite vers l’horodatage OCSF ; aucune conversion de date n’est exécutée par cet export. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.process.attributes.uid, objects.process.attributes.pid, objects.process.attributes.created&#95;time |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

