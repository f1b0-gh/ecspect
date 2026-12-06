---
type: reference
title: "Observable : resource-id"
---

# Observable : resource-id

[Observables](../observables.md) · [Catalogue](../index.md)

Cloud instance IDs and explicitly referenced resource IDs; a plain entity.target.id without the qualified reference is not selected.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [cloud.instance.id](../targets.md?field=cloud.instance.id) | cloud | Valeur du champ |
| [cloud.origin.instance.id](../targets.md?field=cloud.origin.instance.id) | cloud.origin | Valeur du champ |
| [cloud.target.instance.id](../targets.md?field=cloud.target.instance.id) | cloud.target | Valeur du champ |
| [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | event.ecspect.observable&#95;observation | resource-id : Référence observable&#95;target&#95;resource&#95;uid&#95;value vers entity.target.id, contexte events/identity/authentication |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| resource-id | [cloud.instance.id](../targets.md?field=cloud.instance.id) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| resource-id | [cloud.origin.instance.id](../targets.md?field=cloud.origin.instance.id) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| resource-id | [cloud.target.instance.id](../targets.md?field=cloud.target.instance.id) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| resource-id | [event.ecspect.observable&#95;observation.value&#95;ref](../targets.md?field=event.ecspect.observable_observation.value_ref) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [10 — Resource UID](../ocsf-observables/10.md) | conditionnelle&#95;sur&#95;valeur | Identifiants d’instances cloud et références explicites de ressources. OCSF couvre aussi des ressources non cloud, dont des utilisateurs. Sélection par value&#95;ref via le contrat nommé de schema/events/identity/authentication.yml, avec discriminateur source, garde native&#95;ref et variantes cibles lorsqu’elles sont déclarées par ce contrat. Un identifiant nu ne suffit pas. Le contrat sélectionné ne certifie pas toutes les classes ni la vérité du rôle déclaré par le producteur. Le contrat de ressource sélectionné autorise un entity.target générique, sans exiger un sous-type cible ; la qualification de ressource vient de la référence source et de la vérité déclarée par le producteur. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | dictionary.types.attributes.resource&#95;uid&#95;t |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

