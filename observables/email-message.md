---
type: reference
title: "Observable : email-message"
---

# Observable : email-message

[Observables](../observables.md) · [Catalogue](../index.md)

Message metadata when Message-ID is observed; individual fields remain usable without it. Recipient arrays retain their roles and order.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [email-message-id](../observables/email-message-id.md) | Requis |
| [email-from](../observables/email-from.md) | Facultatif |
| [email-sender](../observables/email-sender.md) | Facultatif |
| [email-reply-to](../observables/email-reply-to.md) | Facultatif |
| [email-to](../observables/email-to.md) | Facultatif |
| [email-cc](../observables/email-cc.md) | Facultatif |
| [email-bcc](../observables/email-bcc.md) | Facultatif |
| [email-subject](../observables/email-subject.md) | Facultatif |
| [email-x-mailer](../observables/email-x-mailer.md) | Facultatif |
| [email-content-type](../observables/email-content-type.md) | Facultatif |
| [email-local-id](../observables/email-local-id.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [email.bcc.address](../targets.md?field=email.bcc.address) | email | Valeur du champ |
| [email.cc.address](../targets.md?field=email.cc.address) | email | Valeur du champ |
| email.content&#95;type | email | Valeur du champ |
| email.delivery&#95;timestamp | email | Valeur du champ |
| [email.direction](../targets.md?field=email.direction) | email | Valeur du champ |
| [email.from.address](../targets.md?field=email.from.address) | email | Valeur du champ |
| [email.local&#95;id](../targets.md?field=email.local_id) | email | Valeur du champ |
| [email.message&#95;id](../targets.md?field=email.message_id) | email | Valeur du champ |
| email.origination&#95;timestamp | email | Valeur du champ |
| [email.reply&#95;to.address](../targets.md?field=email.reply_to.address) | email | Valeur du champ |
| [email.sender.address](../targets.md?field=email.sender.address) | email | Valeur du champ |
| [email.subject](../targets.md?field=email.subject) | email | Valeur du champ |
| [email.to.address](../targets.md?field=email.to.address) | email | Valeur du champ |
| email.x&#95;mailer | email | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-message-id | [email.message&#95;id](../targets.md?field=email.message_id) | Requis |
| email-bcc | [email.bcc.address](../targets.md?field=email.bcc.address) | Facultatif |
| email-cc | [email.cc.address](../targets.md?field=email.cc.address) | Facultatif |
| email-content-type | email.content&#95;type | Facultatif |
| email-from | [email.from.address](../targets.md?field=email.from.address) | Facultatif |
| email-local-id | [email.local&#95;id](../targets.md?field=email.local_id) | Facultatif |
| email-reply-to | [email.reply&#95;to.address](../targets.md?field=email.reply_to.address) | Facultatif |
| email-sender | [email.sender.address](../targets.md?field=email.sender.address) | Facultatif |
| email-subject | [email.subject](../targets.md?field=email.subject) | Facultatif |
| email-to | [email.to.address](../targets.md?field=email.to.address) | Facultatif |
| email-x-mailer | email.x&#95;mailer | Facultatif |


Contexte déclaré :

- email.delivery&#95;timestamp ; propriétaire email ; Valeur du champ.
- [email.direction](../targets.md?field=email.direction) ; propriétaire email ; Valeur du champ.
- email.origination&#95;timestamp ; propriétaire email ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [22 — Email](../ocsf-observables/22.md) | non&#95;objet&#95;complet | Composition de message à Message-ID obligatoire et en-têtes facultatifs. L’objet Email OCSF complet peut ne pas avoir ce Message-ID. Les dates de livraison/origination, x-mailer, content-type et local&#95;id sont des contextes SDK, sans propriété OCSF projetée ici. Les primitives email exposent séparément les propriétés présentes, même sans Message-ID : en-têtes bruts, enveloppe SMTP, return-path, IP d’origine, UID de fil et champs usuels. from/from&#95;list et reply&#95;to/reply&#95;to&#95;list conservent leur cardinalité source ; une valeur extraite ne prouve pas la liste complète. Les contextes x-mailer/content-type/local&#95;id du composite ne sont toujours pas des propriétés OCSF projetées ici. email-observed-thread-id sélectionne les références email&#95;uid contrôlées vers email.ecspect.source.thread&#95;id, dans le même propriétaire email.ecspect.source. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.email.attributes.message&#95;uid, objects.email.attributes.from, objects.email.attributes.sender, objects.email.attributes.reply&#95;to, objects.email.attributes.to, objects.email.attributes.cc, objects.email.attributes.bcc, objects.email.attributes.subject |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

