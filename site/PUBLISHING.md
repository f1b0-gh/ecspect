# Publish a qualified catalogue on GitHub Pages

Start with the complete, verified archive built for `/ecspect/`. The public package keeps every HTML route. It shares identical inline stylesheets, links directly to the immutable generated Markdown and Nickel documents, and links to the bulk OKF manifest on GitHub Releases. The catalogue home links directly to the separate CSV release. Correspondence rows display each top-level evidence property on its own line. The unchanged generated source preserves the original formatting. The workflow expands the verified release archive and uses GitHub’s Pages action to create the deployment artifact. The packaging step checks the 1 GB published site limit and records the uncompressed tar size including headers. GitHub recommends a tar under 1 GB and rejects one of 10 GB or more. [Pages artifact limits](https://github.com/actions/upload-pages-artifact#artifact-validation)

The Pages workflow seals the verified archive as a deployment artifact. A separate runner checks out the selected release tag and tests a copy of that artifact with Playwright before deployment. Failed checks retain their available screenshots. For schema-browser releases, the suite exercises the website served under the GitHub project path. Release tags from before the schema browser use the original archive verification. [Pages workflow](../.github/workflows/pages.yml)

## Publish the correspondence downloads

Use the previous and candidate `crosswalk-audit` directories already verified for the same native Git revision. The publisher reads each release version from its native `summary.json`. It copies the class, group and field CSVs byte for byte, checks their columns and counts logical CSV records, including quoted multiline fields. It reconciles class and group counts and all field row kinds against the native summary. Each gzip copy has a fixed timestamp and compression level. The manifest records file sizes, field row kinds and SHA-256 digests.

Run from the repository root. Set `PREVIOUS_AUDIT` and `CANDIDATE_AUDIT` to those directories, `NATIVE_COMMIT` to the verified 40-character native revision, and `CSV_TAG` to a new GitHub release tag.

```bash
set -euo pipefail
: "${PREVIOUS_AUDIT:?}" "${CANDIDATE_AUDIT:?}" "${NATIVE_COMMIT:?}" "${CSV_TAG:?}"
repo=f1b0-gh/ecspect
(
  scratch=$(mktemp -d)
  trap 'rm -rf -- "$scratch"' EXIT
  python3 -B site/scripts/csv_release.py prepare --native-commit "$NATIVE_COMMIT" \
    --audit "$PREVIOUS_AUDIT" --audit "$CANDIDATE_AUDIT" --output "$scratch/csv"
  if ! gh release view "$CSV_TAG" --repo "$repo" >/dev/null 2>&1; then
    gh release create "$CSV_TAG" --repo "$repo" --target "$NATIVE_COMMIT" --draft \
      --title "Correspondence CSVs for $CSV_TAG" --notes "Native catalogue commit $NATIVE_COMMIT."
  fi
  target=$(gh release view "$CSV_TAG" --repo "$repo" --json targetCommitish --jq .targetCommitish)
  [[ "$target" == "$NATIVE_COMMIT" ]]
  draft=$(gh release view "$CSV_TAG" --repo "$repo" --json isDraft --jq .isDraft)
  if [[ "$draft" == true ]]; then
    gh release view "$CSV_TAG" --repo "$repo" --json assets --jq '.assets[].name' > "$scratch/asset-names"
    for asset in "$scratch/csv"/* LICENSE NOTICE; do
      if ! grep -Fxq -- "${asset##*/}" "$scratch/asset-names"; then
        gh release upload "$CSV_TAG" --repo "$repo" "$asset"
      fi
    done
  fi
  (cd "$scratch/csv" && sha256sum *) > "$scratch/qualified.sha256"
  sha256sum LICENSE NOTICE >> "$scratch/qualified.sha256"
  gh release view "$CSV_TAG" --repo "$repo" --json assets \
    --jq '.assets[] | [(.digest | sub("^sha256:"; "")), .name] | join("  ")' > "$scratch/uploaded.sha256"
  diff -u <(LC_ALL=C sort "$scratch/qualified.sha256") <(LC_ALL=C sort "$scratch/uploaded.sha256")
  if [[ "$draft" == true ]]; then
    gh release edit "$CSV_TAG" --repo "$repo" --draft=false --latest=false
  fi
  python3 -B site/scripts/csv_release.py verify --manifest "$scratch/csv/csv-manifest.json" \
    --release-url "https://github.com/$repo/releases/download/$CSV_TAG"
)
```

If an upload stops partway, rerun the block with the same audits, commit and tag. It fills in missing draft assets and checks the complete digest inventory before publication. Rerunning against an already published release verifies its existing downloads. Use a new tag for changed inputs.

Verification downloads the public manifest and every plain and compressed asset without credentials and checks them against the local manifest. The CSV release is ready to share as soon as verification passes. [Published 1.9.0 and 1.10.0 CSVs](https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e)

## Publish the website

Set `STATIC_ARCHIVE` to the complete verified subpath build, `WEB_COMMIT` to the Git revision of its renderer and `WEB_TAG` to a new website release tag. Supply the native revision and the published CSV tag to link from the catalogue. The native exporter and the website renderer can have different revisions.

```bash
set -euo pipefail
: "${STATIC_ARCHIVE:?}" "${NATIVE_COMMIT:?}" "${WEB_COMMIT:?}" "${WEB_TAG:?}" "${CSV_TAG:?}"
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
  --csv-tag "$CSV_TAG" --output "$scratch/pages-site.tar.gz"
python3 -B site/scripts/pages_manifest.py --original "$scratch/okf-qualified-manifest.json" \
  --output "$scratch/okf-manifest.json" --base /ecspect/ --site-url https://f1b0-gh.github.io/ecspect/ \
  --raw-url "https://raw.githubusercontent.com/$repo/$docs_commit/" \
  --manifest-url "https://github.com/$repo/releases/download/$WEB_TAG/okf-manifest.json"
gh release create "$WEB_TAG" --repo "$repo" --target "$WEB_COMMIT" \
  --title "Catalogue $WEB_TAG" --notes "Native catalogue $NATIVE_COMMIT and website renderer $WEB_COMMIT." \
  "$scratch/pages-site.tar.gz" "$scratch/okf-manifest.json" "$scratch/okf-qualified-manifest.json" LICENSE NOTICE
digest=$(sha256sum "$scratch/pages-site.tar.gz" | cut -d' ' -f1)
gh workflow run pages.yml --repo "$repo" --ref main -f release="$WEB_TAG" -f sha256="$digest"
```

Open the deployed home, search, one owner-specific enum and its raw source without signing in. Check that the home’s CSV link opens the GitHub release and that an old `/downloads/` bookmark forwards there. Keep the qualified Pages archive, renderer revision, SHA-256 and verification receipts in persistent operator storage. Once the deployed site passes anonymous checks, retire the website staging release so the correspondence CSV release remains the public download. Keep the tags that anchor original document links. For rollback, recreate a temporary release at the retained renderer revision, upload its exact archive as `pages-site.tar.gz`, and dispatch the workflow with its recorded digest. Verify the deployed pages before retiring that temporary release.
