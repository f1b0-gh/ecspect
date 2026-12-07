# OCSF upgrades

Start with the [upgrade procedure](../UPGRADING.md). It covers release selection, schema diffs, field and observable decisions, custom packages, deprecations, consumer verification and rollback.

| Location | Use |
| --- | --- |
| [ocsf/](ocsf/) | Reusable comparison, audit, preflight and rollback commands with their tests. |
| [ocsf-1.9.0/](ocsf-1.9.0/) | Baseline observable fixtures, historical assertions and package ownership used to qualify the next release. |
| [ocsf-1.10.0/](ocsf-1.10.0/) | The worked 1.9.0 to 1.10.0 release pair, including the browser’s registered diff, mapping decisions and rollback canary. |

Register the next pair in [the website registry](../site/ocsf-comparisons.json). Preserve the files and digests for existing pairs while historical releases remain supported. Store a new rehearsal’s full build logs, intermediate site archives and worker receipts in its evidence directory. Keep the inputs and verified results needed to replay the release gates here. [Worked upgrade](../upgradeplan.md)
