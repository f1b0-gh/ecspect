# ECSpect catalogue website

The site uses the published Astrok 0.1.0-beta.1 packages, pinned by package-lock.json
and framework-lock.json, with Node 24. No sibling Astrok checkout is required. See the [GitHub Pages publication procedure](PUBLISHING.md) to deploy or roll back a qualified build.

Set ECSPECT_SITE_EXPORT to a completed native `ecspect site-export ROOT AUDIT OUT`
output. The exporter requires an audit matching the source snapshot. Edit Nickel
and re-audit; generated OKF pages and source copies are not maintained inputs.

```
npm ci --ignore-scripts --no-fund
ECSPECT_TEST_RUN=/path/to/owned/test-directory npm test
ECSPECT_SITE_EXPORT=/path/to/native-export npm run check
ECSPECT_SITE_EXPORT=/path/to/native-export ECSPECT_SITE_BASE=/ecspect/ npm run build
```

The test directory must exist. `npm test` includes both page-integrity and native
source-download admission checks. The source-download browser script is a fixture
regression test; it expects the small native export used by that qualification.

Version-2 exports publish the original Nickel tree once under `okf/sources/`,
with exact hashes, byte size and snapshot identity checked before rendering.
Links respect the deployment base. Individual modules retain relative imports
and need those imported files; they are not self-contained expanded schemas.
The source index explains optional `export-yaml` and `export-json-schema` CLI
commands. Neither export certifies semantic conversion; relational constraints
still require native validation. Version-1 retained previews remain readable.

The UI includes definitions, fields and simple/composite observables, with
constituents, occurrences, roles, conditions, provenance and OCSF correspondence.
Admission of a recipe is distinct from semantic conversion or historical-search
qualification. Content is readable without JavaScript. Assets and filtering are
local; no remote application service, font or analytics is loaded.

The browser fetches an inventory’s search index on its first query. Static builds
include `.json.gz` for browsers with gzip stream support and `.json` for older
browsers. Publish both files under `search-index/`. Long searches yield between
batches so that a new query or navigation can interrupt an earlier search.

After a build, preview locally without a Node server:

```
python3 scripts/preview.py --directory dist --base /ecspect/ --port 8787
```

The build source contains no copied dependency cache or prebuilt distribution.
Independent dependency installation and final full-catalogue acceptance are
separate qualification steps; a successful fixture build does not prove either.

Run `ECSPECT_SITE_URL=http://127.0.0.1:8787/ecspect/ node scripts/measure-browser-budgets.mjs`
against a complete preview at each deployment base. The gate takes five cold
Chromium samples per route on a 10 Mbit/s link with 40 ms configured latency.
The p75 budgets are 2.5 seconds for largest contentful paint, 2 seconds for
the first inventory query, and 200 milliseconds for repeated queries.

The Versions entry reads the committed OCSF comparison under
`migration/ocsf-1.10.0/comparison/` at build time. Its overview, sections,
definitions and individual changes are static HTML. Each change shows its
exact before and after values. The linked JSON downloads retain the original
comparison bytes. The active catalogue version comes from the native export
receipt.

Set `ECSPECT_MEASURE_VERSIONS=1` when measuring a build with the Versions entry.
The same cold paint budget covers the comparison overview, upstream observable
changes and the change with the largest combined before/after JSON values.
