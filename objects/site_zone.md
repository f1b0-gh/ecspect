---
type: reference
title: "OCSF objects / site_zone"
---

# OCSF objects / site&#95;zone

[Catalogue](../index.md)

Site Zone

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| is&#95;armed | boolean&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.is&#95;armed — ligne 75228](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75228.md) | Chemins vérifiés ; sens à qualifier | Indicates whether the intrusion detection or alarm system protecting the site zone was armed &#40;active&#41; at the time of the event. &lt;code&gt;false&lt;/code&gt; means it was disarmed. |
| name | string&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.name — ligne 75223](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75223.md) | Chemins vérifiés ; sens à qualifier | The name of the entity. |
| type | string&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.type — ligne 75226](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75226.md) | Chemins vérifiés ; sens à qualifier | The site zone type, normalized to the caption of the &lt;code&gt;type&#95;id&lt;/code&gt; value. In the case of 'Other', it is defined by the event source. |
| type&#95;id | integer&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.type&#95;id — ligne 75227](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75227.md) | Chemins vérifiés ; sens à qualifier | The normalized classification of the site zone by security posture. These are generic tiers by security posture. Regime-specific tiers map onto them rather than extending the list: for example, a controlled, limited, or protected area maps to Restricted, and an exclusion, vital, or material access area maps to Critical. Carry the native tier name in &lt;code&gt;type&lt;/code&gt;. |
| uid | string&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.uid — ligne 75224](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75224.md) | Chemins vérifiés ; sens à qualifier | The unique identifier of the entity. |
| uid&#95;numeric | long&#95;t | [ecspect.target.physical&#95;site.site&#95;zone.uid&#95;numeric — ligne 75225](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/75225.md) | Chemins vérifiés ; sens à qualifier | The &lt;code&gt;uid&lt;/code&gt; attribute in numeric form where applicable.&lt;br&gt;&lt;strong&gt;Note:&lt;/strong&gt; Producers may populate &lt;code&gt;uid&#95;numeric&lt;/code&gt; only in addition to &lt;code&gt;uid&lt;/code&gt; and not as an alternative to it. |

