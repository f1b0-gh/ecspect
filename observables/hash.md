---
type: reference
title: "Observable : hash"
---

# Observable : hash

[Observables](../observables.md) · [Catalogue](../index.md)

Content hashes. Generic event/related hashes have no inferred algorithm; certificate hashes stay separate.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [dll.hash.md5](../targets.md?field=dll.hash.md5) | dll | Valeur du champ |
| [dll.hash.sha1](../targets.md?field=dll.hash.sha1) | dll | Valeur du champ |
| [dll.hash.sha256](../targets.md?field=dll.hash.sha256) | dll | Valeur du champ |
| dll.hash.sha384 | dll | Valeur du champ |
| dll.hash.sha512 | dll | Valeur du champ |
| [email.attachments.file.hash.md5](../targets.md?field=email.attachments.file.hash.md5) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha1](../targets.md?field=email.attachments.file.hash.sha1) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha256](../targets.md?field=email.attachments.file.hash.sha256) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha384](../targets.md?field=email.attachments.file.hash.sha384) | email.attachments.file | Valeur du champ |
| [email.attachments.file.hash.sha512](../targets.md?field=email.attachments.file.hash.sha512) | email.attachments.file | Valeur du champ |
| [event.hash](../targets.md?field=event.hash) | event | Valeur du champ |
| [file.hash.md5](../targets.md?field=file.hash.md5) | file | Valeur du champ |
| [file.hash.sha1](../targets.md?field=file.hash.sha1) | file | Valeur du champ |
| [file.hash.sha256](../targets.md?field=file.hash.sha256) | file | Valeur du champ |
| [file.hash.sha384](../targets.md?field=file.hash.sha384) | file | Valeur du champ |
| [file.hash.sha512](../targets.md?field=file.hash.sha512) | file | Valeur du champ |
| [process.hash.md5](../targets.md?field=process.hash.md5) | process | Valeur du champ |
| [process.hash.sha1](../targets.md?field=process.hash.sha1) | process | Valeur du champ |
| [process.hash.sha256](../targets.md?field=process.hash.sha256) | process | Valeur du champ |
| process.hash.sha384 | process | Valeur du champ |
| process.hash.sha512 | process | Valeur du champ |
| [process.parent.hash.md5](../targets.md?field=process.parent.hash.md5) | process.parent | Valeur du champ |
| [process.parent.hash.sha1](../targets.md?field=process.parent.hash.sha1) | process.parent | Valeur du champ |
| [process.parent.hash.sha256](../targets.md?field=process.parent.hash.sha256) | process.parent | Valeur du champ |
| process.parent.hash.sha384 | process.parent | Valeur du champ |
| process.parent.hash.sha512 | process.parent | Valeur du champ |
| [related.hash](../targets.md?field=related.hash) | related | Valeur du champ |
| [threat.enrichments.indicator.file.hash.md5](../targets.md?field=threat.enrichments.indicator.file.hash.md5) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha1](../targets.md?field=threat.enrichments.indicator.file.hash.sha1) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha256](../targets.md?field=threat.enrichments.indicator.file.hash.sha256) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha384](../targets.md?field=threat.enrichments.indicator.file.hash.sha384) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.enrichments.indicator.file.hash.sha512](../targets.md?field=threat.enrichments.indicator.file.hash.sha512) | threat.enrichments.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.md5](../targets.md?field=threat.indicator.file.hash.md5) | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha1](../targets.md?field=threat.indicator.file.hash.sha1) | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha256](../targets.md?field=threat.indicator.file.hash.sha256) | threat.indicator.file | Valeur du champ |
| threat.indicator.file.hash.sha384 | threat.indicator.file | Valeur du champ |
| [threat.indicator.file.hash.sha512](../targets.md?field=threat.indicator.file.hash.sha512) | threat.indicator.file | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [file.hash.md5](../targets.md?field=file.hash.md5) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [file.hash.sha1](../targets.md?field=file.hash.sha1) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [file.hash.sha256](../targets.md?field=file.hash.sha256) | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [file.hash.sha384](../targets.md?field=file.hash.sha384) | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [file.hash.sha512](../targets.md?field=file.hash.sha512) | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [dll.hash.md5](../targets.md?field=dll.hash.md5) | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [dll.hash.sha1](../targets.md?field=dll.hash.sha1) | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [dll.hash.sha256](../targets.md?field=dll.hash.sha256) | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | dll.hash.sha384 | Requis |


### Alternative 10 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | dll.hash.sha512 | Requis |


### Alternative 11 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.hash.md5](../targets.md?field=process.hash.md5) | Requis |


