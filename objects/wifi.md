---
type: reference
title: "OCSF objects / wifi"
---

# OCSF objects / wifi

[Catalogue](../index.md)

Wireless Network

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| access&#95;point&#95;status | string&#95;t |  | À établir | The access point classification, normalized to the caption of the &lt;code&gt;access&#95;point&#95;status&#95;id&lt;/code&gt; value. In the case of 'Other', it is defined by the event source. |
| access&#95;point&#95;status&#95;id | integer&#95;t |  | À établir | The classification assigned to an observed access point by a wireless intrusion detection or prevention system. |
| band | string&#95;t |  | À établir | The radio frequency band that the wireless link operates in, normalized to the caption of the &lt;code&gt;band&#95;id&lt;/code&gt; value. In the case of &lt;code&gt;Other&lt;/code&gt;, it is defined by the event source. |
| band&#95;id | integer&#95;t |  | À établir | The radio frequency band that the wireless link operates in. |
| bssid | mac&#95;t |  | À établir | The Basic Service Set Identifier, the address of the access point radio that serves a wireless network. |
| channel&#95;number | integer&#95;t |  | À établir | The channel number that the wireless link operates on. |
| cipher | string&#95;t |  | À établir | The negotiated encryption cipher. For example: &lt;code&gt;AES-CCMP&lt;/code&gt;, &lt;code&gt;GCMP-256&lt;/code&gt; or &lt;code&gt;TKIP&lt;/code&gt;. |
| data&#95;rate | float&#95;t |  | À établir | The negotiated physical layer data rate, in megabits per second. For example: &lt;code&gt;5.5&lt;/code&gt; or &lt;code&gt;866.7&lt;/code&gt;. |
| is&#95;access&#95;point&#95;on&#95;wired&#95;network | boolean&#95;t |  | À établir | Indicates that the observed access point was also detected on the monitored wired network, for example by a wireless intrusion detection or prevention system. It applies to an observed access point, not to a client, and distinguishes an access point attached to the monitored infrastructure from a neighboring one. |
| noise&#95;floor | integer&#95;t |  | À établir | The measured background noise power, in decibel-milliwatts. |
| rssi | integer&#95;t |  | À établir | The Received Signal Strength Indicator reported for the wireless link, on the reporting vendor's own scale, which may be a relative index or a power level. For the received power in decibel-milliwatts, see &lt;code&gt;signal&#95;strength&lt;/code&gt;. |
| security&#95;protocol | string&#95;t |  | À établir | The Wi-Fi security protocol, normalized to the caption of the &lt;code&gt;security&#95;protocol&#95;id&lt;/code&gt; value. In the case of &lt;code&gt;Other&lt;/code&gt;, it is defined by the event source. |
| security&#95;protocol&#95;id | integer&#95;t |  | À établir | The authentication and key management suite that protects the wireless link. |
| signal&#95;noise&#95;ratio | integer&#95;t |  | À établir | The power of the received radio signal relative to the noise floor, in decibels &#40;dB&#41;. |
| signal&#95;strength | integer&#95;t |  | À établir | The measured power of the received radio signal, in decibel-milliwatts. |
| ssid | string&#95;t |  | À établir | The Service Set Identifier, the advertised name of a wireless network. |
| standard | string&#95;t |  | À établir | The IEEE 802.11 amendment that the link operates under. For example: &lt;code&gt;802.11ax&lt;/code&gt; or &lt;code&gt;802.11ac&lt;/code&gt;. |

