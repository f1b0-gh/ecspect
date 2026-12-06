---
type: reference
title: "OCSF objects / email_auth"
---

# OCSF objects / email&#95;auth

[Catalogue](../index.md)

Email Authentication

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| dkim | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dkim — ligne 42682](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42682.md), [email.ecspect.authentication.dkim — ligne 42523](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42523.md) | Chemins vérifiés ; sens à qualifier | The DomainKeys Identified Mail &#40;DKIM&#41; status of the email. |
| dkim&#95;domain | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dkim&#95;domain — ligne 42683](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42683.md), [email.ecspect.authentication.dkim&#95;domain — ligne 42524](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42524.md) | Chemins vérifiés ; sens à qualifier | The DomainKeys Identified Mail &#40;DKIM&#41; signing domain of the email. |
| dkim&#95;signature | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dkim&#95;signature — ligne 42684](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42684.md), [email.ecspect.authentication.dkim&#95;signature — ligne 42525](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42525.md) | Chemins vérifiés ; sens à qualifier | The DomainKeys Identified Mail &#40;DKIM&#41; signature used by the sending/receiving system. |
| dmarc | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dmarc — ligne 42685](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42685.md), [email.ecspect.authentication.dmarc — ligne 42526](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42526.md) | Chemins vérifiés ; sens à qualifier | The Domain-based Message Authentication, Reporting and Conformance &#40;DMARC&#41; status of the email. |
| dmarc&#95;override | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dmarc&#95;override — ligne 42686](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42686.md), [email.ecspect.authentication.dmarc&#95;override — ligne 42527](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42527.md) | Chemins vérifiés ; sens à qualifier | The Domain-based Message Authentication, Reporting and Conformance &#40;DMARC&#41; override action. |
| dmarc&#95;policy | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.dmarc&#95;policy — ligne 42687](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42687.md), [email.ecspect.authentication.dmarc&#95;policy — ligne 42528](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42528.md) | Chemins vérifiés ; sens à qualifier | The Domain-based Message Authentication, Reporting and Conformance &#40;DMARC&#41; policy status. |
| spf | string&#95;t | [ecspect.target.reported&#95;osint.email&#95;auth.spf — ligne 42688](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42688.md), [email.ecspect.authentication.spf — ligne 42529](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/42529.md) | Chemins vérifiés ; sens à qualifier | The Sender Policy Framework &#40;SPF&#41; status of the email. |

