---
type: reference
title: "Observable : email-thread-id"
---

# Observable : email-thread-id

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : thread-id.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.email.thread&#95;id](../targets.md?field=ecspect.target.email.thread_id) | ecspect.target.email | Valeur du champ |
| [email.ecspect.source.thread&#95;id](../targets.md?field=email.ecspect.source.thread_id) | email.ecspect.source | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-thread-id | [email.ecspect.source.thread&#95;id](../targets.md?field=email.ecspect.source.thread_id) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| email-thread-id | [ecspect.target.email.thread&#95;id](../targets.md?field=ecspect.target.email.thread_id) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [22 — Email](../ocsf-observables/22.md) | non&#95;objet&#95;complet | Composition de message à Message-ID obligatoire et en-têtes facultatifs. L’objet Email OCSF complet peut ne pas avoir ce Message-ID. Les dates de livraison/origination, x-mailer, content-type et local&#95;id sont des contextes SDK, sans propriété OCSF projetée ici. Les primitives email exposent séparément les propriétés présentes, même sans Message-ID : en-têtes bruts, enveloppe SMTP, return-path, IP d’origine, UID de fil et champs usuels. from/from&#95;list et reply&#95;to/reply&#95;to&#95;list conservent leur cardinalité source ; une valeur extraite ne prouve pas la liste complète. Les contextes x-mailer/content-type/local&#95;id du composite ne sont toujours pas des propriétés OCSF projetées ici. email-observed-thread-id sélectionne les références email&#95;uid contrôlées vers email.ecspect.source.thread&#95;id, dans le même propriétaire email.ecspect.source. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.email.attributes.uid |
| [41 — Email Object: uid](../ocsf-observables/41.md) | conditionnelle&#95;sur&#95;valeur | Identifiant du fil de discussion, conformément à objects.email.attributes.uid &#40;Email Thread UID&#41;. Sélections email.ecspect.source.thread&#95;id et ecspect.target.email.thread&#95;id ; préserver l’espace d’identification du producteur. Le sélecteur email-observed-thread-id vérifie le contrat observable&#95;email&#95;uid&#95;value : value&#95;ref vise thread&#95;id et native&#95;ref son propriétaire ecspect.source, dans la même occurrence email. | email.local&#95;id désigne le message local, email.message&#95;id le Message-ID RFC ; aucun des deux ne vaut identifiant de fil. Une référence vers un autre propriétaire ou un autre champ est refusée. | objects.email.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

