# ECSpect catalogue website

The site uses the published Astrok 0.1.0-beta.1 packages, pinned by package-lock.json
and framework-lock.json, with Node 24. No sibling Astrok checkout is required.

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

After a build, preview locally without a Node server:

```
python3 scripts/preview.py --directory dist --base /ecspect/ --port 8787
```

The build source contains no copied dependency cache or prebuilt distribution.
Independent dependency installation and final full-catalogue acceptance are
separate qualification steps; a successful fixture build does not prove either.

## Publish a qualified catalogue on GitHub Pages

Start with the complete, verified archive built for `/ecspect/`. The public package keeps every HTML route. It shares identical inline stylesheets, links directly to the immutable generated Markdown and Nickel documents, and serves the bulk OKF manifest and CSV files as GitHub release downloads. The packaging step checks the 1 GB published site limit and records the uncompressed tar size including headers. GitHub recommends a tar under 1 GB and rejects one of 10 GB or more. [Pages artifact limits](https://github.com/actions/upload-pages-artifact#artifact-validation)

Run from the repository root with a new scratch directory and an existing release that contains the verified CSV exports and their manifest. Use an empty disposable bare repository for the generated documents. Set `WEB_TAG` to a new website release tag and `NATIVE_COMMIT` to its qualified source.

```bash
set -euo pipefail
: "${STATIC_ARCHIVE:?}" "${NATIVE_COMMIT:?}" "${WEB_TAG:?}" "${CSV_TAG:?}" "${CSV_MANIFEST:?}"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
repo=f1b0-gh/ecspect
python3 -B site/scripts/package_pages.py sources --archive "$STATIC_ARCHIVE" \
  --git-dir "$scratch/documents.git" --manifest "$scratch/okf-qualified-manifest.json" \
  --epoch "$(git show -s --format=%ct "$NATIVE_COMMIT")"
docs_commit=$(git -C "$scratch/documents.git" rev-parse refs/heads/documents)
git -C "$scratch/documents.git" push "https://github.com/$repo.git" \
  "refs/heads/documents:refs/tags/$WEB_TAG-documents"
python3 -B site/scripts/package_pages.py site --archive "$STATIC_ARCHIVE" \
  --base /ecspect/ --repository "$repo" --documents-commit "$docs_commit" \
  --documents-git-dir "$scratch/documents.git" --manifest-sha256 "$(sha256sum "$scratch/okf-qualified-manifest.json" | cut -d' ' -f1)" \
  --manifest-url "https://github.com/$repo/releases/download/$WEB_TAG/okf-manifest.json" \
  --csv-manifest "$CSV_MANIFEST" --csv-tag "$CSV_TAG" --output "$scratch/pages-site.tar.gz"
python3 -B site/scripts/pages_manifest.py --original "$scratch/okf-qualified-manifest.json" \
  --output "$scratch/okf-manifest.json" --base /ecspect/ --site-url https://f1b0-gh.github.io/ecspect/ \
  --raw-url "https://raw.githubusercontent.com/$repo/$docs_commit/" \
  --manifest-url "https://github.com/$repo/releases/download/$WEB_TAG/okf-manifest.json"
gh release create "$WEB_TAG" --repo "$repo" --target "$NATIVE_COMMIT" \
  --title "Catalogue $WEB_TAG" --notes "Qualified website and bulk OKF manifest." \
  "$scratch/pages-site.tar.gz" "$scratch/okf-manifest.json" "$scratch/okf-qualified-manifest.json"
digest=$(sha256sum "$scratch/pages-site.tar.gz" | cut -d' ' -f1)
gh workflow run pages.yml --repo "$repo" --ref main -f release="$WEB_TAG" -f sha256="$digest"
```

Open the deployed home, search, one owner-specific enum, its raw source, and the CSV downloads without signing in. To roll back, dispatch the same workflow with the previous website release tag and verified digest. The former CSV release URLs and raw document commit remain addressable.
