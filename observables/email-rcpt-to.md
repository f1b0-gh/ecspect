---
type: reference
title: "Observable : email-rcpt-to"
---

# Observable : email-rcpt-to

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : rcpt-to.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.email&#95;source.smtp&#95;to&#95;refs](../targets.md?field=ecspect.target.email_source.smtp_to_refs) | ecspect.target.email&#95;source | email-rcpt-to : Référence email&#95;source&#95;smtp&#95;to&#95;refs vers email.to.address, contexte events/messaging/email |
| [email.ecspect.source.smtp&#95;to&#95;refs](../targets.md?field=email.ecspect.source.smtp_to_refs) | email.ecspect.source | email-rcpt-to : Référence embedded&#95;email&#95;source&#95;smtp&#95;to&#95;refs vers email.to.address, contexte events/messaging/email |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-rcpt-to | [ecspect.target.email&#95;source.smtp&#95;to&#95;refs](../targets.md?field=ecspect.target.email_source.smtp_to_refs) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-rcpt-to | [email.ecspect.source.smtp&#95;to&#95;refs](../targets.md?field=email.ecspect.source.smtp_to_refs) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [5 — Email Address](../ocsf-observables/5.md) | conditionnelle&#95;sur&#95;valeur | Adresses et rôles de boîte. Respecter les sélecteurs, références et la distinction adresse/boîte brute ; la grammaire complète OCSF n’est pas certifiée. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.email&#95;t |
| [22 — Email](../ocsf-observables/22.md) | non&#95;objet&#95;complet | Composition de message à Message-ID obligatoire et en-têtes facultatifs. L’objet Email OCSF complet peut ne pas avoir ce Message-ID. Les dates de livraison/origination, x-mailer, content-type et local&#95;id sont des contextes SDK, sans propriété OCSF projetée ici. Les primitives email exposent séparément les propriétés présentes, même sans Message-ID : en-têtes bruts, enveloppe SMTP, return-path, IP d’origine, UID de fil et champs usuels. from/from&#95;list et reply&#95;to/reply&#95;to&#95;list conservent leur cardinalité source ; une valeur extraite ne prouve pas la liste complète. Les contextes x-mailer/content-type/local&#95;id du composite ne sont toujours pas des propriétés OCSF projetées ici. email-observed-thread-id sélectionne les références email&#95;uid contrôlées vers email.ecspect.source.thread&#95;id, dans le même propriétaire email.ecspect.source. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.email.attributes.smtp&#95;to |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

