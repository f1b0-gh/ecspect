---
type: reference
title: "Observable : domain-registered"
---

# Observable : domain-registered

[Observables](../observables.md) · [Catalogue](../index.md)



**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| dns.question.registered&#95;domain | dns.question | Valeur du champ |
| threat.enrichments.indicator.url.registered&#95;domain | threat.enrichments.indicator.url | Valeur du champ |
| [threat.indicator.url.registered&#95;domain](../targets.md?field=threat.indicator.url.registered_domain) | threat.indicator.url | Valeur du champ |
| [url.registered&#95;domain](../targets.md?field=url.registered_domain) | url | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-registered | [url.registered&#95;domain](../targets.md?field=url.registered_domain) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-registered | [threat.indicator.url.registered&#95;domain](../targets.md?field=threat.indicator.url.registered_domain) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-registered | threat.enrichments.indicator.url.registered&#95;domain | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| domain-registered | dns.question.registered&#95;domain | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [23 — Uniform Resource Locator](../ocsf-observables/23.md) | non&#95;objet&#95;complet | Composantes d’URL ; le hostname peut aussi être une IP littérale. Les définitions et les champs natifs gardent leur sens ; aucun objet URL complet n’est reconstruit. Pour domain-subdomain et domain-registered, seuls les champs URL &#40;y compris les URL d’indicateurs CTI&#41; sont rapprochés ici ; leurs champs dns.question restent hors de ce rapprochement. Le domaine enregistré exige des conventions de découpage compatibles. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.url.attributes.domain |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

