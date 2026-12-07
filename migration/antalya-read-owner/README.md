# Antalya read-owner protocol fixtures

The SDK integration test prepares two DNS answers from a small Nickel catalogue, then checks physical readback, cancellation, recovery, duplicates and rejection cases. The fixture helper copies the compatibility policy embedded in the core. The catalogue snapshot contributes to the descriptor, registry and preparation fingerprints and, through the serialized observation record, to each physical row ID.

The frozen Arrow streams came from the November 25 generator. All five streams and the manifest match its recorded SHA-256 values. On both newer SDK sources, the streams caused eight of nine tests to fail with `Content(Coverage)`. Comparing the engine rows by DNS owner found five differences per record. These were the physical ID, the physical preparation fingerprint, and the descriptor, registry and preparation fingerprints inside the record. The original owner, event values, member paths, member values and checkout-specific test expectations were preserved.

The archived compatibility policy had SHA-256 `2a229895f9ddc916f56e7cb373cc44c4363f1e485622ecb0ca20fa71e4916d38`. The original December SDK had `415f881878955099daccb38e7ce75a24577c40d0459c79a6759277f9f87edac7`. The query helper and the other three reference inputs matched byte-for-byte. The December SDK refused the archived policy at the embedded-policy check. Recompiling its core with only that older policy exposed a second boundary. Its parser requires the `ecs_reuse` field introduced after the historical policy. The original qualification archive includes both diagnostic logs.

Each source exported its actual SDK query and parameters to the pinned Altinity ClickHouse image. Each SDK accepted the resulting two physical rows with zero excess copies. The original generator encoded the exact, conflict, missing, invalid-schema and duplicates streams and decoded every Arrow record batch to check round-trip equality. The public reproduction tool generated all six fixture files byte-for-byte from each source.

| Workspace source | Fixture-only commit | Original debug / release | Corrected debug / release | Other source’s streams in release |
| --- | --- | --- | --- | --- |
| `f396bab22c54` | `6bfa0f881153` | 1 passed, 8 failed in each | 9 passed in each | 1 passed, 8 failed |
| `e4c4576e52ce` | `879a146076ca` | 1 passed, 8 failed in each | 9 passed in each | 1 passed, 8 failed |

The crate contains the streams generated for `e4c4576e52ce`. Each proof commit has one parent, its precise SDK source, and changes only the five IPC files and their manifest. The integration harness and its query helper were identical across these source commits. Its private catalogue declares OCSF 1.9.0 in both runs. The version labels below identify the workspace under qualification. Each package includes the actual engine output, independently recorded original and corrected libtest logs, executable hashes, generator inputs, generated fixture bytes and available ordinary Cargo archives. [Original workspace qualification](ocsf-1.9.0/qualification.json) · [Successor workspace qualification](ocsf-1.10.0/qualification.json)

## Reproduction

Prepare a checkout of the SDK source being tested and use its locked dependencies, Rust 1.99.1 and Python 3.11 or later. Load the ClickHouse image given in the qualification receipt into Docker. The three phases can run on separate hosts. The SDK phases require one Cargo profile’s compiled libraries. For a fresh checkout, build the test harness to prepare those dependencies.

```sh
SDK=/absolute/path/to/source-checkout
TOOLS=/absolute/path/to/migration/antalya-read-owner
OUT=$(mktemp -d)
(cd "$SDK" && cargo +1.99.1 test --locked --offline --all-features -p ecspect-sdk-core --test native_antalya_read_owner --no-run)
DEPS="$SDK/target/debug/deps"
RUSTC=$(rustup which --toolchain 1.99.1 rustc)
python3 "$TOOLS/reproduce.py" export --source "$SDK" --deps "$DEPS" --rustc "$RUSTC" --request "$OUT/request.json"
python3 "$TOOLS/reproduce.py" query --request "$OUT/request.json" --response "$OUT/response.jsonl"
python3 "$TOOLS/reproduce.py" encode --source "$SDK" --deps "$DEPS" --rustc "$RUSTC" --response "$OUT/response.jsonl" --output "$OUT/fixtures"
```

Compare all generated files with the six SHA-256 entries in the chosen qualification receipt. The manifest also records row counts, batch counts and the first batch boundary used by the transport tests. The guarded image runs without a network and Docker removes the container after execution. Each SDK phase removes its private compiler and test scratch on exit. The output directory holds the requested reproduction artifacts.
