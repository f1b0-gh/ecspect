# Browser transfer of the largest mapping page

Chromium 156.0.8078.47 opened the largest of 120,336 historical OCSF 1.9 subpath pages, mapping row 28214 for HTTP Activity connection information. The two renderers preserve its source evidence and all links. The original structural comparison is in [the website mapping evidence receipt](../../../ocsf-1.9.0/website-mapping-evidence.json).

The primary benchmark used identity encoding for all private HTML. This separate trial measured both identity and negotiated gzip on the same machine and egress as those 1,300 visits. Each visit used a new browser context, disabled browser cache and trusted input. The private server kept both representations in memory and sent the actual Content-Length and Content-Encoding. The gzip level was 6. Desktop used 10 Mbit/s and 40 ms with 1× CPU. Mobile used a 390 × 844 Android viewport, 150 ms, 1.6 Mbit/s down, 0.75 Mbit/s up and 4× CPU slowdown. The four conditions rotated order between repetitions.

On mobile, plain evidence reduced p75 full load from 1,855 to 993 ms with identity encoding, and from 535 to 343 ms with gzip. Mobile LCP increased from 244 to 260 ms with identity and from 300 to 372 ms with gzip. Desktop LCP decreased from 92 to 88 ms and from 168 to 124 ms respectively. The simpler rendering shortened full load in all four comparisons.

The table shows nearest-rank p75 from ten cold visits per viewport, renderer and encoding. Times are milliseconds. Encoded body and browser transfer are bytes. Chromium’s transferSize accounts for transport overhead. An interaction under the 16 ms reporting floor is shown by its upper bound when a trusted action was observed.

| Device | Renderer | Encoding | Encoded body | Browser transfer | DOM | LCP | DOM ready | Load | INP upper |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| desktop | highlighted | identity | 307,463 | 307,763 | 8,302 | 92 | 331.6 | 333.1 | 16 |
| desktop | plain | identity | 146,234 | 146,534 | 44 | 88 | 183.3 | 183.4 | 24 |
| desktop | highlighted | gzip | 9,125 | 9,425 | 8,302 | 168 | 67.5 | 80.3 | 24 |
| desktop | plain | gzip | 6,969 | 7,269 | 44 | 124 | 57.6 | 58.2 | 24 |
| mobile | highlighted | identity | 307,463 | 307,763 | 8,302 | 244 | 1,853 | 1,855.3 | 32 |
| mobile | plain | identity | 146,234 | 146,534 | 44 | 260 | 992.5 | 993.3 | 24 |
| mobile | highlighted | gzip | 9,125 | 9,425 | 8,302 | 300 | 525.4 | 534.5 | 32 |
| mobile | plain | gzip | 6,969 | 7,269 | 44 | 372 | 342.8 | 343 | 24 |

An additional 20 visits covered 10 public versioned URLs on both profiles. The received HTML Content-Encoding values were gzip. The response sizes and URLs for each observation are listed in [the same-host measurement](same-host.json). Public pages used production HTTPS over external egress, while the private pages used loopback HTTP. The [primary report](../README.md) contains the repeated public timing and the same-answer Authentication severity lookup.

The private trial used the historical full native export from Git `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f`. The two application sources are `1f10e8e197623f9d0c48f2257eb25f3382a92677` and `3f0c389dd39201b6d39244c556286ada01a4f8cb`. The timing probe uses `3f0c389dd39201b6d39244c556286ada01a4f8cb`. Each machine receipt includes raw SHA-256, source-content digests, exact HTML counts and expected text evidence.

A second machine separately measured the three largest mapping detail pages under identity encoding. Its 60 visits used five fresh contexts per page, renderer and viewport. [Three-page measurement](three-largest.json).

The [100 same-host visits](same-host.ndjson.gz) and [60 three-page visits](three-largest.ndjson.gz) are available as compressed newline-delimited JSON.

The private host was reserved from 18:38:33 to 19:48:32 UTC. The two other enrolled workloads accrued 3.59 and 10.41 CPU seconds across 4,178.5 observed wall-clock seconds. Operator-side sampling produced 81 successful reads in 148 attempts, with a longest gap of 898 seconds. The cumulative cgroup counters span that gap. [Host-window evidence](host-window.json).

## Reproduce the transport sample

Build the historical and plain evidence pages at the OCSF 1.9 subpath. Place the three digest-matched HTML files at the relative paths in `source-proof.json` beneath `old/dist/` and `plain/dist/`. Start the [serving fixture](serve-fixtures.mjs) in this directory with Node 24. It exposes the same four loopback port and encoding combinations used here. Pass the [same-host visit plan](same-host-plan.json) or [three-page visit plan](three-largest-plan.json) to `site/scripts/measure-web-vitals.mjs`, followed by an empty output path. Use the recorded Chromium executable and the probe commit above.
