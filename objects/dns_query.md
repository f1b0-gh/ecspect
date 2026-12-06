---
type: reference
title: "OCSF objects / dns_query"
---

# OCSF objects / dns&#95;query

[Catalogue](../index.md)

DNS Query

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| class | string&#95;t | [dns.question.class — ligne 6179](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6179.md), [ecspect.target.reported&#95;observation&#95;query.class — ligne 67341](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67341.md) | Chemins vérifiés ; sens à qualifier | The class of resource records being queried. See RFC 1035. For example: &lt;code&gt;IN&lt;/code&gt;. |
| hostname | hostname&#95;t | [dns.question.name — ligne 6178](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6178.md), [ecspect.target.reported&#95;observation&#95;query.hostname — ligne 67342](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67342.md) | Chemins vérifiés ; sens à qualifier | The hostname or domain being queried. For example: &lt;code&gt;www.example.com&lt;/code&gt; |
| opcode | string&#95;t | [dns.op&#95;code — ligne 6183](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6183.md), [ecspect.target.reported&#95;observation&#95;query.opcode — ligne 67343](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67343.md) | Chemins vérifiés ; sens à qualifier | The DNS opcode specifies the type of the query message. |
| opcode&#95;id | integer&#95;t | [dns.op&#95;code — ligne 6182](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6182.md), [ecspect.target.reported&#95;observation&#95;query.opcode&#95;id — ligne 67338](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67338.md) | Chemins vérifiés ; sens à qualifier | The DNS opcode ID specifies the normalized query message type as defined in RFC 5395. |
| packet&#95;uid | integer&#95;t | [dns.id — ligne 6181](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6181.md), [ecspect.target.reported&#95;observation&#95;query.packet&#95;uid — ligne 67339](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67339.md), [ecspect.target.reported&#95;observation&#95;query.packet&#95;uid&#95;decimal — ligne 67340](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67340.md) | Chemins vérifiés ; sens à qualifier | The DNS packet identifier assigned by the program that generated the query. The identifier is copied to the response. |
| type | string&#95;t | [dns.question.type — ligne 6180](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6180.md), [ecspect.target.reported&#95;observation&#95;query.type — ligne 67344](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/67344.md) | Chemins vérifiés ; sens à qualifier | The type of resource records being queried. See RFC 1035. For example: A, AAAA, CNAME, MX, and NS. |

