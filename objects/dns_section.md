---
type: reference
title: "OCSF objects / dns_section"
---

# OCSF objects / dns&#95;section

[Catalogue](../index.md)

DNS Section

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| records | object&#95;t | [ecspect.target.dns&#95;supplementary&#95;record — ligne 17986](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17986.md), [ecspect.target.dns&#95;supplementary&#95;record — ligne 18001](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18001.md), [event.ecspect.dns.query&#95;additional&#95;ref — ligne 17987](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17987.md), [event.ecspect.dns.response&#95;additional&#95;ref — ligne 18002](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18002.md) | Chemins vérifiés ; sens à qualifier | The resource records contained in this DNS section. |
| tsig | object&#95;t | [ecspect.target.dns&#95;section.tsig&#95;ref — ligne 17995](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17995.md), [ecspect.target.dns&#95;section.tsig&#95;ref — ligne 18010](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18010.md), [ecspect.target.dns&#95;tsig — ligne 17994](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/17994.md), [ecspect.target.dns&#95;tsig — ligne 18009](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/18009.md) | Chemins vérifiés ; sens à qualifier | The TSIG &#40;Transaction Signature&#41; record present in this DNS section, used to authenticate the entire DNS message. Per RFC 2845, at most one TSIG record is permitted per DNS message. |

