---
type: reference
title: "OCSF objects / clipboard_item"
---

# OCSF objects / clipboard&#95;item

[Catalogue](../index.md)

Clipboard Item

**Équivalence sémantique non certifiée.**

| Attribut OCSF | Type | Champ ECSpect | État | Description |
| --- | --- | --- | --- | --- |
| binary&#95;data | bytestring&#95;t | [ecspect.target.clipboard&#95;item.binary&#95;data — ligne 39670](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39670.md), [ecspect.target.clipboard&#95;item.binary&#95;data — ligne 4817](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4817.md), [ecspect.target.reported&#95;association&#95;clipboard.contents.binary&#95;data — ligne 73033](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73033.md) | Chemins vérifiés ; sens à qualifier | The item's data in binary form, used when the clipboard content cannot be represented as text or when preserving the exact binary representation is required. |
| clipboard&#95;native&#95;type | string&#95;t | [ecspect.target.clipboard&#95;item.native&#95;type — ligne 39668](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39668.md), [ecspect.target.clipboard&#95;item.native&#95;type — ligne 4815](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4815.md), [ecspect.target.reported&#95;association&#95;clipboard.contents.clipboard&#95;native&#95;type — ligne 73034](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73034.md) | Chemins vérifiés ; sens à qualifier | The type of the item's data, in an operating specific form. For example: &lt;code&gt;CF&#95;TEXT&lt;/code&gt; or &lt;code&gt;public.utf8-plain-text&lt;/code&gt;. |
| mime&#95;type | string&#95;t | [ecspect.target.clipboard&#95;item.mime&#95;type — ligne 39667](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39667.md), [ecspect.target.clipboard&#95;item.mime&#95;type — ligne 4814](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4814.md), [ecspect.target.reported&#95;association&#95;clipboard.contents.mime&#95;type — ligne 73035](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73035.md) | Chemins vérifiés ; sens à qualifier | The Multipurpose Internet Mail Extensions &#40;MIME&#41; type of the item's data. For example: &lt;code&gt;text/plain&lt;/code&gt;. |
| string&#95;data | string&#95;t | [ecspect.target.clipboard&#95;item.string&#95;data — ligne 39669](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/39669.md), [ecspect.target.clipboard&#95;item.string&#95;data — ligne 4816](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/4816.md), [ecspect.target.reported&#95;association&#95;clipboard.contents.string&#95;data — ligne 73036](../correspondences/c5d4679e74511ef7df39120eedcaca628422e963cff9d3f93b1865e4184d93f8/rows/73036.md) | Chemins vérifiés ; sens à qualifier | The item's data if it can be represented as a UTF-8 string. |

