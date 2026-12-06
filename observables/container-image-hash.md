---
type: reference
title: "Observable : container-image-hash"
---

# Observable : container-image-hash

[Observables](../observables.md) · [Catalogue](../index.md)

Native image digest strings retain their algorithm prefixes; never treated as container instance IDs or implicitly as SHA-256.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : string.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [container.image.hash.all](../targets.md?field=container.image.hash.all) | container | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| container-image-hash | [container.image.hash.all](../targets.md?field=container.image.hash.all) | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [8 — Hash](../ocsf-observables/8.md) | conditionnelle&#95;sur&#95;valeur | Le Hash OCSF couvre aussi des empreintes non liées aux fichiers. ECSpect distingue contenu, certificat et fuzzy hash ; un hash générique ne fournit pas un algorithme implicite. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | dictionary.types.attributes.file&#95;hash&#95;t |
| [27 — Container](../ocsf-observables/27.md) | non&#95;objet&#95;complet | Le composite exige un container.id et conserve nom, runtime et image du même propriétaire. Les primitives restent disponibles sans cet ID. Identité du conteneur et identité de son image restent distinctes ; l’objet OCSF complet n’est pas reconstruit. La propriété image est une projection de nom/digests/tag uniquement, pas un objet Image complet. | Les autres rôles, propriétaires et représentations ne sont pas déduits. La correspondance concerne des valeurs conformes au sens et au domaine de la propriété OCSF, pas tout JSON accepté par le SDK. | objects.container.attributes.image |
| [30 — Fingerprint](../ocsf-observables/30.md) | non&#95;objet&#95;complet | OCSF Fingerprint associe un schéma/algorithme à une valeur. Les sélections ECSpect qualifiées conservent ces distinctions ; les champs génériques ne les inventent pas. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. network-fingerprint-algorithm projette uniquement le code d’algorithme lorsque sa valeur native appartient aux 20 noms reconnus et que la conversion vers le code OCSF est explicite ; ce champ seul ne constitue jamais une empreinte. JA3 et JA3S sélectionnent les champs TLS client et serveur natifs, correspondant aux objets tls.ja3&#95;hash et tls.ja3s&#95;hash OCSF : value et algorithm&#95;id=1 &#40;MD5&#41; seulement lorsque le producteur respecte ce sens. Le rôle et la méthode de construction JA3/JA3S doivent rester qualifiés ; le SDK ne calcule pas le digest et ne valide pas sa grammaire. Ce rapprochement est limité à Fingerprint &#40;30&#41;, sans déclarer une équivalence générale avec les autres usages de Hash &#40;8&#41;. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | objects.fingerprint.attributes.value |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

