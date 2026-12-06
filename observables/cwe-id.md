---
type: reference
title: "Observable : cwe-id"
---

# Observable : cwe-id

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [vulnerability-id](../observables/vulnerability-id.md) | Requis |
| [vulnerability-enumeration](../observables/vulnerability-enumeration.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [vulnerability.enumeration](../targets.md?field=vulnerability.enumeration) | vulnerability | Valeur du champ |
| [vulnerability.id](../targets.md?field=vulnerability.id) | vulnerability | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| vulnerability-enumeration | [vulnerability.enumeration](../targets.md?field=vulnerability.enumeration) | Requis |
| vulnerability-id | [vulnerability.id](../targets.md?field=vulnerability.id) | Requis |

Conditions :

- [vulnerability.enumeration](../targets.md?field=vulnerability.enumeration) = CWE ; comparaison exacte.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [17 — CWE Object: uid](../ocsf-observables/17.md) | conditionnelle&#95;sur&#95;valeur | cwe-id sélectionne vulnerability.id uniquement lorsque vulnerability.enumeration vaut CWE dans la même occurrence ; aucun préfixe textuel n’est deviné. cwe-observed-id réutilise la référence qualifiée observable&#95;cwe&#95;uid&#95;value et ses variantes cibles. Les deux chemins restent distincts et ne remplacent pas la validation complète de l’événement. La valeur doit aussi respecter la syntaxe de l’UID CWE ; l’énumération seule ne valide pas le texte. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.cwe.attributes.uid |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

