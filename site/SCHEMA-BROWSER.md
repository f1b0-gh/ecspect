# Publish the version-first schema browser

Start with the Pages archive from the previously deployed catalogue release and its independently verified SHA-256. The release asset is `pages-site.tar.gz`. Save its tag, deployment run, digest and native and renderer commits with the new release receipt. The schema browser uses the same site base as that release.

Generate the browser overlay for the deployment base. The overlay contains complete HTML pages, one shared CSS file, an optional content-addressed field filter module and `browser-nav.json`. The JSON contains `base`, `latest`, a complete `header` element for each release in `headers`, and the contents of the common footer in `footerLinks`. The public CSV link belongs in `footerLinks`. Only class and object detail pages load the field filter. Its filename carries the first 12 hexadecimal digits of its SHA-256 digest. A normal GitHub project deployment uses `/ecspect/`.

Run the packager from the repository root with a new output file. Use absolute paths. The shell variables below refer to the verified input archive, its published digest, the matching native export directory and the generated overlay directory. Keep the output and JSON receipt in your release staging directory.

```sh
(cd site && node scripts/build-schema-browser.mjs \
  --reference-root ../reference/ocsf --base /ecspect/ --native-receipt "$NATIVE_EXPORT/export.json" \
  --csv-release https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e \
  --output "$BROWSER_OVERLAY")
python3 -B -m unittest discover -s site/scripts -p test_repackage_browser.py
python3 -B site/scripts/repackage_browser.py \
  --archive "$PRIOR_PAGES_ARCHIVE" --sha256 "$PRIOR_PAGES_SHA256" \
  --overlay "$BROWSER_OVERLAY" --output "$STAGE/pages-site.tar.gz" \
  > "$STAGE/browser-package.json"
```

The packager keeps the prior archive’s assets and renders the new navigation into each retained HTML page. Both `versions/<version>/` and `versions/ocsf-<version>/` use the corresponding release header when available. Other routes use the latest version. Each retained page’s original source link moves to its footer, where a relative link still resolves from the same document. Matching overlay HTML replaces its old page and inherits any missing contextual source. The canonical CSV redirect retains its exact bytes. Older standalone CSV pages retain their release links.

Before the output becomes available, the packager reopens the completed archive and checks the file count, paths, sizes and SHA-256 digests of the combined tree. It also checks that every local link in generated page content has a destination in that tree. Its receipt includes the input, overlay and output digests, HTML changes, copied asset count, content bytes and uncompressed tar bytes. The Pages content limit is 1 GB. GitHub’s official upload action creates the deployment tar and applies its separate artifact limit. [Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) · [Artifact requirements](https://github.com/actions/upload-pages-artifact#artifact-validation)

Before deployment, verify the release switch, version-specific class and object routes, a legacy mapping’s source link, the CSV release link and a static asset against the package. Wait for any public measurements of the previous release to finish. Follow the repository’s Pages publication workflow using the new package’s SHA-256, then check those routes and source downloads at the public HTTPS URL.

## Refresh mapping scope when upgrading OCSF

The five aviation definitions stay visible as OCSF references. Their scope notes come from the qualified field correspondence CSVs. A missing mapping page alone tells the browser nothing about the owner's scope. Shared objects such as Location retain their normal mapping links.

After publishing the new CSV release, download its `csv-manifest.json` and both versioned field CSVs (plain or gzip) into one directory. From the repository root, regenerate the evidence for the release pair.

```sh
python3 migration/ocsf/mapping_exclusions.py \
  --manifest "$CSV_DIR/csv-manifest.json" --exports "$CSV_DIR" \
  --versions "$BEFORE" "$AFTER" > "migration/ocsf-$AFTER/mapping-exclusions.json"
sha256sum "migration/ocsf-$AFTER/mapping-exclusions.json"
```

Record that SHA-256 as `mapping_exclusions_sha256` for the pair in `site/ocsf-comparisons.json`. The generator checks both input hashes and row populations. The browser checks the report digest and compares the excluded attribute counts with the selected OCSF definitions.
