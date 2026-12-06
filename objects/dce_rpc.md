---
type: reference
title: "OCSF objects / dce_rpc"
---

# OCSF objects / dce&#95;rpc

[Catalogue](../index.md)

DCE/RPC

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| command | string&#95;t | [event.ecspect.dce&#95;rpc.command — ligne 39420](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39420.md), [event.ecspect.dce&#95;rpc.command — ligne 5422](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5422.md) | Chemins vérifiés ; sens à qualifier | The request command &#40;e.g. REQUEST, BIND&#41;. |
| command&#95;response | string&#95;t | [event.ecspect.dce&#95;rpc.command&#95;response — ligne 39421](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39421.md), [event.ecspect.dce&#95;rpc.command&#95;response — ligne 5423](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5423.md) | Chemins vérifiés ; sens à qualifier | The reply to the request command &#40;e.g. RESPONSE, BINDACK or FAULT&#41;. |
| flags | string&#95;t | [event.ecspect.dce&#95;rpc.flags — ligne 39422](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39422.md), [event.ecspect.dce&#95;rpc.flags — ligne 5424](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5424.md) | Chemins vérifiés ; sens à qualifier | The list of interface flags. |
| opnum | integer&#95;t | [event.ecspect.dce&#95;rpc.opnum — ligne 11672](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/11672.md), [event.ecspect.dce&#95;rpc.opnum — ligne 39423](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39423.md), [event.ecspect.dce&#95;rpc.opnum — ligne 5425](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5425.md), [event.ecspect.dce&#95;rpc.opnum&#95;decimal — ligne 39424](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39424.md) | Chemins vérifiés ; sens à qualifier | An operation number used to identify a specific remote procedure call &#40;RPC&#41; method or a method in an interface. |
| rpc&#95;interface | object&#95;t | [event.ecspect.dce&#95;rpc.interface — ligne 39425](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39425.md) | Chemins vérifiés ; sens à qualifier | The RPC Interface object describes the details pertaining to the remote procedure call interface. |

