# ECSpect catalogue website

The catalogue lets readers inspect schema mappings and their sources without running the native exporter. It renders a reviewed ECSpect export as a static site.

[Architecture](ARCHITECTURE.md)

Use Node.js 26 for the site. With nvm, run `nvm use` from `site/` to select
the version in `.nvmrc`. The site uses the published Astrok 0.2.0-beta.1
packages pinned in `package-lock.json` and `framework-lock.json`. No sibling
Astrok checkout is required.

See the [GitHub Pages publication procedure](PUBLISHING.md) to deploy or roll back a qualified build.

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

The homepage opens the latest registered OCSF release. Open a class or object to browse its attributes, requirements and enum values. Field details link back to their owner. Old attribute index bookmarks open the Objects list for the same release. You can also browse profiles, switch releases in context and follow a change to its before and after values. “How it works” explains the Nickel source, YAML and JSON Schema exports.

For a GitHub Pages release, select the input for a website change or a new native OCSF export and follow the reproducible packaging steps. [Publish the schema browser](SCHEMA-BROWSER.md)

To check a served catalogue with Playwright, run the schema-browser regression suite from `site/`:

```sh
ECSPECT_SITE_URL=https://f1b0-gh.github.io/ecspect/ npm run test:schema-browser
```

The suite checks the browser journeys and the light theme, including the native Access Analysis Result page, fields and enum details. Run `npm run test:theme` with the same environment to check only computed styles, controls and keyboard focus. Set `ECSPECT_THEME_CAPTURE` to a private output directory to retain screenshots and per-route measurements.

The site also publishes simple and composite observables, with
constituents, occurrences, roles, conditions, provenance and OCSF correspondence.
Admission of a recipe is distinct from semantic conversion or historical-search
qualification. Content is readable without JavaScript. Assets and filtering are
local; no remote application service, font or analytics is loaded.

The browser fetches an inventory’s search index on its first query. Static builds
include `.json.gz` for browsers with gzip stream support and `.json` for older
browsers. Publish both files under `search-index/`. Long searches yield between
batches so that a new query or navigation can interrupt an earlier search.
The mapping and target inventories share repeated path components in the
transferred index. Decoding preserves complete strings, case and row anchors.

On the complete OCSF 1.9.0 qualification export from native commit
`12276e4c`, the 74,816-row correspondence index went from 12,053,527 to
1,642,116 bytes, or from 659,735 to 225,407 bytes with gzip at the root
deployment. Decoding preserved every search label, searchable string and
destination. No index request is needed to read the first page.

Large mapping cells on class and object pages open static field-specific details.
On that same export, the `occurrence_details` article went from 1,127,934 bytes
and 4,662 elements to 4,123 bytes and 87 elements. All 4,593 mapping links
remain accessible across nine field detail pages. The Authentication article
grew from 53,692 to 62,722 bytes as its 80 fields gained direct definition links.
On an owner page, expand the values in the field’s type cell to read its
codes and descriptions in place. The owner uses its pinned OCSF definition.
For Authentication, `#field-severity_id-value-4` opens the value High directly.
The name of the field still opens its complete dictionary definition. A value
also links to the dictionary’s `#value-4` row. Both routes work with JavaScript
disabled.

Numbered correspondence pages display their original evidence in keyboard-accessible,
plain code blocks. On the largest page in the 120,336-page 1.9 subpath build,
removing syntax-coloring spans reduced the document from 8,302 to 44 elements
and the HTML from 307,463 to 146,234 bytes. Gzip at level 6 reduced those two
files to 9,125 and 6,969 bytes. The three largest pages retained the same
displayed text, ordered links and exact contents of both evidence blocks.
[Source and rendering measurements](../migration/ocsf-1.9.0/website-mapping-evidence.json)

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

Each OCSF release has a stable deprecation index under `versions/ocsf-VERSION/deprecations/`.
Definition, attribute and enum-value pages retain the source version, deprecation date,
message and complete ordered successor list. A newly inherited occurrence links to the
historical dictionary annotation. A resolved successor links to its exact scoped value
in that release. Unresolved names remain visible and an explicitly empty list is
distinguished from an unspecified list. These pages use static HTML and support direct
links with JavaScript disabled.

To regenerate the scoped successor values, use the two original compiled snapshots
whose byte digests appear in `ocsf-versions.json`. From `site/` run

```
node scripts/generate-deprecation-targets.mjs BEFORE.compiled.json AFTER.compiled.json \
  ../migration/ocsf-1.10.0/deprecations.json ../migration/ocsf-1.10.0/ocsf-versions.json \
  ../migration/ocsf-1.10.0/deprecation-targets.json
```

Run `ECSPECT_SITE_URL=http://127.0.0.1:8787/ecspect/ node scripts/check-deprecations.mjs`
against a preview. Set `ECSPECT_EXPECTED_OCSF_VERSION=1.10.0` and
`ECSPECT_TEST_NATIVE_DEPRECATIONS=1` to exercise the native DNS class field link.

Set `ECSPECT_MEASURE_DEPRECATIONS=1` to include the active deprecation index,
new inherited occurrence and resolved successor page in the cold-load budget.

### Register another OCSF comparison

Keep each published migration directory and the existing entries in
`ocsf-comparisons.json`. The last entry supplies the comparison shown at
`/versions/`. Each pair, release, pointer and downloadable input also has a
stable versioned URL.

1. Complete the upstream comparison and deprecation checks in
   [the operator procedure](../UPGRADING.md). Under a new
   `migration/<directory>/`, retain the generated `comparison/` directory,
   `deprecations.json` and `ocsf-versions.json` release pins. Both versions
   and the digests of the exact compiled inputs must match the verified run.
2. From `site/`, generate the scoped successor values from those pinned files.

   ```sh
   pair_dir="../migration/$PAIR_DIRECTORY"
   node scripts/generate-deprecation-targets.mjs "$BEFORE_COMPILED" "$AFTER_COMPILED" \
     "$pair_dir/deprecations.json" "$pair_dir/ocsf-versions.json" "$pair_dir/deprecation-targets.json"
   ```

3. Append one object containing `from_version`, `to_version` and `directory`
   to `site/ocsf-comparisons.json`. The directory is one name relative to
   `migration/`. An overlapping release must have identical source hashes,
   annotations and successor values across both pairs.
4. Set `ECSPECT_TEST_RUN` to an owned temporary directory, run `npm test`,
   then run `npm run check` and `npm run build` with the complete active
   `ECSPECT_SITE_EXPORT`. Against the staging preview run
   `scripts/check-versions.mjs` and `scripts/check-deprecations.mjs` with
   `node` and `ECSPECT_SITE_URL` set. Repeat for the deployment subpath.
   These checks visit historical comparisons and verify their exact downloads.
   Retain the previous built site and its release inputs for rollback.

All URLs below are relative to the configured site base. The original
`versions/deprecations.json` download remains tied to the first published pair.
Use `versions/ocsf-<from>-to-<to>/deprecations.json` for a specific comparison.
Release-bound successor source pages remain under
`versions/ocsf-<version>/deprecations/targets/`.
