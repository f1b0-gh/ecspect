# Replay the native observable registry during an upgrade

These fixtures exercise one supported positive event and an empty event for each of the 268 recipes in the original 1.9 catalogue. The other 128 cases remove a required component, separate components across two array elements, or supply a different hash algorithm. Each result preserves the native occurrence's owner, role, selected alternative, component values and source paths, together with diagnostics. Some recipes support additional field alternatives. [Original counts and digests](qualification.json)

Running the same vectors on the original 1.9 source and the 1.10 migration source produced byte-identical output for all 664 cases. The receipt gives both compiler configurations, executable and source hashes. [Matched native replay](../../ocsf-1.10.0/observable-replay.json)

Run the following from the ECSpect checkout that contains the replay tool and fixtures. Set `RELEASE_COMMIT` to the full Git SHA of the installed release or candidate. Set `EVIDENCE` to an existing private directory for this run. Use the same Rust toolchain as the release, with its locked dependencies available in the Cargo cache. Run once per release.

```bash
set -euo pipefail
: "${RELEASE_COMMIT:?set the pinned ECSpect commit}"
: "${EVIDENCE:?set the run evidence directory}"
test "$(git rev-parse --verify "$RELEASE_COMMIT^{commit}")" = "$RELEASE_COMMIT"
fixtures=migration/ocsf-1.9.0/observables
mkdir -p /tmp/ecspect
(
    scratch=$(mktemp -d /tmp/ecspect/observable-upgrade.XXXXXXXX)
    trap 'rm -rf -- "$scratch"' EXIT
    mkdir "$scratch/source"
    git archive "$RELEASE_COMMIT" | tar -x -C "$scratch/source"
    cp migration/ocsf/replay_observables.rs \
        "$scratch/source/crates/ecspect-core/examples/upgrade_observables.rs"
    gzip -dc "$fixtures/cases.json.gz" > "$scratch/cases.json"
    gzip -dc "$fixtures/expected.ndjson.gz" > "$scratch/expected.ndjson"
    python3 - "$fixtures/qualification.json" "$scratch" <<'PY'
import hashlib, json, pathlib, sys
pins = json.loads(pathlib.Path(sys.argv[1]).read_text())
for name, key in [("cases.json", "input_sha256"), ("expected.ndjson", "output_sha256")]:
    path = pathlib.Path(sys.argv[2]) / name
    if hashlib.sha256(path.read_bytes()).hexdigest() != pins[key]:
        raise SystemExit(f"Digest mismatch for {name}")
PY
    rows="$EVIDENCE/observables-$RELEASE_COMMIT.ndjson"
    (cd "$scratch/source" && cargo run --release --locked --offline \
        -p ecspect-core --example upgrade_observables -- "$scratch/source" "$scratch/cases.json") > "$rows"
    diff -u "$scratch/expected.ndjson" "$rows"
)
```

The probe checks the positive case names against the selected native registry. If a release adds or retires a recipe, save its name and update the candidate's fixtures. Add a positive case and applicable negative cases for each new recipe. Compare records for the retained recipes and inspect every changed occurrence or diagnostic. Review deprecations, alternate paths, custom package definitions, and the identity of downstream indices before accepting a new expected result. Keep the original release's inputs, expected output and receipt for rollback.
