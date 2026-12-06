---
type: reference
title: "Observable : email-in-reply-to"
---

# Observable : email-in-reply-to

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.email&#95;source.raw&#95;header](../targets.md?field=ecspect.target.email_source.raw_header) | ecspect.target.email&#95;source | email-in-reply-to : En-tête In-Reply-To : message&#95;ids |
| [email.ecspect.source.raw&#95;header](../targets.md?field=email.ecspect.source.raw_header) | email.ecspect.source | email-in-reply-to : En-tête In-Reply-To : message&#95;ids |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-in-reply-to | [email.ecspect.source.raw&#95;header](../targets.md?field=email.ecspect.source.raw_header) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-in-reply-to | [ecspect.target.email&#95;source.raw&#95;header](../targets.md?field=ecspect.target.email_source.raw_header) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : En-tête ou contexte email sans propriété dédiée dans l’objet Email OCSF épinglé. Une portion parsée n’est pas le raw&#95;header complet, et ces identifiants/références ne sont ni uid du fil ni message&#95;uid par substitution..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

