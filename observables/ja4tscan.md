---
type: reference
title: "Observable : ja4tscan"
---

# Observable : ja4tscan

[Observables](../observables.md) · [Catalogue](../index.md)

Reported tcp&#95;scan JA4-family occurrence selected by its exact existing type. Unknown/Other labels cannot supply the type; no public family grammar validation or reconstruction from sections is implied.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [ja4-value](../observables/ja4-value.md) | Requis |
| [ja4-type](../observables/ja4-type.md) | Requis |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type&#95;label](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type_label) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.section&#95;a](../targets.md?field=event.ecspect.ja4_fingerprints.section_a) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.section&#95;b](../targets.md?field=event.ecspect.ja4_fingerprints.section_b) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.section&#95;c](../targets.md?field=event.ecspect.ja4_fingerprints.section_c) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.section&#95;d](../targets.md?field=event.ecspect.ja4_fingerprints.section_d) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.unmapped.fingerprint&#95;type&#95;code](../targets.md?field=event.ecspect.ja4_fingerprints.unmapped.fingerprint_type_code) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.unmapped.fingerprint&#95;type&#95;label](../targets.md?field=event.ecspect.ja4_fingerprints.unmapped.fingerprint_type_label) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |
| [event.ecspect.ja4&#95;fingerprints.value](../targets.md?field=event.ecspect.ja4_fingerprints.value) | event.ecspect.ja4&#95;fingerprints | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| ja4-type | [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type) | Requis |
| ja4-value | [event.ecspect.ja4&#95;fingerprints.value](../targets.md?field=event.ecspect.ja4_fingerprints.value) | Requis |

Conditions :

- [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type) = tcp&#95;scan ; comparaison exacte.

Contexte déclaré :

- [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.fingerprint&#95;type&#95;label](../targets.md?field=event.ecspect.ja4_fingerprints.fingerprint_type_label) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.section&#95;a](../targets.md?field=event.ecspect.ja4_fingerprints.section_a) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.section&#95;b](../targets.md?field=event.ecspect.ja4_fingerprints.section_b) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.section&#95;c](../targets.md?field=event.ecspect.ja4_fingerprints.section_c) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.section&#95;d](../targets.md?field=event.ecspect.ja4_fingerprints.section_d) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.unmapped.fingerprint&#95;type&#95;code](../targets.md?field=event.ecspect.ja4_fingerprints.unmapped.fingerprint_type_code) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.
- [event.ecspect.ja4&#95;fingerprints.unmapped.fingerprint&#95;type&#95;label](../targets.md?field=event.ecspect.ja4_fingerprints.unmapped.fingerprint_type_label) ; propriétaire event.ecspect.ja4&#95;fingerprints ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : OCSF possède l’objet ja4&#95;fingerprint &#40;valeur, type et sections&#41;, sans annotation ni type autonome dans l’énumération observable 1.9.0. Aucun rapprochement automatique avec Fingerprint/Hash n’est déclaré. Les sélections JA4 conservent le type et les métadonnées du même élément ; un code Unknown/Other ne qualifie pas une famille connue..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

