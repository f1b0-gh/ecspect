---
type: reference
title: "Observable : email-address"
---

# Observable : email-address

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [email.bcc.address](../targets.md?field=email.bcc.address) | email | Valeur du champ |
| [email.cc.address](../targets.md?field=email.cc.address) | email | Valeur du champ |
| [email.from.address](../targets.md?field=email.from.address) | email | Valeur du champ |
| [email.reply&#95;to.address](../targets.md?field=email.reply_to.address) | email | Valeur du champ |
| [email.sender.address](../targets.md?field=email.sender.address) | email | Valeur du champ |
| [email.to.address](../targets.md?field=email.to.address) | email | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.from.address](../targets.md?field=email.from.address) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.sender.address](../targets.md?field=email.sender.address) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.reply&#95;to.address](../targets.md?field=email.reply_to.address) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.to.address](../targets.md?field=email.to.address) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.cc.address](../targets.md?field=email.cc.address) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-address | [email.bcc.address](../targets.md?field=email.bcc.address) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [5 — Email Address](../ocsf-observables/5.md) | conditionnelle&#95;sur&#95;valeur | Adresses et rôles de boîte. Respecter les sélecteurs, références et la distinction adresse/boîte brute ; la grammaire complète OCSF n’est pas certifiée. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.email&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

