---
type: reference
title: "Observable : email-dkim-domain"
---

# Observable : email-dkim-domain

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : dkim-domain.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [email.ecspect.authentication.dkim&#95;domain](../targets.md?field=email.ecspect.authentication.dkim_domain) | email.ecspect.authentication | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-dkim-domain | [email.ecspect.authentication.dkim&#95;domain](../targets.md?field=email.ecspect.authentication.dkim_domain) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Propriété DKIM de l’objet email&#95;auth, distinct d’Email et sans type observable dédié ; un domaine de signature ne prouve pas un nom de machine..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

