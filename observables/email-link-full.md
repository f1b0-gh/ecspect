---
type: reference
title: "Observable : email-link-full"
---

# Observable : email-link-full

[Observables](../observables.md) · [Catalogue](../index.md)

URI selected within the exactly referenced URL occurrence. Does not infer body/attachment position or a reconstructed URI.

**Simple** · Rôle : associated-link.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [email.ecspect.urls.refs](../targets.md?field=email.ecspect.urls.refs) | email.ecspect.urls | email-link-full : Référence embedded&#95;email&#95;source&#95;urls vers url.full, contexte events/messaging/email |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-link-full | [email.ecspect.urls.refs](../targets.md?field=email.ecspect.urls.refs) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [6 — URL String](../ocsf-observables/6.md) | conditionnelle&#95;sur&#95;valeur | URL complète observée dans un champ url.full, directement ou par référence email vérifiant la même occurrence. Le producteur doit respecter le sens URL complète du champ et le type url&#95;t amont. | url.original, request-target relatif, email-link original et Referer ne sont pas déclarés équivalents par leur seule présence ; aucun schéma/hôte n’est reconstitué. | dictionary.types.attributes.url&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

