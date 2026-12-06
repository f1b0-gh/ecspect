---
type: reference
title: "Observable : geo-point"
---

# Observable : geo-point

[Observables](../observables.md) · [Catalogue](../index.md)

Native point preserved as a numeric lat/lon object, longitude-first coordinate tuple, GeoJSON Point or geohash. Exact representation lookup only; no geospatial normalization. Lists of points retain each pointer, numeric tuples stay atomic.

**Simple** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : geo&#95;point.

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.geo.location | client.geo | Valeur du champ |
| [destination.geo.location](../targets.md?field=destination.geo.location) | destination.geo | Valeur du champ |
| host.geo.location | host.geo | Valeur du champ |
| host.target.geo.location | host.target.geo | Valeur du champ |
| observer.geo.location | observer.geo | Valeur du champ |
| server.geo.location | server.geo | Valeur du champ |
| [source.geo.location](../targets.md?field=source.geo.location) | source.geo | Valeur du champ |
| threat.enrichments.indicator.geo.location | threat.enrichments.indicator.geo | Valeur du champ |
| threat.indicator.geo.location | threat.indicator.geo | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | [source.geo.location](../targets.md?field=source.geo.location) | Requis |


### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | [destination.geo.location](../targets.md?field=destination.geo.location) | Requis |


### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | client.geo.location | Requis |


### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | server.geo.location | Requis |


### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | host.geo.location | Requis |


### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | host.target.geo.location | Requis |


### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | observer.geo.location | Requis |


### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | threat.indicator.geo.location | Requis |


### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | threat.enrichments.indicator.geo.location | Requis |


## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [26 — Geo Location](../ocsf-observables/26.md) | non&#95;objet&#95;complet | geo-point conserve le geo&#95;point natif : objet lat/lon, tuple longitude/latitude avec troisième coordonnée facultative, GeoJSON Point ou geohash. La projection est conditionnelle à la représentation : lat/long pour les coordonnées numériques, coordinates OCSF seulement pour la paire de deux valeurs, geohash pour la chaîne ; aucune conversion automatique ni équivalence spatiale. geo-location exige un point et associe les facettes et contextes du même propriétaire : pays, ville, code de subdivision, code postal, continent, description qualifiée, fournisseur, présence sur site, nom ISP, altitudes et précisions déclarées. Les unités et libellés spéciaux restent ceux de la source ; la troisième coordonnée ne devient pas une altitude OCSF. Pour country, seuls les champs &#42;.geo.country&#95;iso&#95;code sont rapprochés ici ; seen&#95;country reste dans le type 14. region correspond au code region&#95;iso&#95;code, jamais à region&#95;name ; geo.name ne correspond à desc que si le producteur le qualifie comme description. Les propriétés coordinates et isp sont dépréciées en OCSF 1.9.0, mais leur valeur reste conservable. Stockage/recherche par représentation JSON exacte, sans calcul spatial. | Objet OCSF complet non reconstruit : aerial&#95;height, noms de région, fuseaux et seen&#95;country sans rôle géographique restent hors projection. Les coordonnées partielles ou invalides ne produisent pas de point. Aucun décodage de geohash, aucune conversion d’unité ou association entre propriétaires ; un contexte isolé sans point ne produit pas geo-location. L’objet unmanned&#95;system&#95;operating&#95;area, également annoté par le type 26, reste hors projection : un point ne décrit pas une zone d’opération, son rayon, ses bornes d’altitude ou sa période. | objects.location.attributes.lat, objects.location.attributes.long, objects.location.attributes.coordinates, objects.location.attributes.geohash |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

