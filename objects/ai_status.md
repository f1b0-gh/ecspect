---
type: reference
title: "OCSF objects / ai_status"
---

# OCSF objects / ai&#95;status

[Catalogue](../index.md)

AI Status

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| permission&#95;result | string&#95;t |  | À établir | The outcome of the agent runtime's permission check for this operation, as reported by the runtime. Normalized to the caption of the &lt;code&gt;permission&#95;result&#95;id&lt;/code&gt; value; when the value is 'Other', this carries the runtime's native label. |
| permission&#95;result&#95;id | integer&#95;t |  | À établir | The normalized outcome of the agent runtime's permission check for this operation, as reported by the runtime. Producers map their runtime's native value into this set; when the value is 'Other', set &lt;code&gt;permission&#95;result&lt;/code&gt; to the runtime's native label. |
| stop&#95;reason | string&#95;t |  | À établir | The reason the model completion ended, as reported by the event source. Normalized to the caption of the &lt;code&gt;stop&#95;reason&#95;id&lt;/code&gt; value &#40;e.g. &lt;code&gt;Token Limit&lt;/code&gt;&#41;; when the value is 'Other', this carries the event source's native label &#40;e.g. &lt;code&gt;recitation&lt;/code&gt;, &lt;code&gt;malformed&#95;function&#95;call&lt;/code&gt;&#41;. |
| stop&#95;reason&#95;id | integer&#95;t |  | À établir | The normalized reason the model completion ended. Producers map their runtime's native value into this set. Populate on completion events; when the value is 'Other', set &lt;code&gt;stop&#95;reason&lt;/code&gt; to the event source's native label. Because completion behavior is bound to the configuration that produced it, a shift in this attribute's distribution is more meaningful when weighed against that configuration: &lt;code&gt;ai&#95;model.version&lt;/code&gt; for direct model invocations, and &lt;code&gt;ai&#95;agent.version&lt;/code&gt;, &lt;code&gt;ai&#95;agent.charter&lt;/code&gt;, and &lt;code&gt;ai&#95;agent.instance&#95;uid&lt;/code&gt; for agent-mediated operations. |

