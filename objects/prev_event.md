---
type: reference
title: "OCSF objects / prev_event"
---

# OCSF objects / prev&#95;event

[Catalogue](../index.md)

Previous Event

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| fingerprint | object&#95;t | [event.ecspect.attestations.previous.fingerprint — ligne 985](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/985.md) | Chemins vérifiés ; sens à qualifier | The fingerprint of the previous event, binding this reference to the previous event's content so that altering or substituting the previous event breaks the link. Refer to specific usage. |
| type&#95;uid | long&#95;t | [event.ecspect.attestations.previous.source&#95;type&#95;uid — ligne 995](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/995.md) | Chemins vérifiés ; sens à qualifier | The event type identifier of the previous event, as carried in that event's &lt;code&gt;type&#95;uid&lt;/code&gt;. It directs a consumer to the event class, and therefore the table or store, where the previous event resides. |
| uid | string&#95;t | [event.ecspect.attestations.previous.event&#95;uid — ligne 994](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/994.md) | Chemins vérifiés ; sens à qualifier | The unique identifier of the previous event, as carried in that event's &lt;code&gt;metadata.uid&lt;/code&gt;. |

