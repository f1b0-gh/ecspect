# Publish the version-first schema browser

For a website change against the same native catalogue, start with the deployed release asset `pages-site.tar.gz` and its independently verified SHA-256. The archive can already contain the schema browser. Save the tag, deployment run, digest and native and renderer commits with the new release receipt. Use the same site base and the CSV release qualified for that catalogue.

For an OCSF upgrade, build a fresh input from the new native export. It supplies the new mappings, observables, deprecations, raw documents and CSV release. The following build keeps the original source link on each catalogue page until the publication step places it in the new browser footer. Run these commands from the repository root.

```sh
(cd site && ECSPECT_SITE_EXPORT="$NATIVE_EXPORT" ECSPECT_SITE_BASE=/ecspect/ \
  ECSPECT_DEFER_SCHEMA_BROWSER=1 npm run build)
tar -C site/dist -czf "$STATIC_ARCHIVE" .
```

Follow the raw document, manifest and CSV steps in the Pages publication procedure. Use its `package_pages.py site` command to write the fresh Pages input, choose that file as `PRIOR_PAGES_ARCHIVE` and record its SHA-256 as `PRIOR_PAGES_SHA256`. Keep it in staging. Upload and deploy the final browser archive produced below. [Pages publication procedure](PUBLISHING.md)

Generate the browser overlay for the deployment base. The overlay contains complete HTML pages, one shared CSS file, an optional content-addressed field filter module and `browser-nav.json`. The JSON contains `base`, `latest`, a complete `header` element for each release in `headers`, and the contents of the common footer in `footerLinks`. The public CSV link belongs in `footerLinks`. Only class and object detail pages load the field filter. Its filename carries the first 12 hexadecimal digits of its SHA-256 digest. A normal GitHub project deployment uses `/ecspect/`.

Run the packager from the repository root with a new output file. Use absolute paths. The shell variables below refer to the verified input archive, its published digest, the matching native export directory and the generated overlay directory. Keep the output and JSON receipt in your release staging directory.

```sh
(cd site && node scripts/build-schema-browser.mjs \
  --reference-root ../reference/ocsf --base /ecspect/ --native-receipt "$NATIVE_EXPORT/export.json" \
  --csv-release "$CSV_RELEASE_URL" \
  --output "$BROWSER_OVERLAY")
python3 -B -m unittest discover -s site/scripts -p test_repackage_browser.py
python3 -B site/scripts/repackage_browser.py \
  --archive "$PRIOR_PAGES_ARCHIVE" --sha256 "$PRIOR_PAGES_SHA256" \
  --overlay "$BROWSER_OVERLAY" --output "$STAGE/pages-site.tar.gz" \
  > "$STAGE/browser-package.json"
```

The packager keeps the prior archive’s assets and renders the new navigation into each retained HTML page. Both `versions/<version>/` and `versions/ocsf-<version>/` use the corresponding release header when available. Other routes use the latest version. Each retained page keeps its original source link in its footer, including a source moved there during an earlier publication. Matching browser assets are reused after a byte check. Stylesheet updates preserve the old asset URL and load the new stylesheet on the page. The canonical CSV redirect keeps its exact bytes. Set `CSV_RELEASE_URL` to the same GitHub release as that redirect. Older standalone CSV pages retain their release links.

