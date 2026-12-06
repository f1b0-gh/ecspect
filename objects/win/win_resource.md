---
type: reference
title: "OCSF objects / win/win_resource"
---

# OCSF objects / win/win&#95;resource

[Catalogue](../../index.md)

Windows Resource

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| created&#95;time | timestamp&#95;t | [entity.target.ecspect.resource.created&#95;at — ligne 11836](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11836.md) | Chemins vérifiés ; sens à qualifier | The time when the resource was created. |
| created&#95;time&#95;dt | datetime&#95;t | [entity.target.ecspect.resource.created&#95;time&#95;dt&#95;text — ligne 11837](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11837.md) | Chemins vérifiés ; sens à qualifier | The time when the resource was created. |
| data | json&#95;t | [entity.target.raw.data — ligne 11838](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11838.md) | Chemins vérifiés ; sens à qualifier | Additional data describing the resource. |
| data&#95;classification | object&#95;t | [entity.target.ecspect.classification&#95;sources.single&#95;ref — ligne 11839](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11839.md) | Chemins vérifiés ; sens à qualifier | The Data Classification object includes information about data classification levels and data category types. |
| data&#95;classifications | object&#95;t | [entity.target.ecspect.classification&#95;sources.list&#95;refs — ligne 11840](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11840.md) | Chemins vérifiés ; sens à qualifier | A list of Data Classification objects, that include information about data classification levels and data category types, identified by a classifier. |
| details | string&#95;t | [entity.target.ecspect.resource.description — ligne 11841](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11841.md) | Chemins vérifiés ; sens à qualifier | The string detailing the attributes of the resource object. |
| labels | string&#95;t | [entity.target.ecspect.resource.labels — ligne 11842](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11842.md) | Chemins vérifiés ; sens à qualifier | The list of labels associated to the resource. |
| modified&#95;time | timestamp&#95;t | [entity.target.ecspect.resource.modified&#95;at — ligne 11843](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11843.md) | Chemins vérifiés ; sens à qualifier | The time when the resource was last modified. |
| modified&#95;time&#95;dt | datetime&#95;t | [entity.target.ecspect.resource.modified&#95;time&#95;dt&#95;text — ligne 11844](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11844.md) | Chemins vérifiés ; sens à qualifier | The time when the resource was last modified. |
| name | string&#95;t | [entity.target.name — ligne 11845](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11845.md) | Chemins vérifiés ; sens à qualifier | The name of the resource object. |
| svc&#95;name | string&#95;t | [entity.target.ecspect.windows&#95;resource.object&#95;server&#95;name&#95;ref — ligne 11847](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11847.md), [entity.target.relationships.depends&#95;on.service.name — ligne 11846](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11846.md) | Chemins vérifiés ; sens à qualifier | The Windows service acting as the object server for the resource object, such as Security or Security Account Manager. |
| tags | object&#95;t | [entity.target.ecspect.resource.tags — ligne 11848](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11848.md) | Chemins vérifiés ; sens à qualifier | The list of tags; &lt;code&gt;{key:value}&lt;/code&gt; pairs associated to the resource. |
| type | string&#95;t | [entity.target.ecspect.windows&#95;resource.type&#95;label&#95;ref — ligne 11849](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11849.md) | Chemins vérifiés ; sens à qualifier | The type of the Windows resource object. |
| type&#95;id | integer&#95;t | [entity.target.ecspect.windows&#95;resource.type&#95;kind&#95;ref — ligne 11850](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11850.md), [entity.target.ecspect.windows&#95;resource.unmapped&#95;type&#95;code — ligne 11851](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11851.md) | Chemins vérifiés ; sens à qualifier | The normalized type identifier of the Windows resource object accessed. |
| uid | resource&#95;uid&#95;t | [entity.target.ecspect.windows&#95;resource.handle — ligne 11852](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11852.md) | Chemins vérifiés ; sens à qualifier | The Windows provided handle identifier for the resource object |
| uid&#95;alt | resource&#95;uid&#95;t | [entity.target.raw.uid&#95;alt — ligne 11853](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11853.md) | Chemins vérifiés ; sens à qualifier | The alternative unique identifier of the resource. |
| uid&#95;numeric | long&#95;t | [entity.target.ecspect.windows&#95;resource.handle&#95;numeric — ligne 11854](../../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11854.md) | Chemins vérifiés ; sens à qualifier | The &lt;code&gt;uid&lt;/code&gt; attribute in numeric form where applicable.&lt;br&gt;&lt;strong&gt;Note:&lt;/strong&gt; Producers may populate &lt;code&gt;uid&#95;numeric&lt;/code&gt; only in addition to &lt;code&gt;uid&lt;/code&gt; and not as an alternative to it. |

