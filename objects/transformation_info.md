---
type: reference
title: "OCSF objects / transformation_info"
---

# OCSF objects / transformation&#95;info

[Catalogue](../index.md)

Transformation Info

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| lang | string&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.lang — ligne 68811](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68811.md), [event.ecspect.collection&#95;transformation.language — ligne 38208](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38208.md) | Chemins vérifiés ; sens à qualifier | The transformation language used to transform the data. |
| name | string&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.name — ligne 68812](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68812.md), [event.ecspect.collection&#95;transformation.definition&#95;name — ligne 38207](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38207.md) | Chemins vérifiés ; sens à qualifier | The name of the transformation or mapping. |
| product | object&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.product — ligne 68815](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68815.md) | Chemins vérifiés ; sens à qualifier | The product or instance used to make the transformation |
| time | timestamp&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.time — ligne 68809](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68809.md), [event.ecspect.collection&#95;transformation.time&#95;millis — ligne 38209](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38209.md) | Chemins vérifiés ; sens à qualifier | Time of the transformation. |
| time&#95;dt | datetime&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.time&#95;dt — ligne 68810](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68810.md), [event.ecspect.collection&#95;transformation.time&#95;dt — ligne 38210](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38210.md) | Chemins vérifiés ; sens à qualifier | Time of the transformation. |
| uid | string&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.uid — ligne 68813](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68813.md), [event.ecspect.collection&#95;transformation.definition&#95;uid — ligne 38211](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38211.md) | Chemins vérifiés ; sens à qualifier | The unique identifier of the mapping or transformation. |
| uid&#95;numeric | long&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.uid&#95;numeric — ligne 68808](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68808.md), [event.ecspect.collection&#95;transformation.definition&#95;uid&#95;numeric — ligne 38212](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/38212.md) | Chemins vérifiés ; sens à qualifier | The &lt;code&gt;uid&lt;/code&gt; attribute in numeric form where applicable.&lt;br&gt;&lt;strong&gt;Note:&lt;/strong&gt; Producers may populate &lt;code&gt;uid&#95;numeric&lt;/code&gt; only in addition to &lt;code&gt;uid&lt;/code&gt; and not as an alternative to it. |
| url&#95;string | url&#95;t | [ecspect.target.reported&#95;owner&#95;metadata.transformation&#95;info&#95;list.url&#95;string — ligne 68814](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/68814.md) | Chemins vérifiés ; sens à qualifier | The Uniform Resource Locator String where the mapping or transformation exists. |