Before the output becomes available, the packager reopens the completed archive and checks the file count, paths, sizes and SHA-256 digests of the combined tree. It also checks that every local link in generated page content has a destination in that tree. Its receipt includes the input, overlay and output digests, HTML changes, copied asset count, content bytes and uncompressed tar bytes. The Pages content limit is 1 GB. GitHub’s official upload action creates the deployment tar and applies its separate artifact limit. [Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) · [Artifact requirements](https://github.com/actions/upload-pages-artifact#artifact-validation)

Before deployment, verify the release switch, version-specific class and object routes, a legacy mapping’s source link, the CSV release link and a static asset against the package. Wait for public measurements of the previous release to finish. Upload the final `$STAGE/pages-site.tar.gz` from the browser step. For a fresh catalogue release, set `NATIVE_MANIFEST_DIR` to the directory containing the two manifests prepared in the native publication step. For a website-only release, leave it unset to retain their existing URLs. In Bash, with `repo`, `WEB_TAG`, `WEB_COMMIT` and `NATIVE_COMMIT` set, run the following from the repository root.

```bash
(
set -euo pipefail
final_archive="$STAGE/pages-site.tar.gz"
digest=$(sha256sum "$final_archive" | cut -d' ' -f1)
test "$digest" = "$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["archive_sha256"])' "$STAGE/browser-package.json")"
assets=("$final_archive" "$STAGE/browser-package.json" LICENSE NOTICE)
if [[ -n ${NATIVE_MANIFEST_DIR:-} ]]; then
  assets+=("$NATIVE_MANIFEST_DIR/okf-manifest.json" "$NATIVE_MANIFEST_DIR/okf-qualified-manifest.json")
fi
gh release create "$WEB_TAG" --repo "$repo" --target "$WEB_COMMIT" \
  --title "Catalogue $WEB_TAG" --notes "Native catalogue $NATIVE_COMMIT and website renderer $WEB_COMMIT." \
  "${assets[@]}"
uploaded=$(gh release view "$WEB_TAG" --repo "$repo" --json assets \
  --jq '.assets[] | select(.name == "pages-site.tar.gz") | .digest')
test "$uploaded" = "sha256:$digest"
gh workflow run pages.yml --repo "$repo" --ref main -f release="$WEB_TAG" -f sha256="$digest"
)
```

After the Pages workflow succeeds, check the routes and source downloads at the public HTTPS URL.

The OCSF 1.10.0 release reproduced all 121,755 files and all 120,784 original source links on a second pass. Its input and output archives had the same SHA-256, `a202a6323da3d9fad727b34cc5fc1559afeb1fb124bd083a0cffb615e1be7c2f`. Maintainers can repeat this check by running the same command with the first output archive and digest as inputs and a new output path. [Qualified release and archive receipts](https://github.com/f1b0-gh/ecspect/releases/tag/catalogue-1.10.0-browser-acbac3c0)

## Reproduce the observable pages

The overlay builder reads `knowledge/observables.md` beside the native `export.json` by default. If you retained the receipt separately, recover that same document from the qualified native export and add `--observable-index "$SDK_INDEX"` to the overlay command above. The builder verifies the file against the SHA-256 in `export.json.files["observables.md"]` and checks every listed recipe destination against the receipt.

After an upgrade, serve the packaged site and run the browser check with the composite count from that export. Set `PREVIEW_URL` to the full deployment base, including its trailing slash.

```sh
SDK_INDEX=${SDK_INDEX:-"$NATIVE_EXPORT/knowledge/observables.md"}
COMPOSITE_COUNT=$(awk -F ' *[|] *' '$3 == "Composite" { n++ } END { print n+0 }' "$SDK_INDEX")
(cd site && ECSPECT_SITE_URL="$PREVIEW_URL" ECSPECT_EXPECT_SDK_COMPOSITES="$COMPOSITE_COUNT" \
  node scripts/check-schema-browser.mjs)
```

With JavaScript enabled and disabled, the check opens Hostname from the versioned Observables index, switches releases by type ID, and follows `ip-port` and `account` to their required components. The 1.10.0 SDK export contains 64 composites. Historical indexes identify the active SDK release separately from their own OCSF definitions.

## Refresh ECSpect mapping coverage when upgrading OCSF

The default class and object indexes show current OCSF owners with at least one in-scope, recorded ECSpect field correspondence. Each owner count deduplicates canonical OCSF attributes across mapping targets. Show deprecated and Show unsupported independently reveal the remaining OCSF definitions. Owners with unlinked attributes or no attributes retain their own explanation. The five aviation definitions carry an explicit policy exclusion. Their scope notes come from the qualified field correspondence CSVs. Class lists mark an entirely excluded category as unsupported. Its class detail pages open with the scope note and retain the upstream attributes. Shared objects such as Location retain their normal mapping links.

After publishing the new CSV release, download its `csv-manifest.json` and both versioned field CSVs (plain or gzip) into one directory. From the repository root, regenerate the evidence for the release pair.

```sh
python3 migration/ocsf/mapping_exclusions.py \
  --manifest "$CSV_DIR/csv-manifest.json" --exports "$CSV_DIR" \
  --versions "$BEFORE" "$AFTER" > "migration/ocsf-$AFTER/mapping-exclusions.json"
sha256sum "migration/ocsf-$AFTER/mapping-exclusions.json"
```

Record that SHA-256 as `mapping_exclusions_sha256` for the pair in `site/ocsf-comparisons.json`. The generator checks both input hashes and row populations. The browser checks the report digest and compares owner counts with the selected OCSF definitions. The same CSV identifies the structurally verified Authentication source IP example, which links to the release’s native correspondence row when available. Run the normal schema-browser Playwright suite on the packaged site to verify all four filter combinations against the pinned source populations.
