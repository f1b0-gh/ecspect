---
type: reference
title: "OCSF objects / anomaly_analysis"
---

# OCSF objects / anomaly&#95;analysis

[Catalogue](../index.md)

Anomaly Analysis

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| analysis&#95;targets | object&#95;t | [event.ecspect.anomaly&#95;analysis.analysis&#95;targets — ligne 39484](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39484.md) | Chemins vérifiés ; sens à qualifier | The analysis targets define the scope of monitored activities, specifying what entities, systems or processes are analyzed for activity patterns. |
| anomalies | object&#95;t | [event.ecspect.anomaly&#95;analysis.anomalies — ligne 39487](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39487.md) | Chemins vérifiés ; sens à qualifier | List of detected activities that significantly deviate from the established baselines. This can include unusual access patterns, unexpected user-agents, abnormal API usage, suspicious traffic spikes, unauthorized access attempts, and other activities that may indicate potential security threats or system issues. |
| baselines | object&#95;t | [event.ecspect.anomaly&#95;analysis.baselines — ligne 39518](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39518.md) | Chemins vérifiés ; sens à qualifier | List of established patterns representing normal activity that serve as reference points for anomaly detection. This includes typical user interaction patterns like common user-agents, expected API access frequencies and patterns, standard resource utilization levels, and regular traffic flows. These baselines help establish what constitutes 'normal' activity in the system. |

