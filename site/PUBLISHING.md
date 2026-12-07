# Publish a qualified catalogue on GitHub Pages

Start with the complete, verified archive built for `/ecspect/`. The public package keeps every HTML route. It shares identical inline stylesheets, links directly to the immutable generated Markdown and Nickel documents, and serves the bulk OKF manifest and CSV files as GitHub release downloads. Correspondence rows display each top-level evidence property on its own line. The unchanged generated source preserves the original formatting. The workflow expands the verified release archive and uses GitHub’s Pages action to create the deployment artifact. The packaging step checks the 1 GB published site limit and records the uncompressed tar size including headers. GitHub recommends a tar under 1 GB and rejects one of 10 GB or more. [Pages artifact limits](https://github.com/actions/upload-pages-artifact#artifact-validation)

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
  "$scratch/pages-site.tar.gz" "$scratch/okf-manifest.json" "$scratch/okf-qualified-manifest.json" LICENSE NOTICE
digest=$(sha256sum "$scratch/pages-site.tar.gz" | cut -d' ' -f1)
gh workflow run pages.yml --repo "$repo" --ref main -f release="$WEB_TAG" -f sha256="$digest"
```

Open the deployed home, search, one owner-specific enum, its raw source, and the CSV downloads without signing in. To roll back, dispatch the same workflow with the previous website release tag and verified digest. The former CSV release URLs and raw document commit remain addressable.
