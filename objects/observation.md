---
type: reference
title: "OCSF objects / observation"
---

# OCSF objects / observation

[Catalogue](../index.md)

Observation

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| count | integer&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.observations.observation&#95;count — ligne 12247](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/12247.md), [event.ecspect.anomaly&#95;analysis.anomalies.observations.observation&#95;count — ligne 39493](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39493.md), [event.ecspect.anomaly&#95;analysis.anomalies.observations.observation&#95;count&#95;decimal — ligne 39494](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39494.md), [event.ecspect.anomaly&#95;analysis.baselines.observations.observation&#95;count — ligne 12248](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/12248.md), [event.ecspect.anomaly&#95;analysis.baselines.observations.observation&#95;count — ligne 39524](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39524.md), [event.ecspect.anomaly&#95;analysis.baselines.observations.observation&#95;count&#95;decimal — ligne 39525](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39525.md) | Chemins vérifiés ; sens à qualifier | Integer representing the total number of times this specific value/event was observed across all occurrences. Helps establish prevalence and patterns. |
| timespan | object&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.observations.timespan — ligne 39495](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39495.md), [event.ecspect.anomaly&#95;analysis.baselines.observations.timespan — ligne 39526](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39526.md) | Chemins vérifiés ; sens à qualifier | The time window when the value or event was first observed. It is used to analyze activity patterns, detect trends, or correlate events within a specific timeframe. |
| value | string&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies.observations.observed&#95;value — ligne 39492](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39492.md), [event.ecspect.anomaly&#95;analysis.baselines.observations.observed&#95;value — ligne 39523](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39523.md) | Chemins vérifiés ; sens à qualifier | The specific value, event, indicator or data point that was observed and recorded. This is the core piece of information being tracked. |

