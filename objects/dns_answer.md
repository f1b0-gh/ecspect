---
type: reference
title: "OCSF objects / dns_answer"
---

# OCSF objects / dns&#95;answer

[Catalogue](../index.md)

DNS Answer

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| class | string&#95;t | [dns.answers.class — ligne 6408](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6408.md), [ecspect.target.reported&#95;osint.answers.class — ligne 42570](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42570.md) | Chemins vérifiés ; sens à qualifier | The class of DNS data contained in this resource record. See RFC 1035. For example: &lt;code&gt;IN&lt;/code&gt;. |
| flag&#95;ids | integer&#95;t | [dns.header&#95;flags — ligne 6186](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6186.md), [ecspect.target.reported&#95;osint.answers.flag&#95;ids — ligne 42571](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42571.md) | Chemins vérifiés ; sens à qualifier | The list of DNS answer header flag IDs. |
| flags | string&#95;t | [dns.header&#95;flags — ligne 6187](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6187.md), [ecspect.target.reported&#95;osint.answers.flags — ligne 42572](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42572.md) | Chemins vérifiés ; sens à qualifier | The list of DNS answer header flags. |
| hostname | hostname&#95;t | [dns.answers.name — ligne 6404](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6404.md), [ecspect.target.reported&#95;osint.answers.hostname — ligne 42573](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42573.md) | Chemins vérifiés ; sens à qualifier | The owner name of the resource record. For example: &lt;code&gt;www.example.com&lt;/code&gt;. |
| packet&#95;uid | integer&#95;t | [ecspect.target.reported&#95;osint.answers.packet&#95;uid — ligne 42566](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42566.md), [ecspect.target.reported&#95;osint.answers.packet&#95;uid&#95;decimal — ligne 42567](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42567.md) | Chemins vérifiés ; sens à qualifier | The DNS packet identifier assigned by the program that generated the query. The identifier is copied to the response. |
| rdata | string&#95;t | [dns.answers.data — ligne 6402](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6402.md), [ecspect.target.reported&#95;osint.answers.rdata — ligne 42574](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42574.md) | Chemins vérifiés ; sens à qualifier | The data describing the DNS resource. The meaning of this data depends on the type and class of the resource record. |
| ttl | integer&#95;t | [dns.answers.ttl — ligne 6410](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6410.md), [ecspect.target.reported&#95;osint.answers.ttl — ligne 42568](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42568.md), [ecspect.target.reported&#95;osint.answers.ttl&#95;decimal — ligne 42569](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42569.md) | Chemins vérifiés ; sens à qualifier | The time interval that the resource record may be cached. Zero value means that the resource record can only be used for the transaction in progress, and should not be cached. |
| type | string&#95;t | [dns.answers.type — ligne 6406](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6406.md), [ecspect.target.reported&#95;osint.answers.type — ligne 42575](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42575.md) | Chemins vérifiés ; sens à qualifier | The type of data contained in this resource record. See RFC 1035. For example: &lt;code&gt;CNAME&lt;/code&gt;. |

