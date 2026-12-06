---
type: reference
title: "Observable : email-originating-ip"
---

# Observable : email-originating-ip

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : originating.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : ip.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.email&#95;source.raw&#95;header](../targets.md?field=ecspect.target.email_source.raw_header) | ecspect.target.email&#95;source | email-originating-ip : En-tête X-Originating-IP : ip&#95;literal |
| [ecspect.target.email&#95;source.x&#95;originating&#95;ip&#95;refs](../targets.md?field=ecspect.target.email_source.x_originating_ip_refs) | ecspect.target.email&#95;source | email-originating-ip : Référence email&#95;source&#95;originating&#95;ips vers related.ip, contexte events/messaging/email |
| [email.ecspect.source.raw&#95;header](../targets.md?field=email.ecspect.source.raw_header) | email.ecspect.source | email-originating-ip : En-tête X-Originating-IP : ip&#95;literal |
| [email.ecspect.source.x&#95;originating&#95;ip&#95;refs](../targets.md?field=email.ecspect.source.x_originating_ip_refs) | email.ecspect.source | email-originating-ip : Référence embedded&#95;email&#95;source&#95;originating&#95;ips vers related.ip, contexte events/messaging/email |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-originating-ip | [email.ecspect.source.raw&#95;header](../targets.md?field=email.ecspect.source.raw_header) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-originating-ip | [ecspect.target.email&#95;source.raw&#95;header](../targets.md?field=ecspect.target.email_source.raw_header) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-originating-ip | [ecspect.target.email&#95;source.x&#95;originating&#95;ip&#95;refs](../targets.md?field=ecspect.target.email_source.x_originating_ip_refs) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-originating-ip | [email.ecspect.source.x&#95;originating&#95;ip&#95;refs](../targets.md?field=email.ecspect.source.x_originating_ip_refs) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [2 — IP Address](../ocsf-observables/2.md) | conditionnelle&#95;sur&#95;valeur | Adresses IP ; préserver rôle, NAT, occurrence et éventuelle résolution de référence. Un CIDR n’est pas une adresse IP seule. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.ip&#95;t |
| [22 — Email](../ocsf-observables/22.md) | non&#95;objet&#95;complet | Composition de message à Message-ID obligatoire et en-têtes facultatifs. L’objet Email OCSF complet peut ne pas avoir ce Message-ID. Les dates de livraison/origination, x-mailer, content-type et local&#95;id sont des contextes SDK, sans propriété OCSF projetée ici. Les primitives email exposent séparément les propriétés présentes, même sans Message-ID : en-têtes bruts, enveloppe SMTP, return-path, IP d’origine, UID de fil et champs usuels. from/from&#95;list et reply&#95;to/reply&#95;to&#95;list conservent leur cardinalité source ; une valeur extraite ne prouve pas la liste complète. Les contextes x-mailer/content-type/local&#95;id du composite ne sont toujours pas des propriétés OCSF projetées ici. email-observed-thread-id sélectionne les références email&#95;uid contrôlées vers email.ecspect.source.thread&#95;id, dans le même propriétaire email.ecspect.source. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.email.attributes.x&#95;originating&#95;ip |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

