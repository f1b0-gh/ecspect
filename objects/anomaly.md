---
type: reference
title: "OCSF objects / anomaly"
---

# OCSF objects / anomaly

[Catalogue](../index.md)

Anomaly

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| observation&#95;parameter | string&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.parameter&#95;label — ligne 39488](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39488.md) | Chemins vérifiés ; sens à qualifier | The specific parameter, metric or property where the anomaly was observed. Examples include: CPU usage percentage, API response time in milliseconds, HTTP error rate, memory utilization, network latency, transaction volume, etc. This helps identify the exact aspect of the system exhibiting anomalous behavior. |
| observation&#95;type | string&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.analysis&#95;method — ligne 39489](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39489.md) | Chemins vérifiés ; sens à qualifier | The type of analysis methodology used to detect the anomaly. This indicates how the anomaly was identified through different analytical approaches. Common types include: Frequency Analysis, Time Pattern Analysis, Volume Analysis, Sequence Analysis, Distribution Analysis, etc. |
| observations | object&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.observations — ligne 39491](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39491.md) | Chemins vérifiés ; sens à qualifier | Details about the observed anomaly or observations that were flagged as anomalous compared to expected baseline behavior. |
| observed&#95;pattern | string&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.pattern&#95;label — ligne 39490](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39490.md) | Chemins vérifiés ; sens à qualifier | The specific pattern identified within the observation type. For Frequency Analysis, this could be 'FREQUENT', 'INFREQUENT', 'RARE', or 'UNSEEN'. For Time Pattern Analysis, this could be 'BUSINESS&#95;HOURS', 'OFF&#95;HOURS', or 'UNUSUAL&#95;TIME'. For Volume Analysis, this could be 'NORMAL&#95;VOLUME', 'HIGH&#95;VOLUME', or 'SURGE'. The pattern values are specific to each observation type and indicate how the observed behavior relates to the baseline. |

