---
type: reference
title: "Observable : file-directory"
---

# Observable : file-directory

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [file.directory](../targets.md?field=file.directory) | file | Valeur du champ |
| [threat.enrichments.indicator.file.directory](../targets.md?field=threat.enrichments.indicator.file.directory) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.indicator.file.directory](../targets.md?field=threat.indicator.file.directory) | threat.indicator.file | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| file-directory | [file.directory](../targets.md?field=file.directory) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| file-directory | [threat.indicator.file.directory](../targets.md?field=threat.indicator.file.directory) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| file-directory | [threat.enrichments.indicator.file.directory](../targets.md?field=threat.enrichments.indicator.file.directory) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [24 — File](../ocsf-observables/24.md) | non&#95;objet&#95;complet | Compositions ou facettes de fichier, sans équivalence avec toutes les métadonnées de l’objet File. Les composites nom/chemin-hash exigent leurs composants. hashes représente uniquement les valeurs/algorithmes présents ; parent&#95;folder uniquement le chemin du parent, pas son objet File complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.file.attributes.parent&#95;folder |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

