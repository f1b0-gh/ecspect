---
type: reference
title: "OCSF objects / firewall_rule_evaluation"
---

# OCSF objects / firewall&#95;rule&#95;evaluation

[Catalogue](../index.md)

Security Control Rule Evaluation

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| action | string&#95;t |  | À établir | The normalized caption of &lt;code&gt;action&#95;id&lt;/code&gt;. When &lt;code&gt;action&#95;id&lt;/code&gt; is &lt;code&gt;99&lt;/code&gt; &#40;Other&#41;, this attribute contains the source-specific action. |
| action&#95;id | integer&#95;t |  | À établir | The normalized action reported for this security control rule evaluation. An unknown action may still correspond to a known disposition. Refer to &lt;code&gt;disposition&#95;id&lt;/code&gt; for the outcome of this evaluation. |
| category | string&#95;t |  | À établir | The rule category. |
| condition | string&#95;t |  | À établir | The rule trigger condition for the rule. For example: SQL&#95;INJECTION. |
| desc | string&#95;t |  | À établir | The description of the security control rule. |
| disposition | string&#95;t |  | À établir | The normalized caption of &lt;code&gt;disposition&#95;id&lt;/code&gt;. When &lt;code&gt;disposition&#95;id&lt;/code&gt; is &lt;code&gt;99&lt;/code&gt; &#40;Other&#41;, this attribute contains the source-specific disposition. |
| disposition&#95;id | integer&#95;t |  | À établir | The normalized outcome reported for this security control rule evaluation. This disposition does not imply the event-level disposition. |
| duration | long&#95;t |  | À établir | The rule response time duration, usually used for challenge completion time. |
| match&#95;details | string&#95;t |  | À établir | The data in a request that rule matched. For example: '&#91;&quot;10&quot;,&quot;and&quot;,&quot;1&quot;&#93;'. |
| match&#95;location | string&#95;t |  | À établir | The location of the matched data in the source which resulted in the triggered firewall rule. For example: HEADER. |
| name | string&#95;t |  | À établir | The name of the security control rule. |
| rate&#95;limit | integer&#95;t |  | À établir | The rate limit for a rate-based rule. |
| sensitivity | string&#95;t |  | À établir | The sensitivity of the firewall rule in the matched event. For example: HIGH. |
| type | string&#95;t |  | À établir | The rule type. |
| uid | string&#95;t |  | À établir | The unique identifier of the security control rule. |
| uid&#95;numeric | long&#95;t |  | À établir | The &lt;code&gt;uid&lt;/code&gt; attribute in numeric form where applicable.&lt;br&gt;&lt;strong&gt;Note:&lt;/strong&gt; Producers may populate &lt;code&gt;uid&#95;numeric&lt;/code&gt; only in addition to &lt;code&gt;uid&lt;/code&gt; and not as an alternative to it. |
| version | string&#95;t |  | À établir | The rule version. For example: &lt;code&gt;1.1&lt;/code&gt;. |