### Alternative 12 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.hash.sha1](../targets.md?field=process.hash.sha1) | Requis |


### Alternative 13 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.hash.sha256](../targets.md?field=process.hash.sha256) | Requis |


### Alternative 14 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | process.hash.sha384 | Requis |


### Alternative 15 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | process.hash.sha512 | Requis |


### Alternative 16 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.parent.hash.md5](../targets.md?field=process.parent.hash.md5) | Requis |


### Alternative 17 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.parent.hash.sha1](../targets.md?field=process.parent.hash.sha1) | Requis |


### Alternative 18 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [process.parent.hash.sha256](../targets.md?field=process.parent.hash.sha256) | Requis |


### Alternative 19 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | process.parent.hash.sha384 | Requis |


### Alternative 20 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | process.parent.hash.sha512 | Requis |


### Alternative 21 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [email.attachments.file.hash.md5](../targets.md?field=email.attachments.file.hash.md5) | Requis |


### Alternative 22 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [email.attachments.file.hash.sha1](../targets.md?field=email.attachments.file.hash.sha1) | Requis |


### Alternative 23 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [email.attachments.file.hash.sha256](../targets.md?field=email.attachments.file.hash.sha256) | Requis |


### Alternative 24 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [email.attachments.file.hash.sha384](../targets.md?field=email.attachments.file.hash.sha384) | Requis |


### Alternative 25 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [email.attachments.file.hash.sha512](../targets.md?field=email.attachments.file.hash.sha512) | Requis |


### Alternative 26 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.indicator.file.hash.md5](../targets.md?field=threat.indicator.file.hash.md5) | Requis |


### Alternative 27 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.indicator.file.hash.sha1](../targets.md?field=threat.indicator.file.hash.sha1) | Requis |


### Alternative 28 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.indicator.file.hash.sha256](../targets.md?field=threat.indicator.file.hash.sha256) | Requis |


### Alternative 29 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | threat.indicator.file.hash.sha384 | Requis |


### Alternative 30 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.indicator.file.hash.sha512](../targets.md?field=threat.indicator.file.hash.sha512) | Requis |


### Alternative 31 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.enrichments.indicator.file.hash.md5](../targets.md?field=threat.enrichments.indicator.file.hash.md5) | Requis |


### Alternative 32 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.enrichments.indicator.file.hash.sha1](../targets.md?field=threat.enrichments.indicator.file.hash.sha1) | Requis |


### Alternative 33 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.enrichments.indicator.file.hash.sha256](../targets.md?field=threat.enrichments.indicator.file.hash.sha256) | Requis |


### Alternative 34 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.enrichments.indicator.file.hash.sha384](../targets.md?field=threat.enrichments.indicator.file.hash.sha384) | Requis |


### Alternative 35 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [threat.enrichments.indicator.file.hash.sha512](../targets.md?field=threat.enrichments.indicator.file.hash.sha512) | Requis |


### Alternative 36 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [related.hash](../targets.md?field=related.hash) | Requis |


### Alternative 37 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| hash | [event.hash](../targets.md?field=event.hash) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [8 — Hash](../ocsf-observables/8.md) | conditionnelle&#95;sur&#95;valeur | Le Hash OCSF couvre aussi des empreintes non liées aux fichiers. ECSpect distingue contenu, certificat et fuzzy hash ; un hash générique ne fournit pas un algorithme implicite. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | dictionary.types.attributes.file&#95;hash&#95;t |
| [30 — Fingerprint](../ocsf-observables/30.md) | non&#95;objet&#95;complet | OCSF Fingerprint associe un schéma/algorithme à une valeur. Les sélections ECSpect qualifiées conservent ces distinctions ; les champs génériques ne les inventent pas. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. network-fingerprint-algorithm projette uniquement le code d’algorithme lorsque sa valeur native appartient aux 20 noms reconnus et que la conversion vers le code OCSF est explicite ; ce champ seul ne constitue jamais une empreinte. JA3 et JA3S sélectionnent les champs TLS client et serveur natifs, correspondant aux objets tls.ja3&#95;hash et tls.ja3s&#95;hash OCSF : value et algorithm&#95;id=1 &#40;MD5&#41; seulement lorsque le producteur respecte ce sens. Le rôle et la méthode de construction JA3/JA3S doivent rester qualifiés ; le SDK ne calcule pas le digest et ne valide pas sa grammaire. Ce rapprochement est limité à Fingerprint &#40;30&#41;, sans déclarer une équivalence générale avec les autres usages de Hash &#40;8&#41;. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | objects.fingerprint.attributes.value |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

