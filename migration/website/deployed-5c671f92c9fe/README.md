# Deployed website and browser evidence

GitHub Pages serves native OCSF 1.10.0 at the project subpath. The complete static build contains **120,784 HTML routes**. Dedicated Chromium 156.0.8078.47 compared the deployed Authentication owner with the official OCSF Schema Browser. [ECSpect](https://f1b0-gh.github.io/ecspect/) · [Official Authentication class](https://schema.ocsf.io/1.10.0/classes/authentication)

## First mobile search

Each cell is p75 over ten fresh Chromium contexts, measured from the first trusted search input to the visible result after two animation frames. Mobile used a 390 × 844 viewport, 4× CPU slowdown, 1.6 Mbit/s down, 0.75 Mbit/s up and 150 ms latency. The first query was `port`. The two subsequent queries were `name` and `uid`.

| Inventory | Private full build | GitHub Pages | Public repeat p75 |
|---|---:|---:|---:|
| OCSF dictionary | 93.2 ms | 92.8 ms | 117.5 ms |
| Correspondences | 967.7 ms | 938.3 ms | 93.3 ms |
| Target fields | 620.6 ms | 601.0 ms | 154.4 ms |
| Observable recipes | 225.1 ms | 224.1 ms | 138.7 ms |

The same public project URL also served the qualified baseline before the replacement release. Both public series used the same browser host, Chrome revision, cold contexts and mobile throttle. The baseline shared its host with a running website build. The improved public run followed render completion.

| Inventory | Previous public release | Improved public release |
|---|---:|---:|
| Correspondences | 1,754.9 ms | 938.3 ms |
| Target fields | 990.3 ms | 601.0 ms |

[Previous public-release aggregate and checksums](public-before-summary.json)

The separate 40-visit paired mobile experiment held the HTML and all rows constant on the same host. Correspondence first-search p75 fell from 1,702.9 to 941.8 ms. Target fields fell from 974.9 to 626.1 ms. The two builds returned the same labels, destinations and query counts. The paired capture used the same commit contents for all production search modules as the deployed artifact. [Paired records](paired-preflight-summary.json) · [Exhaustive search equivalence across four inputs](focused-index-evidence.json)

## Public Authentication lookup

Each origin and viewport received ten cold visits. The two public origins alternated order across rounds. The lookup filters Authentication to `severity_id` and reads code 4, High, with its description. Both timers stop after the answer is displayed. The interaction interval starts after the owner has loaded. The public deployment answers on the original document. [Open code 4 on the owner](https://f1b0-gh.github.io/ecspect/classes/authentication/#field-severity_id-value-4) · [Open the canonical dictionary definition](https://f1b0-gh.github.io/ecspect/versions/1.10.0/dictionary/owners/classes/authentication/fields/severity_id/#value-4)

| Device | Origin | Cold to answer p75 | Interaction to answer p75 |
|---|---|---:|---:|
| Desktop | GitHub Pages | 376.3 ms | 163.3 ms |
| Desktop | OCSF Schema Browser | 3,534.7 ms | 179.6 ms |
| Mobile | GitHub Pages | 1,089.7 ms | 385.9 ms |
| Mobile | OCSF Schema Browser | 7,673.1 ms | 385.7 ms |

## Public loading and interaction

The highest p75 below is the maximum across the six measured ECSpect workflows, including home, dictionary, three inventories and the Authentication lookup. Chromium records interaction durations of at least 16 ms. For faster interactions the reported value is an upper bound. Each public smoke visit fetched the extracted stylesheet with HTTP 200 and a CSS media type. Three external CSS assets occupy 4,116 bytes in the original build. Complete HTML output fell from 1,376,981,084 to 976,487,191 bytes. [Source-tree size measurements](site-sizes.json)

| Device | Home LCP p75 | Highest LCP p75 | Highest CLS p75 | Highest interaction upper p75 |
|---|---:|---:|---:|---:|
| Desktop | 168.0 ms | 180.0 ms | 0.0000 | 48.0 ms |
| Mobile | 464.0 ms | 528.0 ms | 0.0000 | 72.0 ms |

## Coverage

The static verifier checked all 75,229 numbered correspondence pages, 111,172 native files and 159,432 distinct fragment references. It reported zero structural failures. A separate verifier compared 8,468 enum values across 1,083 active owner fields with the pinned compiled OCSF schema and canonical rendered dictionary. Browsers followed code and caption links with JavaScript enabled and disabled, including the spaced TLP code. [Spaced TLP code](https://f1b0-gh.github.io/ecspect/objects/osint/#field-tlp-value-AMBER%2520STRICT)

The qualification store retains request URLs, transfer sizes, result counts, navigation records and trusted input events for each visit. The public summary includes SHA-256 digests of the sample plan and raw records. Private and public results come from separate sequential windows on the same physical browser host. The public comparison uses fresh visits to both independently hosted sites. These numbers describe controlled lab samples. [Public results and checksums](public-summary.json) · [Private full-build aggregate](private-summary.json)

The recorded build and archive use website Git 5c671f92c9fe6db11ebf97609bf849614a27a8f4 and native Git e4c4576e52ce6e043906ded328a30153d7dadf76. Browser instrumentation uses 42855ef4753b545430877c678355507413f7015a. Normal static build output plus the downloadable native evidence and the GitHub Pages package have separate checksums. [Archive, tree and deployment receipt](provenance.json) · [Version and deployment-base coverage](version-base-verification.json) · [Qualified baseline and archive custody](https://github.com/f1b0-gh/ecspect/pull/46#issuecomment-7469042453)

## Complete builds

Each row reports a full Astro build, a complete static archive readback and keyboard-accessible owner checks with JavaScript enabled and disabled.

| OCSF | Deployment base | HTML routes | Files in archive | Owner enum values |
|---|---|---:|---:|---:|
| 1.9.0 | `/` | 120,338 | 231,428 | 8,151 |
| 1.9.0 | `/ecspect/` | 120,338 | 231,428 | 8,151 |
| 1.10.0 | `/` | 120,784 | 232,312 | 8,468 |
| 1.10.0 | `/ecspect/` | 120,784 | 232,312 | 8,468 |

For OCSF 1.9.0 and 1.10.0, the root and project-subpath builds produced identical normalized content for every HTML document, inventory and native source. The complete comparison includes all rendered enum values and links. [Version and deployment-base checks](version-base-verification.json)
