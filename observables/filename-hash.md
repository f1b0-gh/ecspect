---
type: reference
title: "Observable : filename-hash"
---

# Observable : filename-hash

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [filename](../observables/filename.md) | Requis |
| [hash](../observables/hash.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [dll.hash.md5](../targets.md?field=dll.hash.md5) | dll | Valeur du champ |
| [dll.hash.sha1](../targets.md?field=dll.hash.sha1) | dll | Valeur du champ |
| [dll.hash.sha256](../targets.md?field=dll.hash.sha256) | dll | Valeur du champ |
| dll.hash.sha384 | dll | Valeur du champ |
| dll.hash.sha512 | dll | Valeur du champ |
| [dll.name](../targets.md?field=dll.name) | dll | Valeur du champ |
| [email.attachments.file.hash.md5](../targets.md?field=email.attachments.file.hash.md5) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha1](../targets.md?field=email.attachments.file.hash.sha1) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha256](../targets.md?field=email.attachments.file.hash.sha256) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha384](../targets.md?field=email.attachments.file.hash.sha384) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha512](../targets.md?field=email.attachments.file.hash.sha512) | email.attachments.file | Valeur du champ |
| [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | email.attachments.file | Valeur du champ |
| [file.hash.md5](../targets.md?field=file.hash.md5) | file | Valeur du champ |
| [file.hash.sha1](../targets.md?field=file.hash.sha1) | file | Valeur du champ |
| [file.hash.sha256](../targets.md?field=file.hash.sha256) | file | Valeur du champ |
| [file.hash.sha384](../targets.md?field=file.hash.sha384) | file | Valeur du champ |
| [file.hash.sha512](../targets.md?field=file.hash.sha512) | file | Valeur du champ |
| [file.name](../targets.md?field=file.name) | file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.md5](../targets.md?field=threat.enrichments.indicator.file.hash.md5) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha1](../targets.md?field=threat.enrichments.indicator.file.hash.sha1) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha256](../targets.md?field=threat.enrichments.indicator.file.hash.sha256) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha384](../targets.md?field=threat.enrichments.indicator.file.hash.sha384) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha512](../targets.md?field=threat.enrichments.indicator.file.hash.sha512) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.md5](../targets.md?field=threat.indicator.file.hash.md5) | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha1](../targets.md?field=threat.indicator.file.hash.sha1) | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha256](../targets.md?field=threat.indicator.file.hash.sha256) | threat.indicator.file | Valeur du champ |
| threat.indicator.file.hash.sha384 | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha512](../targets.md?field=threat.indicator.file.hash.sha512) | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | threat.indicator.file | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |
| hash | [file.hash.md5](../targets.md?field=file.hash.md5) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |
| hash | [file.hash.sha1](../targets.md?field=file.hash.sha1) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |
| hash | [file.hash.sha256](../targets.md?field=file.hash.sha256) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |
| hash | [file.hash.sha384](../targets.md?field=file.hash.sha384) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [file.name](../targets.md?field=file.name) | Requis |
| hash | [file.hash.sha512](../targets.md?field=file.hash.sha512) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |
| hash | [dll.hash.md5](../targets.md?field=dll.hash.md5) | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |
| hash | [dll.hash.sha1](../targets.md?field=dll.hash.sha1) | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |
| hash | [dll.hash.sha256](../targets.md?field=dll.hash.sha256) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |
| hash | dll.hash.sha384 | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [dll.name](../targets.md?field=dll.name) | Requis |
| hash | dll.hash.sha512 | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |
| hash | [threat.indicator.file.hash.md5](../targets.md?field=threat.indicator.file.hash.md5) | Requis |


### Alternative 12 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |
| hash | [threat.indicator.file.hash.sha1](../targets.md?field=threat.indicator.file.hash.sha1) | Requis |


### Alternative 13 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |
| hash | [threat.indicator.file.hash.sha256](../targets.md?field=threat.indicator.file.hash.sha256) | Requis |


### Alternative 14 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |
| hash | threat.indicator.file.hash.sha384 | Requis |


### Alternative 15 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.indicator.file.name](../targets.md?field=threat.indicator.file.name) | Requis |
| hash | [threat.indicator.file.hash.sha512](../targets.md?field=threat.indicator.file.hash.sha512) | Requis |


### Alternative 16 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |
| hash | [threat.enrichments.indicator.file.hash.md5](../targets.md?field=threat.enrichments.indicator.file.hash.md5) | Requis |


### Alternative 17 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |
| hash | [threat.enrichments.indicator.file.hash.sha1](../targets.md?field=threat.enrichments.indicator.file.hash.sha1) | Requis |


### Alternative 18 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |
| hash | [threat.enrichments.indicator.file.hash.sha256](../targets.md?field=threat.enrichments.indicator.file.hash.sha256) | Requis |


### Alternative 19 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |
| hash | [threat.enrichments.indicator.file.hash.sha384](../targets.md?field=threat.enrichments.indicator.file.hash.sha384) | Requis |


### Alternative 20 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [threat.enrichments.indicator.file.name](../targets.md?field=threat.enrichments.indicator.file.name) | Requis |
| hash | [threat.enrichments.indicator.file.hash.sha512](../targets.md?field=threat.enrichments.indicator.file.hash.sha512) | Requis |


### Alternative 21 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |
| hash | [email.attachments.file.hash.md5](../targets.md?field=email.attachments.file.hash.md5) | Requis |


### Alternative 22 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |
| hash | [email.attachments.file.hash.sha1](../targets.md?field=email.attachments.file.hash.sha1) | Requis |


### Alternative 23 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |
| hash | [email.attachments.file.hash.sha256](../targets.md?field=email.attachments.file.hash.sha256) | Requis |


### Alternative 24 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |
| hash | [email.attachments.file.hash.sha384](../targets.md?field=email.attachments.file.hash.sha384) | Requis |


### Alternative 25 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| filename | [email.attachments.file.name](../targets.md?field=email.attachments.file.name) | Requis |
| hash | [email.attachments.file.hash.sha512](../targets.md?field=email.attachments.file.hash.sha512) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [24 — File](../ocsf-observables/24.md) | non&#95;objet&#95;complet | Compositions ou facettes de fichier, sans équivalence avec toutes les métadonnées de l’objet File. Les composites nom/chemin-hash exigent leurs composants. hashes représente uniquement les valeurs/algorithmes présents ; parent&#95;folder uniquement le chemin du parent, pas son objet File complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.file.attributes.name, objects.file.attributes.hashes |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

