# Controlled schema browser comparison

Chromium 156.0.8078.47 completed 1,300 fresh-context visits on one private lab host. This includes 600 optimized ECSpect, 520 historical ECSpect and 180 public OCSF Schema Browser visits. Timing values are in milliseconds. p75 uses the nearest observed rank at or above 75%.

On mobile at the root deployment, the first painted result across 74,816 mapping rows improved from 4,007 to 1,712 ms on OCSF 1.9 and from 3,986 to 1,687 ms on 1.10. Across all optimized pages and both deployment bases, the highest route p75 was 264 ms for LCP, 0.0272 for CLS, 72 ms for interaction latency, 1,712 ms for first search and 170.4 ms for repeat search.

The cold task of finding Authentication severity code 4 took 1,321 ms on ECSpect and 7,735 ms on the public schema browser on mobile for OCSF 1.9. Once the class page was ready, the official browser displayed the same answer sooner, in 341 ms against 607 ms. The official class expands its enum in place. ECSpect opens a direct, versioned field definition. The hosting paths below affect the cold-navigation difference.

Both ECSpect variants serve the same complete native 12276e4c export, with site commit 60195fe as the baseline. Both deployment prefixes have their own samples. The official site has one public deployment per release, reused as the reference for each ECSpect base. Public production uses HTTPS and real Internet egress. Private static artifacts use loopback HTTP and send HTML bytes as stored, without HTML transfer compression. The search client can fetch its precompressed index on demand. Each matched pair uses the same browser, viewport, nominal network limits and CPU. [Official schema browser](https://schema.ocsf.io).

Desktop uses 1× CPU, 10 Mbit/s symmetric bandwidth and 40 ms latency. Mobile uses Chromium Android device emulation, 4× CPU slowdown, a 390 × 844 viewport, 1.6 Mbit/s down, 0.75 Mbit/s up and 150 ms latency. New contexts block service workers and disable browser caches. Server/CDN caches, TLS and connection paths can differ. These are lab samples. Field Core Web Vitals require real-user data.

## Authentication severity lookup

Start on Authentication, find the severity_id owner row and display the enum value “4 High, Action is required immediately.” The official schema expands the enum in the class table. ECSpect follows a versioned static owner-definition link. The historical ECSpect site had no equivalent enum or link. Filter and owner row must be available before interaction. Time to answer from the first interaction and from cold navigation are retained separately. The percentiles below use ten cold visits per cell.

| OCSF | Device | ECSpect base | Optimized interaction-to-answer | Official interaction-to-answer | Optimized minus official | Optimized cold-to-answer | Official cold-to-answer |
|---|---|---|---:|---:|---:|---:|---:|
| 1.9.0 | desktop | / | 291.34 | 170.58 | 120.76 | 469.17 | 3,484.41 |
| 1.9.0 | desktop | /ecspect/ | 288.76 | 170.58 | 118.18 | 462.55 | 3,484.41 |
| 1.9.0 | mobile | / | 606.59 | 341.46 | 265.13 | 1,320.9 | 7,734.72 |
| 1.9.0 | mobile | /ecspect/ | 631.19 | 341.46 | 289.73 | 1,327.11 | 7,734.72 |
| 1.10.0 | desktop | / | 292.32 | 170.7 | 121.63 | 462.92 | 3,621.17 |
| 1.10.0 | desktop | /ecspect/ | 291.91 | 170.7 | 121.21 | 457.97 | 3,621.17 |
| 1.10.0 | mobile | / | 631.87 | 538.23 | 93.65 | 1,341.14 | 7,834.5 |
| 1.10.0 | mobile | /ecspect/ | 631.29 | 538.23 | 93.06 | 1,354.64 | 7,834.5 |

## Page rendering

For each value triplet the order is historical ECSpect, optimized ECSpect and the official versioned browser. Each cell shows route p75. DOM is the first-render element count, and transfer uses Chromium encoded-byte reporting. Official and ECSpect home pages serve different entry content. Class and object rows refer to the same named OCSF owner. The dictionary is an attribute directory. The official in-page search covers the displayed dictionary table. The ECSpect directory filters attribute names. The same Authentication severity answer is checked separately above. ECSpect’s mapping inventory describes relationships and has its own search table.

| OCSF | Device | Root page | Requests | Transferred bytes | DOM elements | TTFB | LCP | LCP minus TTFB | CLS | INP upper |
|---|---|---|---|---|---|---|---|---|---|---|
| 1.9.0 | desktop | home | 1 / 2 / 24 | 23,081 / 23,798 / 985,416 | 599 / 600 / 497 | 4.2 / 4.4 / 596.3 | 88 / 88 / 1,900 | 84.4 / 85.2 / 1,337.4 | 0.0000 / 0.0000 / 0.0014 | 16 / 16 / 16 |
| 1.9.0 | desktop | authentication | 1 / 2 / 26 | 59,232 / 68,979 / 1,111,860 | 687 / 768 / 1,323 | 3 / 2.6 / 1,555.7 | 84 / 92 / 3,012 | 80.8 / 89.4 / 1,441.1 | 0.0268 / 0.0215 / 0.0294 | 16 / 16 / 16 |
| 1.9.0 | desktop | occurrence_details | 1 / 2 / 26 | 1,133,484 / 10,387 / 1,101,262 | 4,689 / 115 / 319 | 3.1 / 3.2 / 1,372.2 | 84 / 84 / 2,660 | 81.2 / 81.4 / 1,310 | 0.0001 / 0.0000 / 0.0094 | 16 / 16 / 16 |
| 1.9.0 | desktop | observable_object | 1 / 2 / 25 | 37,453 / 29,229 / 1,021,703 | 248 / 203 / 1,114 | 3 / 2.7 / 1,357.2 | 84 / 84 / 2,668 | 81.5 / 81.6 / 1,333.5 | 0.0557 / 0.0003 / 0.0076 | 16 / 16 / 16 |
| 1.9.0 | desktop | dictionary | — / 2 / 25 | — / 90,698 / 1,188,619 | — / 2,163 / 21,882 | — / 3.1 / 2,002.8 | — / 80 / 3,452 | — / 77.6 / 1,432.6 | — / 0.0000 / 0.0057 | — / 48 / 2,320 |
| 1.9.0 | mobile | home | 1 / 2 / 24 | 23,081 / 23,798 / 985,616 | 599 / 600 / 497 | 3.8 / 3.9 / 565.9 | 244 / 260 / 3,732 | 240.2 / 257.3 / 3,170.3 | 0.0000 / 0.0000 / 0.0000 | 24 / 24 / 32 |
| 1.9.0 | mobile | authentication | 1 / 2 / 26 | 59,232 / 68,979 / 1,112,172 | 687 / 768 / 1,323 | 3.8 / 3 / 1,502.6 | 232 / 228 / 4,784 | 229.6 / 224.3 / 3,282.8 | 0.0000 / 0.0000 / 0.0100 | 24 / 24 / 32 |
| 1.9.0 | mobile | occurrence_details | 1 / 2 / 26 | 1,133,484 / 10,387 / 1,101,574 | 4,689 / 115 / 319 | 3.2 / 2.5 / 1,309.3 | 232 / 236 / 4,532 | 228.8 / 233.5 / 3,216 | 0.0000 / 0.0000 / 0.0196 | 40 / 24 / 32 |
| 1.9.0 | mobile | observable_object | 1 / 2 / 25 | 37,453 / 29,229 / 1,021,811 | 248 / 203 / 1,114 | 4 / 3.5 / 1,330.9 | 228 / 236 / 4,572 | 224.4 / 232.5 / 3,256.5 | 0.0000 / 0.0000 / 0.0187 | 24 / 24 / 32 |
| 1.9.0 | mobile | dictionary | — / 2 / 25 | — / 90,698 / 1,173,085 | — / 2,163 / 21,882 | — / 4.4 / 2,263.2 | — / 260 / 6,308 | — / 257.6 / 4,087.7 | — / 0.0000 / 0.0082 | — / 72 / 3,384 |
| 1.10.0 | desktop | home | 1 / 2 / 24 | 23,575 / 24,293 / 985,553 | 615 / 616 / 504 | 4 / 3.5 / 547.1 | 88 / 92 / 1,900 | 85.3 / 85.6 / 1,397 | 0.0000 / 0.0000 / 0.0014 | 16 / 16 / 16 |
| 1.10.0 | desktop | authentication | 1 / 2 / 26 | 62,014 / 72,334 / 1,111,958 | 711 / 796 / 1,330 | 2.8 / 3.2 / 1,520.6 | 84 / 88 / 2,948 | 81.5 / 85.7 / 1,427.4 | 0.0156 / 0.0241 / 0.0297 | 16 / 16 / 24 |
| 1.10.0 | desktop | occurrence_details | 1 / 2 / 26 | 1,133,485 / 10,398 / 1,101,336 | 4,689 / 115 / 323 | 3 / 2.8 / 1,382.3 | 84 / 84 / 2,676 | 81.5 / 81.5 / 1,341.3 | 0.0001 / 0.0000 / 0.0029 | 16 / 16 / 16 |
| 1.10.0 | desktop | observable_object | 1 / 2 / 25 | 37,454 / 29,238 / 1,021,786 | 248 / 203 / 1,122 | 4.3 / 3 / 1,510.3 | 84 / 88 / 2,944 | 81.6 / 85.4 / 1,410 | 0.0557 / 0.0003 / 0.0076 | 16 / 16 / 16 |
| 1.10.0 | desktop | dictionary | — / 2 / 25 | — / 99,657 / 1,210,184 | — / 2,345 / 24,210 | — / 2.7 / 2,026.1 | — / 76 / 3,428 | — / 73.8 / 1,403.7 | — / 0.0000 / 0.0057 | — / 48 / 2,592 |
| 1.10.0 | mobile | home | 1 / 2 / 24 | 23,575 / 24,293 / 985,753 | 615 / 616 / 504 | 5.7 / 4.2 / 563.7 | 244 / 264 / 3,772 | 239.9 / 260.5 / 3,228.2 | 0.0000 / 0.0000 / 0.0000 | 24 / 24 / 32 |
| 1.10.0 | mobile | authentication | 1 / 2 / 26 | 62,014 / 72,334 / 1,112,270 | 711 / 796 / 1,330 | 3 / 3.3 / 1,590.2 | 232 / 236 / 4,816 | 226.3 / 233.6 / 3,262.8 | 0.0000 / 0.0000 / 0.1698 | 24 / 24 / 32 |
| 1.10.0 | mobile | occurrence_details | 1 / 2 / 26 | 1,133,485 / 10,398 / 1,101,648 | 4,689 / 115 / 323 | 3.6 / 4.5 / 1,545.6 | 228 / 232 / 4,648 | 224 / 228.7 / 3,156.2 | 0.0000 / 0.0000 / 0.0196 | 56 / 24 / 32 |
| 1.10.0 | mobile | observable_object | 1 / 2 / 25 | 37,454 / 29,238 / 1,021,894 | 248 / 203 / 1,122 | 2.8 / 3.2 / 1,559.9 | 228 / 232 / 4,676 | 225.4 / 229.7 / 3,120.4 | 0.0000 / 0.0000 / 0.0187 | 24 / 24 / 32 |
| 1.10.0 | mobile | dictionary | — / 2 / 25 | — / 99,657 / 1,194,650 | — / 2,345 / 24,210 | — / 3.5 / 2,124.2 | — / 232 / 6,176 | — / 228 / 4,032.1 | — / 0.0000 / 0.0082 | — / 72 / 4,800 |

## Search on the full inventory

Typing starts after the retained landing page renders. The first search includes on-demand index transfer, decode, filter and painted results. Subsequent queries use the same context and decoded index. These are genuine keyboard events on both profiles. Mobile also uses trusted touch. Each inventory runs ten visits per viewport/base. A time below the Chromium Event Timing floor of 16 ms is reported as an upper bound only when trusted inputs were observed.

| OCSF | Device | Base | First result, old | First result, optimized | Repeat result, old | Repeat result, optimized |
|---|---|---|---:|---:|---:|---:|
| 1.9.0 | desktop | / | 770.7 | 391.8 | 60.4 | 67.1 |
| 1.9.0 | desktop | /ecspect/ | 782.6 | 383 | 69.4 | 57.2 |
| 1.9.0 | mobile | / | 4,006.8 | 1,712 | 138.8 | 92.8 |
| 1.9.0 | mobile | /ecspect/ | 3,930.4 | 1,690 | 138.6 | 94.9 |
| 1.10.0 | desktop | / | 780.7 | 380.7 | 66 | 66.4 |
| 1.10.0 | desktop | /ecspect/ | 796.6 | 380.3 | 69.4 | 57.7 |
| 1.10.0 | mobile | / | 3,986.4 | 1,686.9 | 137.8 | 92.6 |
| 1.10.0 | mobile | /ecspect/ | 3,961.7 | 1,696.9 | 136.7 | 96.5 |

All 600 optimized visits checked the initial response set for eager inventory and mapping-report downloads. Each individual document, Event Timing observation, value assertion and resource status is available in the raw receipt. The machine summary also includes the other deployment, search tasks, per-document source/target statistics, budget crossings and signed differences.

## Reproduction

The optimized website uses Git `1f10e8e197623f9d0c48f2257eb25f3382a92677`. The controlled Chromium probe uses `bd05c7af65537faa6375b45f6f4567993952f75e`. The historical website uses `60195fe2ff45f037961a7a8296dd6429fa808dfd`. Both render the native exports from `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f`. Each version’s source, native receipt, audited assets and benchmarked artifact digests are recorded in `portable-measurements.json`, along with the exact public control URLs and sample counts.

The uncompressed visit receipt has SHA-256 `8b49475436e35d181c5bf1e2d5453ea11c35c4e624b2a539022b11d93616c04f`. Its portable gzip has SHA-256 `e5fa08b7b25d7f503d2fd7be172b4416e322c9a473265102d3115b4bad800f23`. The interleaved plan has SHA-256 `c970b0272ff5ef67949dc7d2cfe16b6acac20c1b0f7b265e3d418aa76b66eb6c`.

The full [visit plan](paired-plan.json), [per-route percentiles and native input identities](portable-measurements.json), and [compressed per-visit observations](raw.ndjson.gz) accompany this report.
