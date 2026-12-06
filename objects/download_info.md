---
type: reference
title: "OCSF objects / download_info"
---

# OCSF objects / download&#95;info

[Catalogue](../index.md)

Download Info

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| referrer | string&#95;t | [ecspect.target.reported&#95;owner&#95;file.download&#95;info.referrer — ligne 69956](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/69956.md), [file.origin&#95;referrer&#95;url — ligne 6098](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6098.md), [file.origin&#95;referrer&#95;url — ligne 6103](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6103.md), [threat.enrichments.indicator.file.origin&#95;referrer&#95;url — ligne 1262](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1262.md), [threat.indicator.file.origin&#95;referrer&#95;url — ligne 6105](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6105.md) | Chemins vérifiés ; sens à qualifier | The URL that referred to &lt;code&gt;src&#95;url&lt;/code&gt;. This is typically the URL of a web page containing a download link. |
| src&#95;endpoint | object&#95;t | [ecspect.target.endpoint&#95;observation.native&#95;ref — ligne 31360](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/31360.md), [ecspect.target.reported&#95;owner&#95;file.download&#95;info.src&#95;endpoint — ligne 69959](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/69959.md), [file.ecspect.download.source&#95;endpoint&#95;ref — ligne 31359](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/31359.md) | Chemins vérifiés ; sens à qualifier | Information about the network endpoint from which the file was downloaded. |
| src&#95;url | url&#95;t | [ecspect.target.reported&#95;owner&#95;file.download&#95;info.src&#95;url — ligne 69957](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/69957.md), [file.origin&#95;url — ligne 6097](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6097.md), [file.origin&#95;url — ligne 6102](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6102.md), [threat.enrichments.indicator.file.origin&#95;url — ligne 1261](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/1261.md), [threat.indicator.file.origin&#95;url — ligne 6104](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/6104.md) | Chemins vérifiés ; sens à qualifier | The URL from which the file was downloaded. |
| type | string&#95;t | [ecspect.target.reported&#95;owner&#95;file.download&#95;info.type — ligne 69958](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/69958.md) | Chemins vérifiés ; sens à qualifier | The download type, normalized to the caption of the &lt;code&gt;type&#95;id&lt;/code&gt; value. In the case of 'Other', it is defined by the event source. |
| type&#95;id | integer&#95;t | [ecspect.target.reported&#95;owner&#95;file.download&#95;info.type&#95;id — ligne 69955](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/69955.md) | Chemins vérifiés ; sens à qualifier | The download type ID. The values correspond to the five permitted values of the &lt;code&gt;ZoneId&lt;/code&gt; property in the Mark of the Web metadata of a downloaded file on Windows. Note however that each numeric value is 1 greater than its &lt;code&gt;ZoneId&lt;/code&gt; equivalent. |

