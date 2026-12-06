---
type: reference
title: "OCSF objects / additional_restriction"
---

# OCSF objects / additional&#95;restriction

[Catalogue](../index.md)

Additional Restriction

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| policy | object&#95;t | [ecspect.target.reported&#95;association&#95;access&#95;analysis&#95;result.additional&#95;restrictions.policy — ligne 73144](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73144.md), [event.ecspect.access&#95;restriction.analysis&#95;ref — ligne 6606](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6606.md), [event.ecspect.access&#95;restriction.policy&#95;ref — ligne 6608](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6608.md) | Chemins vérifiés ; sens à qualifier | Detailed information about the policy document that defines this restriction, including policy metadata, type, scope, and the specific rules or conditions that implement the access control. |
| status | string&#95;t | [ecspect.target.reported&#95;association&#95;access&#95;analysis&#95;result.additional&#95;restrictions.status — ligne 73143](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73143.md), [event.ecspect.access&#95;restriction.status&#95;label — ligne 6610](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6610.md) | Chemins vérifiés ; sens à qualifier | The current status of the policy restriction, normalized to the caption of the &lt;code&gt;status&#95;id&lt;/code&gt; enum value. |
| status&#95;id | integer&#95;t | [ecspect.target.reported&#95;association&#95;access&#95;analysis&#95;result.additional&#95;restrictions.status&#95;id — ligne 73142](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73142.md), [event.ecspect.access&#95;restriction.status — ligne 6609](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6609.md), [event.ecspect.access&#95;restriction.unmapped&#95;status&#95;code — ligne 6611](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6611.md) | Chemins vérifiés ; sens à qualifier | The normalized status identifier indicating the applicability of this policy restriction. |

