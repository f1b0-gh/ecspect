---
type: reference
title: "OCSF objects / dns_soa"
---

# OCSF objects / dns&#95;soa

[Catalogue](../index.md)

DNS SOA Record

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| expire&#95;interval | object&#95;t |  | À établir | The DNS SOA EXPIRE field: the time interval after which a secondary name server that has been unable to refresh the zone stops answering authoritatively for it. Populate &lt;code&gt;duration&#95;secs&lt;/code&gt;, as the wire value is always a count of seconds. |
| minimum&#95;ttl | object&#95;t |  | À établir | The DNS SOA MINIMUM field: the time interval that defines the TTL for negative caching of records from this zone. Populate &lt;code&gt;duration&#95;secs&lt;/code&gt;, as the wire value is always a count of seconds. |
| primary&#95;server | string&#95;t |  | À établir | The DNS SOA MNAME field: the fully qualified domain name of the primary name server that is the original source of data for the zone. For example: &lt;code&gt;ns1.example.com&lt;/code&gt;. |
| refresh&#95;interval | object&#95;t |  | À établir | The DNS SOA REFRESH field: the time interval before a secondary name server should query the primary to check for zone updates. Populate &lt;code&gt;duration&#95;secs&lt;/code&gt;, as the wire value is always a count of seconds. |
| responsible&#95;party | string&#95;t |  | À établir | The DNS SOA RNAME field: the email address of the party responsible for the zone, encoded as a domain name &#40;the first label is the local part of the address&#41;. For example: &lt;code&gt;hostmaster.example.com&lt;/code&gt; represents &lt;code&gt;hostmaster@example.com&lt;/code&gt;. |
| retry&#95;interval | object&#95;t |  | À établir | The DNS SOA RETRY field: the time interval before a secondary name server should retry a failed zone refresh. Populate &lt;code&gt;duration&#95;secs&lt;/code&gt;, as the wire value is always a count of seconds. |
| sequence&#95;number | long&#95;t |  | À établir | The DNS SOA SERIAL field: the unsigned 32-bit version number of the zone, incremented when the zone contents change. Secondary name servers compare this value to decide whether a zone transfer is needed. |

