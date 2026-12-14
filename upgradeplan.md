# Worked upgrade from OCSF 1.9.0 to 1.10.0

Use the [upgrade procedure](UPGRADING.md) for a new release. This example records what changed in the published 1.10 schema, which ECSpect decisions followed and how to verify the result.

| Check | What happened in this upgrade |
| --- | --- |
| Upstream identity | The published tag was `1.10`. Checking the version inside the tree avoided the similarly named `v1.10.0` tag, which declared a development version. [Pinned releases](migration/ocsf-1.10.0/ocsf-versions.json) · [Typed diff](migration/ocsf-1.10.0/comparison/manifest.json) |
| Native mappings | The review classified all 454 initially unlinked in-scope attributes. 72 received a verified target and 382 retained the OCSF fact without an ECS target. Each of the 66 historical assertions has a recorded disposition. [Mapping decisions](migration/ocsf-1.10.0/mapping-review.json) · [Qualification](migration/ocsf-1.10.0/mapping-verification.json) |
| Deprecations | The DNS Zone Transfer class introduced an occurrence of the already-deprecated `proxy` field. Its replacement is `proxy_endpoint`. Old and new forms need fixtures wherever a producer can send either. [Deprecation inventory](migration/ocsf-1.10.0/deprecations.json) · [Scoped successors](migration/ocsf-1.10.0/deprecation-targets.json) |
| Custom schemas | Replaying each package against both upstream versions covered field collisions and profile ownership. [Extension collisions](migration/ocsf-1.10.0/ocsf-extension-collisions.json) · [Package replay](migration/ocsf-1.10.0/custom-package-replay.json) |
| Observables and consumers | The historical observable fixtures exercise extraction and preserve relationships between occurrences. Consumer checks cover the selected storage and readback paths. [Baseline fixtures](migration/ocsf-1.9.0/observables/README.md) · [Observable replay](migration/ocsf-1.10.0/observable-replay.json) · [Consumer results](migration/ocsf-1.10.0/consumer-upgrade-public.json) |
| Rollback | The packaged 1.9 → 1.10 → 1.9 rehearsal used one valid event and two intentional refusals. Restoring 1.9 reproduced its receipt bytes. [Canary](migration/ocsf-1.10.0/process-access-canary.ndjson) · [Expected results](migration/ocsf-1.10.0/process-access-expectations.json) · [Rollback receipt](migration/ocsf-1.10.0/packaged-rollback.json) |

To repeat the upstream diff, set the source and candidate versions and Git refs in step 2 of the procedure. Use the pinned commits above to reproduce this pair. For a new pair, review the regenerated data before registering its digests. The historical selector must still reproduce its control audit. [Historical compatibility](migration/ocsf-1.10.0/historical-compatibility.json) · [Release registry](site/ocsf-comparisons.json)
