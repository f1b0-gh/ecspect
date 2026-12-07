# Collect distributed OCSF qualification receipts

Build the release worker and collector against the qualification checkout. The collector calls the same native crosswalk as the CLI. Its worker adapter reads the exact bytes prepared across the fleet. Record the SHA-256 of both executables.

```sh
cargo build --locked --release -p ecspect-cli --bin ecspect --example ordered_crosswalk
```

On the collector host, run the preflight in the same environment that launches the native collector. Its receipt adapter is an executable with a `/usr/bin/env python3` shebang. The following two commands exercise both interpreter lookups. For a minimal image with only a versioned interpreter, put a `python3` link to that interpreter in the run's private tool directory and prepend it to `PATH`.

```sh
python3 --version
"$root/migration/ocsf-1.10.0/ordered_receipts.py" seal --help > /dev/null
```

Generate the preparation groups from the release registry and store them as the plan's `groups` array. The scheduler groups declarations from the same source class into bounded batches so a worker can reuse class-specific preparation. The native collector still emits in original registry order.

```sh
python3 "$root/migration/ocsf-1.10.0/ordered_receipts.py" schedule "$version" --root "$root" --binary "$worker"
```

Each batch contains one to four unique declaration IDs. Run each batch on the pinned checkout and save stdout, stderr and the host receipt alongside one another. Each version has its own `plan.json` and `batches/000000.json`, `000000.stderr`, and `000000.receipt.json` files. The common `build.json` carries the source commit, worker and source archive hashes, whole-catalogue hash, and per-version registry hashes.

```sh
ecspect crosswalk-native-prepare-batch "$root" --ocsf-version "$version" "$id1" "$id2"
```

Keep the immutable source tree, both executables and the new output paths available on the collector host. Set `worker` to the release ECSpect executable and `collector` to the built `ordered_crosswalk` example. The seal checks the declared worker, source, rule, version and published reference identities. Native collection then rechecks every body against its authored rule and the selected source. The CSV verifier compares every cell in all three exports and recounts scoped coverage.

```sh
tools="$root/migration/ocsf-1.10.0"
python3 "$tools/ordered_receipts.py" seal "$version" --root "$root" --fleet "$fleet" \
    --binary "$worker" --collector "$collector" --ledger "$run/receipts.sqlite"
export ECSPECT_ORDERED_RECEIPTS="$run/receipts.sqlite"
"$collector" "$root" "$version" "$run/audit" "$tools/ordered_receipts.py"
python3 "$tools/verify_ordered_export.py" --root "$root" --audit "$run/audit" \
    --binary "$worker" --collector "$collector" > "$run/csv-verification.json"
"$worker" site-export "$root" "$run/audit" "$run/site" --ocsf-version "$version"
```

Retain the original batch files, build and plan, seal receipt, CSV verification output, site receipt and the selected version's audit summary. Paths in the ledger identify the collector's immutable source tree and evaluator. Use a fresh ledger when they change.

If collection fails after preparation, retain the original batch files and their receipts. Correct the collector environment, confirm the same source, plan and executable digests, then seal those batches again. Use a fresh output directory for the new export and compare all CSV cells before publishing it.
