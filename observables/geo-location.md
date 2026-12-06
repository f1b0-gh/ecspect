---
type: reference
title: "Observable : geo-location"
---

# Observable : geo-location

[Observables](../observables.md) · [Catalogue](../index.md)

Point and reported geographic metadata from the same native owner. Accuracy/altitude retain source strings, units and special labels; no inferred altitude from a third coordinate, ISP organization, or missing coordinate.

**Composite** · Rôle : Non spécifié.

Recette admise par le SDK. Cette admission ne certifie ni une conversion OCSF complète, ni la qualité des événements d'une source, ni une recherche historique. Les composants requis le sont pour former l'observable, pas pour tous les événements.

Type de valeur : geo&#95;point.

## Composants

| Observable | Présence dans la composition |
| --- | --- |
| [geo-point](../observables/geo-point.md) | Requis |
| [country](../observables/country.md) | Facultatif |
| [geo-city](../observables/geo-city.md) | Facultatif |
| [geo-region-code](../observables/geo-region-code.md) | Facultatif |
| [geo-postal-code](../observables/geo-postal-code.md) | Facultatif |

## Champs et propriétaires

| Champ | Propriétaire de l’occurrence | Lecture |
| --- | --- | --- |
| client.geo.city&#95;name | client.geo | Valeur du champ |
| client.geo.continent&#95;name | client.geo | Valeur du champ |
| client.geo.country&#95;iso&#95;code | client.geo | Valeur du champ |
| [client.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=client.geo.ecspect.context.geodetic_altitude) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=client.geo.ecspect.context.geodetic_vertical_accuracy) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=client.geo.ecspect.context.horizontal_accuracy) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=client.geo.ecspect.context.is_on_premises) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.isp&#95;name](../targets.md?field=client.geo.ecspect.context.isp_name) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=client.geo.ecspect.context.pressure_altitude) | client.geo | Valeur du champ |
| [client.geo.ecspect.context.provider](../targets.md?field=client.geo.ecspect.context.provider) | client.geo | Valeur du champ |
| client.geo.location | client.geo | Valeur du champ |
| client.geo.name | client.geo | Valeur du champ |
| client.geo.postal&#95;code | client.geo | Valeur du champ |
| client.geo.region&#95;iso&#95;code | client.geo | Valeur du champ |
| client.geo.region&#95;name | client.geo | Valeur du champ |
| client.geo.timezone | client.geo | Valeur du champ |
| destination.geo.city&#95;name | destination.geo | Valeur du champ |
| destination.geo.continent&#95;name | destination.geo | Valeur du champ |
| destination.geo.country&#95;iso&#95;code | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=destination.geo.ecspect.context.geodetic_altitude) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=destination.geo.ecspect.context.geodetic_vertical_accuracy) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=destination.geo.ecspect.context.horizontal_accuracy) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=destination.geo.ecspect.context.is_on_premises) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.isp&#95;name](../targets.md?field=destination.geo.ecspect.context.isp_name) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=destination.geo.ecspect.context.pressure_altitude) | destination.geo | Valeur du champ |
| [destination.geo.ecspect.context.provider](../targets.md?field=destination.geo.ecspect.context.provider) | destination.geo | Valeur du champ |
| [destination.geo.location](../targets.md?field=destination.geo.location) | destination.geo | Valeur du champ |
| destination.geo.name | destination.geo | Valeur du champ |
| destination.geo.postal&#95;code | destination.geo | Valeur du champ |
| destination.geo.region&#95;iso&#95;code | destination.geo | Valeur du champ |
| destination.geo.region&#95;name | destination.geo | Valeur du champ |
| destination.geo.timezone | destination.geo | Valeur du champ |
| host.geo.city&#95;name | host.geo | Valeur du champ |
| host.geo.continent&#95;name | host.geo | Valeur du champ |
| host.geo.country&#95;iso&#95;code | host.geo | Valeur du champ |
| [host.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=host.geo.ecspect.context.geodetic_altitude) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=host.geo.ecspect.context.geodetic_vertical_accuracy) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=host.geo.ecspect.context.horizontal_accuracy) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=host.geo.ecspect.context.is_on_premises) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.isp&#95;name](../targets.md?field=host.geo.ecspect.context.isp_name) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=host.geo.ecspect.context.pressure_altitude) | host.geo | Valeur du champ |
| [host.geo.ecspect.context.provider](../targets.md?field=host.geo.ecspect.context.provider) | host.geo | Valeur du champ |
| host.geo.location | host.geo | Valeur du champ |
| host.geo.name | host.geo | Valeur du champ |
| host.geo.postal&#95;code | host.geo | Valeur du champ |
| host.geo.region&#95;iso&#95;code | host.geo | Valeur du champ |
| host.geo.region&#95;name | host.geo | Valeur du champ |
| host.geo.timezone | host.geo | Valeur du champ |
| host.target.geo.city&#95;name | host.target.geo | Valeur du champ |
| host.target.geo.continent&#95;name | host.target.geo | Valeur du champ |
| host.target.geo.country&#95;iso&#95;code | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=host.target.geo.ecspect.context.geodetic_altitude) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=host.target.geo.ecspect.context.geodetic_vertical_accuracy) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=host.target.geo.ecspect.context.horizontal_accuracy) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=host.target.geo.ecspect.context.is_on_premises) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.isp&#95;name](../targets.md?field=host.target.geo.ecspect.context.isp_name) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=host.target.geo.ecspect.context.pressure_altitude) | host.target.geo | Valeur du champ |
| [host.target.geo.ecspect.context.provider](../targets.md?field=host.target.geo.ecspect.context.provider) | host.target.geo | Valeur du champ |
| host.target.geo.location | host.target.geo | Valeur du champ |
| host.target.geo.name | host.target.geo | Valeur du champ |
| host.target.geo.postal&#95;code | host.target.geo | Valeur du champ |
| host.target.geo.region&#95;iso&#95;code | host.target.geo | Valeur du champ |
| host.target.geo.region&#95;name | host.target.geo | Valeur du champ |
| host.target.geo.timezone | host.target.geo | Valeur du champ |
| observer.geo.city&#95;name | observer.geo | Valeur du champ |
| observer.geo.continent&#95;name | observer.geo | Valeur du champ |
| observer.geo.country&#95;iso&#95;code | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=observer.geo.ecspect.context.geodetic_altitude) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=observer.geo.ecspect.context.geodetic_vertical_accuracy) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=observer.geo.ecspect.context.horizontal_accuracy) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=observer.geo.ecspect.context.is_on_premises) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.isp&#95;name](../targets.md?field=observer.geo.ecspect.context.isp_name) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=observer.geo.ecspect.context.pressure_altitude) | observer.geo | Valeur du champ |
| [observer.geo.ecspect.context.provider](../targets.md?field=observer.geo.ecspect.context.provider) | observer.geo | Valeur du champ |
| observer.geo.location | observer.geo | Valeur du champ |
| observer.geo.name | observer.geo | Valeur du champ |
| observer.geo.postal&#95;code | observer.geo | Valeur du champ |
| observer.geo.region&#95;iso&#95;code | observer.geo | Valeur du champ |
| observer.geo.region&#95;name | observer.geo | Valeur du champ |
| observer.geo.timezone | observer.geo | Valeur du champ |
| server.geo.city&#95;name | server.geo | Valeur du champ |
| server.geo.continent&#95;name | server.geo | Valeur du champ |
| server.geo.country&#95;iso&#95;code | server.geo | Valeur du champ |
| [server.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=server.geo.ecspect.context.geodetic_altitude) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=server.geo.ecspect.context.geodetic_vertical_accuracy) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=server.geo.ecspect.context.horizontal_accuracy) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=server.geo.ecspect.context.is_on_premises) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.isp&#95;name](../targets.md?field=server.geo.ecspect.context.isp_name) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=server.geo.ecspect.context.pressure_altitude) | server.geo | Valeur du champ |
| [server.geo.ecspect.context.provider](../targets.md?field=server.geo.ecspect.context.provider) | server.geo | Valeur du champ |
| server.geo.location | server.geo | Valeur du champ |
| server.geo.name | server.geo | Valeur du champ |
| server.geo.postal&#95;code | server.geo | Valeur du champ |
| server.geo.region&#95;iso&#95;code | server.geo | Valeur du champ |
| server.geo.region&#95;name | server.geo | Valeur du champ |
| server.geo.timezone | server.geo | Valeur du champ |
| source.geo.city&#95;name | source.geo | Valeur du champ |
| source.geo.continent&#95;name | source.geo | Valeur du champ |
| source.geo.country&#95;iso&#95;code | source.geo | Valeur du champ |
| [source.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=source.geo.ecspect.context.geodetic_altitude) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=source.geo.ecspect.context.geodetic_vertical_accuracy) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=source.geo.ecspect.context.horizontal_accuracy) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=source.geo.ecspect.context.is_on_premises) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.isp&#95;name](../targets.md?field=source.geo.ecspect.context.isp_name) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=source.geo.ecspect.context.pressure_altitude) | source.geo | Valeur du champ |
| [source.geo.ecspect.context.provider](../targets.md?field=source.geo.ecspect.context.provider) | source.geo | Valeur du champ |
| [source.geo.location](../targets.md?field=source.geo.location) | source.geo | Valeur du champ |
| source.geo.name | source.geo | Valeur du champ |
| source.geo.postal&#95;code | source.geo | Valeur du champ |
| source.geo.region&#95;iso&#95;code | source.geo | Valeur du champ |
| source.geo.region&#95;name | source.geo | Valeur du champ |
| source.geo.timezone | source.geo | Valeur du champ |
| threat.enrichments.indicator.geo.city&#95;name | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.continent&#95;name | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.country&#95;iso&#95;code | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.geodetic_altitude) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.geodetic_vertical_accuracy) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.horizontal_accuracy) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.is_on_premises) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.isp&#95;name](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.isp_name) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.pressure_altitude) | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.enrichments.indicator.geo.ecspect.context.provider](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.provider) | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.location | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.name | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.postal&#95;code | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.region&#95;iso&#95;code | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.region&#95;name | threat.enrichments.indicator.geo | Valeur du champ |
| threat.enrichments.indicator.geo.timezone | threat.enrichments.indicator.geo | Valeur du champ |
| [threat.indicator.geo.city&#95;name](../targets.md?field=threat.indicator.geo.city_name) | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.continent&#95;name | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.country&#95;iso&#95;code](../targets.md?field=threat.indicator.geo.country_iso_code) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=threat.indicator.geo.ecspect.context.geodetic_altitude) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=threat.indicator.geo.ecspect.context.geodetic_vertical_accuracy) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=threat.indicator.geo.ecspect.context.horizontal_accuracy) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=threat.indicator.geo.ecspect.context.is_on_premises) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.isp&#95;name](../targets.md?field=threat.indicator.geo.ecspect.context.isp_name) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=threat.indicator.geo.ecspect.context.pressure_altitude) | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.ecspect.context.provider](../targets.md?field=threat.indicator.geo.ecspect.context.provider) | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.location | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.name | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.postal&#95;code | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.region&#95;iso&#95;code | threat.indicator.geo | Valeur du champ |
| [threat.indicator.geo.region&#95;name](../targets.md?field=threat.indicator.geo.region_name) | threat.indicator.geo | Valeur du champ |
| threat.indicator.geo.timezone | threat.indicator.geo | Valeur du champ |

## Associations et occurrences

Les alternatives restent séparées. Aucun produit cartésien entre éléments de tableaux indépendants.

### Alternative 1 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | [source.geo.location](../targets.md?field=source.geo.location) | Requis |
| country | source.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | source.geo.city&#95;name | Facultatif |
| geo-postal-code | source.geo.postal&#95;code | Facultatif |
| geo-region-code | source.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- source.geo.continent&#95;name ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=source.geo.ecspect.context.geodetic_altitude) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=source.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=source.geo.ecspect.context.horizontal_accuracy) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=source.geo.ecspect.context.is_on_premises) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.isp&#95;name](../targets.md?field=source.geo.ecspect.context.isp_name) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=source.geo.ecspect.context.pressure_altitude) ; propriétaire source.geo ; Valeur du champ.
- [source.geo.ecspect.context.provider](../targets.md?field=source.geo.ecspect.context.provider) ; propriétaire source.geo ; Valeur du champ.
- source.geo.name ; propriétaire source.geo ; Valeur du champ.
- source.geo.region&#95;name ; propriétaire source.geo ; Valeur du champ.
- source.geo.timezone ; propriétaire source.geo ; Valeur du champ.

### Alternative 2 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | [destination.geo.location](../targets.md?field=destination.geo.location) | Requis |
| country | destination.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | destination.geo.city&#95;name | Facultatif |
| geo-postal-code | destination.geo.postal&#95;code | Facultatif |
| geo-region-code | destination.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- destination.geo.continent&#95;name ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=destination.geo.ecspect.context.geodetic_altitude) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=destination.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=destination.geo.ecspect.context.horizontal_accuracy) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=destination.geo.ecspect.context.is_on_premises) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.isp&#95;name](../targets.md?field=destination.geo.ecspect.context.isp_name) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=destination.geo.ecspect.context.pressure_altitude) ; propriétaire destination.geo ; Valeur du champ.
- [destination.geo.ecspect.context.provider](../targets.md?field=destination.geo.ecspect.context.provider) ; propriétaire destination.geo ; Valeur du champ.
- destination.geo.name ; propriétaire destination.geo ; Valeur du champ.
- destination.geo.region&#95;name ; propriétaire destination.geo ; Valeur du champ.
- destination.geo.timezone ; propriétaire destination.geo ; Valeur du champ.

### Alternative 3 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | client.geo.location | Requis |
| country | client.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | client.geo.city&#95;name | Facultatif |
| geo-postal-code | client.geo.postal&#95;code | Facultatif |
| geo-region-code | client.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- client.geo.continent&#95;name ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=client.geo.ecspect.context.geodetic_altitude) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=client.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=client.geo.ecspect.context.horizontal_accuracy) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=client.geo.ecspect.context.is_on_premises) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.isp&#95;name](../targets.md?field=client.geo.ecspect.context.isp_name) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=client.geo.ecspect.context.pressure_altitude) ; propriétaire client.geo ; Valeur du champ.
- [client.geo.ecspect.context.provider](../targets.md?field=client.geo.ecspect.context.provider) ; propriétaire client.geo ; Valeur du champ.
- client.geo.name ; propriétaire client.geo ; Valeur du champ.
- client.geo.region&#95;name ; propriétaire client.geo ; Valeur du champ.
- client.geo.timezone ; propriétaire client.geo ; Valeur du champ.

### Alternative 4 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | server.geo.location | Requis |
| country | server.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | server.geo.city&#95;name | Facultatif |
| geo-postal-code | server.geo.postal&#95;code | Facultatif |
| geo-region-code | server.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- server.geo.continent&#95;name ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=server.geo.ecspect.context.geodetic_altitude) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=server.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=server.geo.ecspect.context.horizontal_accuracy) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=server.geo.ecspect.context.is_on_premises) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.isp&#95;name](../targets.md?field=server.geo.ecspect.context.isp_name) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=server.geo.ecspect.context.pressure_altitude) ; propriétaire server.geo ; Valeur du champ.
- [server.geo.ecspect.context.provider](../targets.md?field=server.geo.ecspect.context.provider) ; propriétaire server.geo ; Valeur du champ.
- server.geo.name ; propriétaire server.geo ; Valeur du champ.
- server.geo.region&#95;name ; propriétaire server.geo ; Valeur du champ.
- server.geo.timezone ; propriétaire server.geo ; Valeur du champ.

### Alternative 5 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | host.geo.location | Requis |
| country | host.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | host.geo.city&#95;name | Facultatif |
| geo-postal-code | host.geo.postal&#95;code | Facultatif |
| geo-region-code | host.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- host.geo.continent&#95;name ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=host.geo.ecspect.context.geodetic_altitude) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=host.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=host.geo.ecspect.context.horizontal_accuracy) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=host.geo.ecspect.context.is_on_premises) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.isp&#95;name](../targets.md?field=host.geo.ecspect.context.isp_name) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=host.geo.ecspect.context.pressure_altitude) ; propriétaire host.geo ; Valeur du champ.
- [host.geo.ecspect.context.provider](../targets.md?field=host.geo.ecspect.context.provider) ; propriétaire host.geo ; Valeur du champ.
- host.geo.name ; propriétaire host.geo ; Valeur du champ.
- host.geo.region&#95;name ; propriétaire host.geo ; Valeur du champ.
- host.geo.timezone ; propriétaire host.geo ; Valeur du champ.

### Alternative 6 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | host.target.geo.location | Requis |
| country | host.target.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | host.target.geo.city&#95;name | Facultatif |
| geo-postal-code | host.target.geo.postal&#95;code | Facultatif |
| geo-region-code | host.target.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- host.target.geo.continent&#95;name ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=host.target.geo.ecspect.context.geodetic_altitude) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=host.target.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=host.target.geo.ecspect.context.horizontal_accuracy) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=host.target.geo.ecspect.context.is_on_premises) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.isp&#95;name](../targets.md?field=host.target.geo.ecspect.context.isp_name) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=host.target.geo.ecspect.context.pressure_altitude) ; propriétaire host.target.geo ; Valeur du champ.
- [host.target.geo.ecspect.context.provider](../targets.md?field=host.target.geo.ecspect.context.provider) ; propriétaire host.target.geo ; Valeur du champ.
- host.target.geo.name ; propriétaire host.target.geo ; Valeur du champ.
- host.target.geo.region&#95;name ; propriétaire host.target.geo ; Valeur du champ.
- host.target.geo.timezone ; propriétaire host.target.geo ; Valeur du champ.

### Alternative 7 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | observer.geo.location | Requis |
| country | observer.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | observer.geo.city&#95;name | Facultatif |
| geo-postal-code | observer.geo.postal&#95;code | Facultatif |
| geo-region-code | observer.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- observer.geo.continent&#95;name ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=observer.geo.ecspect.context.geodetic_altitude) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=observer.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=observer.geo.ecspect.context.horizontal_accuracy) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=observer.geo.ecspect.context.is_on_premises) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.isp&#95;name](../targets.md?field=observer.geo.ecspect.context.isp_name) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=observer.geo.ecspect.context.pressure_altitude) ; propriétaire observer.geo ; Valeur du champ.
- [observer.geo.ecspect.context.provider](../targets.md?field=observer.geo.ecspect.context.provider) ; propriétaire observer.geo ; Valeur du champ.
- observer.geo.name ; propriétaire observer.geo ; Valeur du champ.
- observer.geo.region&#95;name ; propriétaire observer.geo ; Valeur du champ.
- observer.geo.timezone ; propriétaire observer.geo ; Valeur du champ.

### Alternative 8 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | threat.indicator.geo.location | Requis |
| country | [threat.indicator.geo.country&#95;iso&#95;code](../targets.md?field=threat.indicator.geo.country_iso_code) | Facultatif |
| geo-city | [threat.indicator.geo.city&#95;name](../targets.md?field=threat.indicator.geo.city_name) | Facultatif |
| geo-postal-code | threat.indicator.geo.postal&#95;code | Facultatif |
| geo-region-code | threat.indicator.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- threat.indicator.geo.continent&#95;name ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=threat.indicator.geo.ecspect.context.geodetic_altitude) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=threat.indicator.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=threat.indicator.geo.ecspect.context.horizontal_accuracy) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=threat.indicator.geo.ecspect.context.is_on_premises) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.isp&#95;name](../targets.md?field=threat.indicator.geo.ecspect.context.isp_name) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=threat.indicator.geo.ecspect.context.pressure_altitude) ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.ecspect.context.provider](../targets.md?field=threat.indicator.geo.ecspect.context.provider) ; propriétaire threat.indicator.geo ; Valeur du champ.
- threat.indicator.geo.name ; propriétaire threat.indicator.geo ; Valeur du champ.
- [threat.indicator.geo.region&#95;name](../targets.md?field=threat.indicator.geo.region_name) ; propriétaire threat.indicator.geo ; Valeur du champ.
- threat.indicator.geo.timezone ; propriétaire threat.indicator.geo ; Valeur du champ.

### Alternative 9 — Même occurrence

| Composant | Champ | Présence |
| --- | --- | --- |
| geo-point | threat.enrichments.indicator.geo.location | Requis |
| country | threat.enrichments.indicator.geo.country&#95;iso&#95;code | Facultatif |
| geo-city | threat.enrichments.indicator.geo.city&#95;name | Facultatif |
| geo-postal-code | threat.enrichments.indicator.geo.postal&#95;code | Facultatif |
| geo-region-code | threat.enrichments.indicator.geo.region&#95;iso&#95;code | Facultatif |


Contexte déclaré :

- threat.enrichments.indicator.geo.continent&#95;name ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.geodetic&#95;altitude](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.geodetic_altitude) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.geodetic&#95;vertical&#95;accuracy](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.geodetic_vertical_accuracy) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.horizontal&#95;accuracy](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.horizontal_accuracy) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.is&#95;on&#95;premises](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.is_on_premises) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.isp&#95;name](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.isp_name) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.pressure&#95;altitude](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.pressure_altitude) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- [threat.enrichments.indicator.geo.ecspect.context.provider](../targets.md?field=threat.enrichments.indicator.geo.ecspect.context.provider) ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- threat.enrichments.indicator.geo.name ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- threat.enrichments.indicator.geo.region&#95;name ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.
- threat.enrichments.indicator.geo.timezone ; propriétaire threat.enrichments.indicator.geo ; Valeur du champ.

## Correspondances OCSF

Ces relations déclarées conservent leurs conditions ; elles ne certifient pas une conversion complète.

| Type OCSF | Portée déclarée | Conditions et limites | Exclusions | Propriétés OCSF |
| --- | --- | --- | --- | --- |
| [26 — Geo Location](../ocsf-observables/26.md) | non&#95;objet&#95;complet | geo-point conserve le geo&#95;point natif : objet lat/lon, tuple longitude/latitude avec troisième coordonnée facultative, GeoJSON Point ou geohash. La projection est conditionnelle à la représentation : lat/long pour les coordonnées numériques, coordinates OCSF seulement pour la paire de deux valeurs, geohash pour la chaîne ; aucune conversion automatique ni équivalence spatiale. geo-location exige un point et associe les facettes et contextes du même propriétaire : pays, ville, code de subdivision, code postal, continent, description qualifiée, fournisseur, présence sur site, nom ISP, altitudes et précisions déclarées. Les unités et libellés spéciaux restent ceux de la source ; la troisième coordonnée ne devient pas une altitude OCSF. Pour country, seuls les champs &#42;.geo.country&#95;iso&#95;code sont rapprochés ici ; seen&#95;country reste dans le type 14. region correspond au code region&#95;iso&#95;code, jamais à region&#95;name ; geo.name ne correspond à desc que si le producteur le qualifie comme description. Les propriétés coordinates et isp sont dépréciées en OCSF 1.9.0, mais leur valeur reste conservable. Stockage/recherche par représentation JSON exacte, sans calcul spatial. | Objet OCSF complet non reconstruit : aerial&#95;height, noms de région, fuseaux et seen&#95;country sans rôle géographique restent hors projection. Les coordonnées partielles ou invalides ne produisent pas de point. Aucun décodage de geohash, aucune conversion d’unité ou association entre propriétaires ; un contexte isolé sans point ne produit pas geo-location. L’objet unmanned&#95;system&#95;operating&#95;area, également annoté par le type 26, reste hors projection : un point ne décrit pas une zone d’opération, son rayon, ses bornes d’altitude ou sa période. | objects.location.attributes.lat, objects.location.attributes.long, objects.location.attributes.coordinates, objects.location.attributes.geohash, objects.location.attributes.country, objects.location.attributes.city, objects.location.attributes.region, objects.location.attributes.postal&#95;code, objects.location.attributes.continent, objects.location.attributes.desc, objects.location.attributes.provider, objects.location.attributes.is&#95;on&#95;premises, objects.location.attributes.isp, objects.location.attributes.geodetic&#95;altitude, objects.location.attributes.pressure&#95;altitude, objects.location.attributes.geodetic&#95;vertical&#95;accuracy, objects.location.attributes.horizontal&#95;accuracy |

## Provenance

Source Nickel : observables/main.ncl. Empreinte évaluée : `78163783909c84f3ad0c5e3bad8ce032e1c3ae292e79aba0e1dbc042b83be934`. Registre SDK : `bba8c0ed7cc26fec376c069612f920167082e20e156c1332f14c5b16ccbe7c28`. Catalogue : `3ad7b3fc09dc614b90f63e16088ba6acd648a0520e58d9730e58c0bba01c4ce0`.

