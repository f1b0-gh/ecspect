---
type: reference
title: "OCSF objects / baseline"
---

# OCSF objects / baseline

[Catalogue](../index.md)

Baseline

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| observation&#95;parameter | string&#95;t | [event.ecspect.anomaly&#95;analysis.baselines.parameter&#95;label — ligne 39519](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39519.md) | Chemins vérifiés ; sens à qualifier | The specific parameter or property being monitored. Examples include: CPU usage percentage, API response time in milliseconds, HTTP error rate, memory utilization, network latency, transaction volume, etc. |
| observation&#95;type | string&#95;t | [event.ecspect.anomaly&#95;analysis.baselines.analysis&#95;method — ligne 39520](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39520.md) | Chemins vérifiés ; sens à qualifier | The type of analysis being performed to establish baseline behavior. Common types include: Frequency Analysis, Time Pattern Analysis, Volume Analysis, Sequence Analysis, Distribution Analysis, etc. |
| observations | object&#95;t | [event.ecspect.anomaly&#95;analysis.baselines.observations — ligne 39522](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39522.md) | Chemins vérifiés ; sens à qualifier | Collection of actual measured values, data points and observations recorded for this baseline. |
| observed&#95;pattern | string&#95;t | [event.ecspect.anomaly&#95;analysis.baselines.pattern&#95;label — ligne 39521](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39521.md) | Chemins vérifiés ; sens à qualifier | The specific pattern identified within the observation type. For Frequency Analysis, this could be 'FREQUENT', 'INFREQUENT', 'RARE', or 'UNSEEN'. For Time Pattern Analysis, this could be 'BUSINESS&#95;HOURS', 'OFF&#95;HOURS', or 'UNUSUAL&#95;TIME'. For Volume Analysis, this could be 'NORMAL&#95;VOLUME', 'HIGH&#95;VOLUME', or 'SURGE'. The pattern values are specific to each observation type and indicate the baseline behavior. |

