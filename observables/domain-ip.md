---
type: reference
title: "Observable : domain-ip"
---

# Observable : domain-ip

[Observables](../observables.md) · [Catalogue](../index.md)

DNS A/AAAA record association, preserving the answer occurrence and type predicate. Address data remains native text; no IP value parser or source guarantee is provided.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [dns-record](../observables/dns-record.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [dns.answers.class](../targets.md?field=dns.answers.class) | dns.answers | Valeur du champ |
| [dns.answers.data](../targets.md?field=dns.answers.data) | dns.answers | Valeur du champ |
| [dns.answers.name](../targets.md?field=dns.answers.name) | dns.answers | Valeur du champ |
| [dns.answers.ttl](../targets.md?field=dns.answers.ttl) | dns.answers | Valeur du champ |
| [dns.answers.type](../targets.md?field=dns.answers.type) | dns.answers | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| dns-answer-data | [dns.answers.data](../targets.md?field=dns.answers.data) | Requis |
| dns-answer-name | [dns.answers.name](../targets.md?field=dns.answers.name) | Requis |
| dns-answer-type | [dns.answers.type](../targets.md?field=dns.answers.type) | Requis |

Conditions :

- [dns.answers.type](../targets.md?field=dns.answers.type) = A ; comparaison exacte.

Contexte déclaré :

- [dns.answers.class](../targets.md?field=dns.answers.class) ; propriétaire dns.answers ; Valeur du champ.
- [dns.answers.ttl](../targets.md?field=dns.answers.ttl) ; propriétaire dns.answers ; Valeur du champ.

### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| dns-answer-data | [dns.answers.data](../targets.md?field=dns.answers.data) | Requis |
| dns-answer-name | [dns.answers.name](../targets.md?field=dns.answers.name) | Requis |
| dns-answer-type | [dns.answers.type](../targets.md?field=dns.answers.type) | Requis |

Conditions :

- [dns.answers.type](../targets.md?field=dns.answers.type) = AAAA ; comparaison exacte.

Contexte déclaré :

- [dns.answers.class](../targets.md?field=dns.answers.class) ; propriétaire dns.answers ; Valeur du champ.
- [dns.answers.ttl](../targets.md?field=dns.answers.ttl) ; propriétaire dns.answers ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Faits DNS avec rôle question/réponse et type d’enregistrement ; pas de type observable DNS Record/Domain-IP autonome. Une réponse A/AAAA lie nom, type et adresse et ne constitue pas un Endpoint générique..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

