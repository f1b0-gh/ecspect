---
type: reference
title: "OCSF objects / request"
---

# OCSF objects / request

[Catalogue](../index.md)

Request Elements

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| containers | object&#95;t | [ecspect.target.reported&#95;observation&#95;request.containers — ligne 67399](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67399.md) | Chemins vérifiés ; sens à qualifier | When working with containerized applications, the set of containers which write to the standard the output of a particular logging driver. For example, this may be the set of containers involved in handling api requests and responses for a containerized application. |
| data | json&#95;t | [ecspect.target.api.request&#95;data&#95;json — ligne 574](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/574.md), [ecspect.target.api.request&#95;data&#95;json — ligne 576](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/576.md), [ecspect.target.reported&#95;observation&#95;request.data&#95;json — ligne 67396](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67396.md) | Chemins vérifiés ; sens à qualifier | The additional data that is associated with the api request. |
| flags | string&#95;t | [ecspect.target.api.request&#95;flags — ligne 4720](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4720.md), [ecspect.target.reported&#95;observation&#95;request.flags — ligne 67397](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67397.md) | Chemins vérifiés ; sens à qualifier | The communication flags that are associated with the api request. |
| uid | string&#95;t | [ecspect.target.api.request&#95;id — ligne 4719](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4719.md), [ecspect.target.reported&#95;observation&#95;request.uid — ligne 67398](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67398.md) | Chemins vérifiés ; sens à qualifier | The unique request identifier. |

