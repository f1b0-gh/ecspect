---
type: reference
title: "OCSF objects / hassh"
---

# OCSF objects / hassh

[Catalogue](../index.md)

HASSH

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| algorithm | string&#95;t | [event.ecspect.hassh&#95;client.offered&#95;algorithms — ligne 39226](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39226.md), [event.ecspect.hassh&#95;client.offered&#95;algorithms — ligne 5439](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5439.md), [event.ecspect.hassh&#95;server.offered&#95;algorithms — ligne 39239](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39239.md), [event.ecspect.hassh&#95;server.offered&#95;algorithms — ligne 5440](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/5440.md) | Chemins vérifiés ; sens à qualifier | The concatenation of key exchange, encryption, authentication and compression algorithms &#40;separated by ';'&#41;. NOTE: This is not the underlying algorithm for the hash implementation. |
| fingerprint | object&#95;t | [event.ecspect.hassh&#95;client.fingerprint.value — ligne 39227](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39227.md), [event.ecspect.hassh&#95;server.fingerprint.value — ligne 39240](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39240.md) | Chemins vérifiés ; sens à qualifier | The hash of the key exchange, encryption, authentication and compression algorithms. |

