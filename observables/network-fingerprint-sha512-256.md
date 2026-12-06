---
type: reference
title: "Observable : network-fingerprint-sha512-256"
---

# Observable : network-fingerprint-sha512-256

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [network-fingerprint-value](../observables/network-fingerprint-value.md) | Requis |
| [network-fingerprint-algorithm](../observables/network-fingerprint-algorithm.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [ecspect.target.endpoint&#95;fingerprint.algorithm](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.algorithm&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm_label) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.encoding](../targets.md?field=ecspect.target.endpoint_fingerprint.encoding) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.encoding&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.encoding_label) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.serialization](../targets.md?field=ecspect.target.endpoint_fingerprint.serialization) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.serialization&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.serialization_label) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;algorithm&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_algorithm_code) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;encoding&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_encoding_code) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;serialization&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_serialization_code) | ecspect.target.endpoint&#95;fingerprint | Valeur du champ |
| [ecspect.target.endpoint&#95;fingerprint.value&#95;ref](../targets.md?field=ecspect.target.endpoint_fingerprint.value_ref) | ecspect.target.endpoint&#95;fingerprint | network-fingerprint-value : Référence endpoint&#95;fingerprint&#95;value vers related.hash, contexte events/network/network |
| [event.ecspect.hassh&#95;client.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_client.fingerprint.algorithm) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.encoding](../targets.md?field=event.ecspect.hassh_client.fingerprint.encoding) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.serialization](../targets.md?field=event.ecspect.hassh_client.fingerprint.serialization) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.algorithm&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.algorithm_code) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.algorithm&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.algorithm_label) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.encoding&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.encoding_code) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.encoding&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.encoding_label) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.serialization&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.serialization_code) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.unmapped.serialization&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.serialization_label) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;client.fingerprint.value](../targets.md?field=event.ecspect.hassh_client.fingerprint.value) | event.ecspect.hassh&#95;client.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_server.fingerprint.algorithm) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.encoding](../targets.md?field=event.ecspect.hassh_server.fingerprint.encoding) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.serialization](../targets.md?field=event.ecspect.hassh_server.fingerprint.serialization) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.algorithm&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.algorithm_code) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.algorithm&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.algorithm_label) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.encoding&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.encoding_code) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.encoding&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.encoding_label) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.serialization&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.serialization_code) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.unmapped.serialization&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.serialization_label) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |
| [event.ecspect.hassh&#95;server.fingerprint.value](../targets.md?field=event.ecspect.hassh_server.fingerprint.value) | event.ecspect.hassh&#95;server.fingerprint | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| network-fingerprint-algorithm | [event.ecspect.hassh&#95;client.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_client.fingerprint.algorithm) | Requis |
| network-fingerprint-value | [event.ecspect.hassh&#95;client.fingerprint.value](../targets.md?field=event.ecspect.hassh_client.fingerprint.value) | Requis |

Conditions :

- [event.ecspect.hassh&#95;client.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_client.fingerprint.algorithm) = sha512&#95;256 ; comparaison exacte.

Contexte déclaré :

- [event.ecspect.hassh&#95;client.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_client.fingerprint.algorithm) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.encoding](../targets.md?field=event.ecspect.hassh_client.fingerprint.encoding) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.serialization](../targets.md?field=event.ecspect.hassh_client.fingerprint.serialization) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.algorithm&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.algorithm_code) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.algorithm&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.algorithm_label) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.encoding&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.encoding_code) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.encoding&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.encoding_label) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.serialization&#95;code](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.serialization_code) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;client.fingerprint.unmapped.serialization&#95;label](../targets.md?field=event.ecspect.hassh_client.fingerprint.unmapped.serialization_label) ; propriétaire event.ecspect.hassh&#95;client.fingerprint ; Valeur du champ.

### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| network-fingerprint-algorithm | [event.ecspect.hassh&#95;server.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_server.fingerprint.algorithm) | Requis |
| network-fingerprint-value | [event.ecspect.hassh&#95;server.fingerprint.value](../targets.md?field=event.ecspect.hassh_server.fingerprint.value) | Requis |

Conditions :

- [event.ecspect.hassh&#95;server.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_server.fingerprint.algorithm) = sha512&#95;256 ; comparaison exacte.

Contexte déclaré :

- [event.ecspect.hassh&#95;server.fingerprint.algorithm](../targets.md?field=event.ecspect.hassh_server.fingerprint.algorithm) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.encoding](../targets.md?field=event.ecspect.hassh_server.fingerprint.encoding) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.serialization](../targets.md?field=event.ecspect.hassh_server.fingerprint.serialization) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.algorithm&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.algorithm_code) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.algorithm&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.algorithm_label) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.encoding&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.encoding_code) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.encoding&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.encoding_label) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.serialization&#95;code](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.serialization_code) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.
- [event.ecspect.hassh&#95;server.fingerprint.unmapped.serialization&#95;label](../targets.md?field=event.ecspect.hassh_server.fingerprint.unmapped.serialization_label) ; propriétaire event.ecspect.hassh&#95;server.fingerprint ; Valeur du champ.

### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| network-fingerprint-algorithm | [ecspect.target.endpoint&#95;fingerprint.algorithm](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm) | Requis |
| network-fingerprint-value | [ecspect.target.endpoint&#95;fingerprint.value&#95;ref](../targets.md?field=ecspect.target.endpoint_fingerprint.value_ref) | Requis |

Conditions :

- [ecspect.target.endpoint&#95;fingerprint.algorithm](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm) = sha512&#95;256 ; comparaison exacte.

Contexte déclaré :

- [ecspect.target.endpoint&#95;fingerprint.algorithm](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.algorithm&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.algorithm_label) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.encoding](../targets.md?field=ecspect.target.endpoint_fingerprint.encoding) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.encoding&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.encoding_label) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.serialization](../targets.md?field=ecspect.target.endpoint_fingerprint.serialization) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.serialization&#95;label](../targets.md?field=ecspect.target.endpoint_fingerprint.serialization_label) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;algorithm&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_algorithm_code) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;encoding&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_encoding_code) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.
- [ecspect.target.endpoint&#95;fingerprint.unmapped&#95;serialization&#95;code](../targets.md?field=ecspect.target.endpoint_fingerprint.unmapped_serialization_code) ; propriétaire ecspect.target.endpoint&#95;fingerprint ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [8 — Hash](../ocsf-observables/8.md) | conditionnelle&#95;sur&#95;valeur | Le Hash OCSF couvre aussi des empreintes non liées aux fichiers. ECSpect distingue contenu, certificat et fuzzy hash ; un hash générique ne fournit pas un algorithme implicite. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | dictionary.types.attributes.file&#95;hash&#95;t |
| [30 — Fingerprint](../ocsf-observables/30.md) | non&#95;objet&#95;complet | OCSF Fingerprint associe un schéma/algorithme à une valeur. Les sélections ECSpect qualifiées conservent ces distinctions ; les champs génériques ne les inventent pas. SHA-384 natif, imphash PE, telfhash ELF et digests d’image conservent leur famille et leur format ; aucun algorithme n’est déduit d’une chaîne générique. Les 20 algorithmes OCSF nommés sont sélectionnables sur les empreintes réseau déjà déclarées : fingerprint.value des occurrences hassh&#95;client/server ou endpoint&#95;fingerprint.value&#95;ref vers related.hash. Les spécialisations exigent algorithm égal au nom déclaré dans la même occurrence. Le composite conserve encoding, serialization, codes et labels unmapped ; une métadonnée absente reste absente. telfhash n’a pas de code OCSF dédié : Other=99 et label explicite seulement. Un digest préfixé d’image doit être décomposé explicitement avant conversion en valeur/algorithme OCSF ; le SDK ne le transforme pas. network-fingerprint-algorithm projette uniquement le code d’algorithme lorsque sa valeur native appartient aux 20 noms reconnus et que la conversion vers le code OCSF est explicite ; ce champ seul ne constitue jamais une empreinte. JA3 et JA3S sélectionnent les champs TLS client et serveur natifs, correspondant aux objets tls.ja3&#95;hash et tls.ja3s&#95;hash OCSF : value et algorithm&#95;id=1 &#40;MD5&#41; seulement lorsque le producteur respecte ce sens. Le rôle et la méthode de construction JA3/JA3S doivent rester qualifiés ; le SDK ne calcule pas le digest et ne valide pas sa grammaire. Ce rapprochement est limité à Fingerprint &#40;30&#41;, sans déclarer une équivalence générale avec les autres usages de Hash &#40;8&#41;. | Aucun algorithme déduit du nom du conteneur, de la longueur du digest ou d’un hash générique. Les 20 sélections qualifient ces routes réseau, pas tous les propriétaires de hash de toutes les classes. Elles ne valident pas la grammaire de chaque digest ni les codes/labels amont. | objects.fingerprint.attributes.value, objects.fingerprint.attributes.algorithm&#95;id |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

