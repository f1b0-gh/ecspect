---
type: reference
title: "Observable : x509-identity"
---

# Observable : x509-identity

[Observables](../observables.md) · [Catalogue](../index.md)



**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [x509-serial](../observables/x509-serial.md) | Requis |
| [x509-issuer](../observables/x509-issuer.md) | Requis |
| [x509-subject](../observables/x509-subject.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| [tls.client.x509.issuer.distinguished&#95;name](../targets.md?field=tls.client.x509.issuer.distinguished_name) | tls.client.x509 | Valeur du champ |
| [tls.client.x509.not&#95;after](../targets.md?field=tls.client.x509.not_after) | tls.client.x509 | Valeur du champ |
| tls.client.x509.not&#95;before | tls.client.x509 | Valeur du champ |
| [tls.client.x509.serial&#95;number](../targets.md?field=tls.client.x509.serial_number) | tls.client.x509 | Valeur du champ |
| [tls.client.x509.subject.distinguished&#95;name](../targets.md?field=tls.client.x509.subject.distinguished_name) | tls.client.x509 | Valeur du champ |
| [tls.server.x509.issuer.distinguished&#95;name](../targets.md?field=tls.server.x509.issuer.distinguished_name) | tls.server.x509 | Valeur du champ |
| [tls.server.x509.not&#95;after](../targets.md?field=tls.server.x509.not_after) | tls.server.x509 | Valeur du champ |
| tls.server.x509.not&#95;before | tls.server.x509 | Valeur du champ |
| [tls.server.x509.serial&#95;number](../targets.md?field=tls.server.x509.serial_number) | tls.server.x509 | Valeur du champ |
| [tls.server.x509.subject.distinguished&#95;name](../targets.md?field=tls.server.x509.subject.distinguished_name) | tls.server.x509 | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| x509-issuer | [tls.client.x509.issuer.distinguished&#95;name](../targets.md?field=tls.client.x509.issuer.distinguished_name) | Requis |
| x509-serial | [tls.client.x509.serial&#95;number](../targets.md?field=tls.client.x509.serial_number) | Requis |
| x509-subject | [tls.client.x509.subject.distinguished&#95;name](../targets.md?field=tls.client.x509.subject.distinguished_name) | Facultatif |


Contexte déclaré :

- [tls.client.x509.not&#95;after](../targets.md?field=tls.client.x509.not_after) ; propriétaire tls.client.x509 ; Valeur du champ.
- tls.client.x509.not&#95;before ; propriétaire tls.client.x509 ; Valeur du champ.

### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| x509-issuer | [tls.server.x509.issuer.distinguished&#95;name](../targets.md?field=tls.server.x509.issuer.distinguished_name) | Requis |
| x509-serial | [tls.server.x509.serial&#95;number](../targets.md?field=tls.server.x509.serial_number) | Requis |
| x509-subject | [tls.server.x509.subject.distinguished&#95;name](../targets.md?field=tls.server.x509.subject.distinguished_name) | Facultatif |


Contexte déclaré :

- [tls.server.x509.not&#95;after](../targets.md?field=tls.server.x509.not_after) ; propriétaire tls.server.x509 ; Valeur du champ.
- tls.server.x509.not&#95;before ; propriétaire tls.server.x509 ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

Aucune correspondance déclarée. Statut : sans&#95;type&#95;ocsf&#95;dedie. Motif : Identité, sujet, émetteur ou noms alternatifs du certificat ; pas de type observable Certificate autonome dans cette énumération. Ne pas les confondre avec Fingerprint ou Serial Number, rapprochés séparément..

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

