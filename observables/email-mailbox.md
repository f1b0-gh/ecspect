---
type: reference
title: "Observable : email-mailbox"
---

# Observable : email-mailbox

[Observables](../observables.md) · [Catalogue](../index.md)

Address and display name from the same raw mailbox string and its exact occurrence, never from independent arrays. A mailbox without a display name still supports the address primitive.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [email-mailbox-address](../observables/email-mailbox-address.md) | Requis |
| [email-mailbox-display](../observables/email-mailbox-display.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.email&#95;source.bcc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.bcc_mailboxes) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [ecspect.target.email&#95;source.cc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.cc_mailboxes) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [ecspect.target.email&#95;source.from&#95;mailbox](../targets.md?field=ecspect.target.email_source.from_mailbox) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [ecspect.target.email&#95;source.reply&#95;to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.reply_to_mailboxes) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [ecspect.target.email&#95;source.sender&#95;mailbox](../targets.md?field=ecspect.target.email_source.sender_mailbox) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [ecspect.target.email&#95;source.to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.to_mailboxes) | ecspect.target.email&#95;source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.bcc&#95;mailboxes](../targets.md?field=email.ecspect.source.bcc_mailboxes) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.cc&#95;mailboxes](../targets.md?field=email.ecspect.source.cc_mailboxes) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.from&#95;mailbox](../targets.md?field=email.ecspect.source.from_mailbox) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.reply&#95;to&#95;mailboxes](../targets.md?field=email.ecspect.source.reply_to_mailboxes) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.sender&#95;mailbox](../targets.md?field=email.ecspect.source.sender_mailbox) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |
| [email.ecspect.source.to&#95;mailboxes](../targets.md?field=email.ecspect.source.to_mailboxes) | email.ecspect.source | email-mailbox-address : Boîte mail : address ; email-mailbox-display : Boîte mail : display&#95;name |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.from&#95;mailbox](../targets.md?field=email.ecspect.source.from_mailbox) | Requis |
| email-mailbox-display | [email.ecspect.source.from&#95;mailbox](../targets.md?field=email.ecspect.source.from_mailbox) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.sender&#95;mailbox](../targets.md?field=email.ecspect.source.sender_mailbox) | Requis |
| email-mailbox-display | [email.ecspect.source.sender&#95;mailbox](../targets.md?field=email.ecspect.source.sender_mailbox) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.reply&#95;to&#95;mailboxes](../targets.md?field=email.ecspect.source.reply_to_mailboxes) | Requis |
| email-mailbox-display | [email.ecspect.source.reply&#95;to&#95;mailboxes](../targets.md?field=email.ecspect.source.reply_to_mailboxes) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.to&#95;mailboxes](../targets.md?field=email.ecspect.source.to_mailboxes) | Requis |
| email-mailbox-display | [email.ecspect.source.to&#95;mailboxes](../targets.md?field=email.ecspect.source.to_mailboxes) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.cc&#95;mailboxes](../targets.md?field=email.ecspect.source.cc_mailboxes) | Requis |
| email-mailbox-display | [email.ecspect.source.cc&#95;mailboxes](../targets.md?field=email.ecspect.source.cc_mailboxes) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [email.ecspect.source.bcc&#95;mailboxes](../targets.md?field=email.ecspect.source.bcc_mailboxes) | Requis |
| email-mailbox-display | [email.ecspect.source.bcc&#95;mailboxes](../targets.md?field=email.ecspect.source.bcc_mailboxes) | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.from&#95;mailbox](../targets.md?field=ecspect.target.email_source.from_mailbox) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.from&#95;mailbox](../targets.md?field=ecspect.target.email_source.from_mailbox) | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.sender&#95;mailbox](../targets.md?field=ecspect.target.email_source.sender_mailbox) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.sender&#95;mailbox](../targets.md?field=ecspect.target.email_source.sender_mailbox) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.reply&#95;to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.reply_to_mailboxes) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.reply&#95;to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.reply_to_mailboxes) | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.to_mailboxes) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.to&#95;mailboxes](../targets.md?field=ecspect.target.email_source.to_mailboxes) | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.cc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.cc_mailboxes) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.cc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.cc_mailboxes) | Requis |


### Alternative 12 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-mailbox-address | [ecspect.target.email&#95;source.bcc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.bcc_mailboxes) | Requis |
| email-mailbox-display | [ecspect.target.email&#95;source.bcc&#95;mailboxes](../targets.md?field=ecspect.target.email_source.bcc_mailboxes) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Boîte parsée en adresse et nom affiché depuis une même chaîne. L’énumération n’a pas de type Mailbox autonome ; les propriétés &#42;&#95;mailbox&#40;es&#41; de Email sont des chaînes dont la syntaxe brute n’est pas restituée par ce composite. La composante adresse est rapprochée séparément du type Email Address..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

