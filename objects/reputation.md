---
type: reference
title: "OCSF objects / reputation"
---

# OCSF objects / reputation

[Catalogue](../index.md)

Reputation

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| base&#95;score | float&#95;t | [ecspect.target.reported&#95;osint.reputation.base&#95;score&#95;decimal — ligne 43036](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/43036.md), [event.ecspect.enrichment&#95;observation.reputation.base&#95;score — ligne 1129](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1129.md), [event.ecspect.enrichment&#95;observation.reputation.base&#95;score&#95;decimal — ligne 1130](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1130.md), [event.ecspect.enrichment&#95;observation.reputation.base&#95;score&#95;decimal — ligne 3427](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/3427.md), [event.ecspect.observable&#95;observation.reputation.base&#95;score&#95;decimal — ligne 3426](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/3426.md), [threat.indicator.ecspect.reputation.base&#95;score&#95;decimal — ligne 3425](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/3425.md) | Chemins vérifiés ; sens à qualifier | The reputation score as reported by the event source. |
| provider | string&#95;t | [ecspect.target.reported&#95;osint.reputation.provider — ligne 43037](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/43037.md), [event.ecspect.enrichment&#95;observation.reputation.scoring&#95;provider — ligne 1131](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1131.md) | Chemins vérifiés ; sens à qualifier | The provider of the reputation information. |
| score | string&#95;t | [ecspect.target.reported&#95;osint.reputation.score — ligne 43038](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/43038.md), [event.ecspect.enrichment&#95;observation.reputation.rating&#95;label — ligne 1132](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1132.md) | Chemins vérifiés ; sens à qualifier | The reputation score, normalized to the caption of the score&#95;id value. In the case of 'Other', it is defined by the event source. |
| score&#95;id | integer&#95;t | [ecspect.target.reported&#95;osint.reputation.score&#95;id — ligne 43035](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/43035.md), [event.ecspect.enrichment&#95;observation.reputation.rating — ligne 1133](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1133.md), [event.ecspect.enrichment&#95;observation.reputation.unmapped&#95;rating&#95;code — ligne 1134](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1134.md) | Chemins vérifiés ; sens à qualifier | The normalized reputation score identifier. |

