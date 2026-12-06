---
type: reference
title: "OCSF objects / tsig"
---

# OCSF objects / tsig

[Catalogue](../index.md)

TSIG

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| algorithm | string&#95;t | [ecspect.target.dns&#95;tsig.algorithm — ligne 17996](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17996.md), [ecspect.target.dns&#95;tsig.algorithm — ligne 18011](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18011.md) | Chemins vérifiés ; sens à qualifier | The HMAC algorithm used to compute the MAC. For example: &lt;code&gt;hmac-sha256&lt;/code&gt;. |
| error | string&#95;t | [ecspect.target.dns&#95;tsig.error&#95;label — ligne 18000](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18000.md), [ecspect.target.dns&#95;tsig.error&#95;label — ligne 18015](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18015.md) | Chemins vérifiés ; sens à qualifier | The TSIG error, normalized to the caption of the &lt;code&gt;error&#95;id&lt;/code&gt; value. In the case of 'Other', it is defined by the event source. |
| error&#95;id | integer&#95;t | [ecspect.target.dns&#95;tsig.error — ligne 17998](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17998.md), [ecspect.target.dns&#95;tsig.error — ligne 18013](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18013.md), [ecspect.target.dns&#95;tsig.unmapped&#95;error&#95;code — ligne 17999](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17999.md), [ecspect.target.dns&#95;tsig.unmapped&#95;error&#95;code — ligne 18014](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18014.md) | Chemins vérifiés ; sens à qualifier | The normalized TSIG-specific error code as defined in RFC 2845 and RFC 6895. This is independent of the DNS message header RCODE. |
| key&#95;name | string&#95;t | [ecspect.target.dns&#95;tsig.key&#95;name — ligne 17997](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17997.md), [ecspect.target.dns&#95;tsig.key&#95;name — ligne 18012](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18012.md) | Chemins vérifiés ; sens à qualifier | The name of the shared secret key used to sign the DNS message. For example: &lt;code&gt;my-tsig-key.example.com.&lt;/code&gt; |

