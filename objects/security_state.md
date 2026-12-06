---
type: reference
title: "OCSF objects / security_state"
---

# OCSF objects / security&#95;state

[Catalogue](../index.md)

Security State

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| state | string&#95;t | [ecspect.target.reported&#95;observation&#95;prev&#95;security&#95;states.state — ligne 67331](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67331.md), [ecspect.target.reported&#95;observation&#95;security&#95;states.state — ligne 67335](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67335.md), [ecspect.target.security&#95;condition&#95;observation.label — ligne 10134](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/10134.md) | Chemins vérifiés ; sens à qualifier | The security state, normalized to the caption of the state&#95;id value. In the case of 'Other', it is defined by the source. |
| state&#95;id | integer&#95;t | [ecspect.target.reported&#95;observation&#95;prev&#95;security&#95;states.state&#95;id — ligne 67330](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67330.md), [ecspect.target.reported&#95;observation&#95;security&#95;states.state&#95;id — ligne 67334](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67334.md), [ecspect.target.security&#95;state.current — ligne 4945](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4945.md), [ecspect.target.security&#95;state.current — ligne 4949](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4949.md), [ecspect.target.security&#95;state.previous — ligne 4946](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4946.md), [ecspect.target.security&#95;state.previous — ligne 4950](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4950.md) | Chemins vérifiés ; sens à qualifier | The security state of the managed entity. |

