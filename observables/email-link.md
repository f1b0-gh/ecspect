---
type: reference
title: "Observable : email-link"
---

# Observable : email-link

[Observables](../observables.md) · [Catalogue](../index.md)

URI selected within the exactly referenced URL occurrence. Does not infer body/attachment position or a reconstructed URI.

**Simple** · Rôle : associated-link.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [email.ecspect.urls.refs](../targets.md?field=email.ecspect.urls.refs) | email.ecspect.urls | email-link : Référence embedded&#95;email&#95;source&#95;urls vers url.original, contexte events/messaging/email |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-link | [email.ecspect.urls.refs](../targets.md?field=email.ecspect.urls.refs) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sens&#95;distinct. Motif : Valeur originale pouvant être relative ou être un request-target. Seules uri-full et email-link-full sont retenues pour la correspondance URL String ; aucune reconstruction implicite de schéma/hôte..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

