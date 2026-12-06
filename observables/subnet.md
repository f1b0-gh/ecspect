---
type: reference
title: "Observable : subnet"
---

# Observable : subnet

[Observables](../observables.md) · [Catalogue](../index.md)

Observed IPv4/IPv6 CIDR prefix; retains original spelling and host bits. A mask, prefix length or IP alone is not a subnet value.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : cidr.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [entity.target.ecspect.whois.subnet](../targets.md?field=entity.target.ecspect.whois.subnet) | entity.target.ecspect.whois | Valeur du champ |
| [event.ecspect.observable&#95;observation.network&#95;prefix](../targets.md?field=event.ecspect.observable_observation.network_prefix) | event.ecspect.observable&#95;observation | Valeur du champ |
| [threat.indicator.ecspect.indicator.subnet](../targets.md?field=threat.indicator.ecspect.indicator.subnet) | threat.indicator.ecspect.indicator | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| subnet | [threat.indicator.ecspect.indicator.subnet](../targets.md?field=threat.indicator.ecspect.indicator.subnet) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| subnet | [entity.target.ecspect.whois.subnet](../targets.md?field=entity.target.ecspect.whois.subnet) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| subnet | [event.ecspect.observable&#95;observation.network&#95;prefix](../targets.md?field=event.ecspect.observable_observation.network_prefix) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [12 — Subnet](../ocsf-observables/12.md) | conditionnelle&#95;sur&#95;valeur | Préfixes IPv4/IPv6 avec longueur CIDR contrôlée, issus des champs subnet ou network&#95;prefix déclarés. La chaîne originale et ses éventuels bits hôte sont conservés ; aucune canonicalisation réseau ni déduction depuis une IP/masque séparés. Pour une correspondance au subnet&#95;t OCSF, respecter aussi sa limite de 42 caractères et la signification réseau du préfixe ; un CIDR valide pour le SDK peut rester hors de ce domaine. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.subnet&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

