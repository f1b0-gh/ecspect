---
type: reference
title: "Observable : process-pid"
---

# Observable : process-pid

[Observables](../observables.md) · [Catalogue](../index.md)

Native signed 64-bit PID, not an instance identity. Reuse across hosts and time remains possible; retain the occurrence owner.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : integer.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [process.parent.pid](../targets.md?field=process.parent.pid) | process.parent | Valeur du champ |
| [process.pid](../targets.md?field=process.pid) | process | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| process-pid | [process.pid](../targets.md?field=process.pid) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| process-pid | [process.parent.pid](../targets.md?field=process.parent.pid) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [15 — Process ID](../ocsf-observables/15.md) | conditionnelle&#95;sur&#95;valeur | PID natif entier signé 64 bits, distinct de process.entity&#95;id &#40;39&#41;. Le PID peut être réutilisé et ne fournit aucune unicité hors de son hôte et de son instant ; le composite process conserve le contexte d’instance. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.attributes.pid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

