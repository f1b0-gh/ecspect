# OCSF 1.9 historical correspondence review

The native publication from commit `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f` contains 42 historical review rows, numbered 11855–11896, distributed over 22 original declarations. The reference Nickel SHA-256 is `b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee`. The table extracts in `1.9.0.json` and `1.9.0.csv` preserve the original source paths, target expressions, group pointers, diagnostics and proof status. `groups.json` retains the historical groups and their original declarations.

The release-specific `policy.ncl` records 21 scoped native replacements, five historical normalization assertions and 16 decisions with at least one open binding. Ten of those 16 decisions also supply positive evidence for part of the original claim. Together the decisions cite 62 distinct native mapping rows. Each replacement identifies its release, authenticated source class, actual nested source, canonical attribute, complete source-definition digest, registered declaration and rule digest, and the typed target field. Compound proofs check the converter branch and emitted occurrence markers. The historical rows retain their original status.

The independent check on `9cf38196ffbdad5c16266f31499387954047e9f4` reconciled the final 1.9 archive with the original `12276e4c` archive. All 42 decisions, 22 historical groups and 64 positive citations retained their identities, including the 62 distinct native row IDs. Both structural CSVs have SHA-256 `d10c31a2e1fc843ec03e0dc636d8b5c29a289c1dafaa6775f9a391ac056e6830`. The final audit covers 2,588 declarations in 647 batches. The paired receipt records both archive hashes, the catalogue and source identities, the qualified replacements and the remaining bindings. [Verified 1.9 audits](verified-audits.json)

| Historical rows | Scope and evidence |
| --- | --- |
| 11855–11869 | The cloud inventory database and table have separate source-owned records. The bucket has an explicit same-occurrence role. The high-level and cloud entity classifications still require their own owner-qualified branches. Patch device OS text, source service-pack values and article UID/URL have registered routes. Compliance-remediation article timespans retain milliseconds, seven separate duration components and both endpoints. Patch State's own article timespan is an open branch. |
| 11870–11874 | These assertions describe a converter-generated field, reason, source name, value or label. The historical source supplies no specific normalized input or converter branch. |
| 11875–11881 | The policy payload and the six application protocols have real release-specific conversions. The protocol routes consume the reported application protocol value. |
| 11882–11886 | Compliance Finding supports top-level reported resources and linked remediation articles. Its pinned Compliance object separately declares checks, assessments, check resources, assessment policies, references and standards. The latter relationships need owner-specific native conversion. |
| 11887–11891 | The registered Account Change malware projection emits a software occurrence with `type = Malware` and the malware role. Its input requires classifications and a reported name or UID. OSINT file UID and numeric UID and the qualified process/parent identity rules have positive proof. Indexed OSINT file extended attributes still need an owner-preserving representation. |
| 11892–11896 | User Query emits the inventory subject and its reported UID/name. The directory manager, inverse supervision relation, user phone, forwarding address and selected LDAP cost centre remain open in that inventory role. The network proxy has its own registered occurrence constructor. |

A complete baseline plus candidate comparison can be reproduced with the public archives, their publication receipts and the ECSpect CLI. The expected digest for the original archive is built into the verifier. Supply the trusted candidate audit archive digest and its compiler source commit.

```sh
python3 migration/ocsf-1.9.0/historical-review/verify.py \
  --binary "$ECSPECT_CLI" \
  --baseline "$BASELINE_1_9_AUDIT" \
  --candidate "$CANDIDATE_1_9_AUDIT" \
  --candidate-sha256 "$CANDIDATE_AUDIT_SHA256" \
  --candidate-commit "$CANDIDATE_SOURCE_COMMIT" \
  --output "$RESULT"
python3 -m unittest discover -s migration/ocsf-1.9.0/historical-review -v
```

The 25 concrete target paths named by open branches have separately checked authorities. Thirteen catalogue object definitions supply the native field roles and local member definitions, the pinned ECS 9.5.0 reference supplies seven reused field types, and the complete native audit proves the two object containers. [Target authorities](open-targets.ncl)

The verifier authenticates the native publication and all structural, group and class CSV rows through the shared audit reader. It checks every cell of the original 42 CSV rows, checks the historical group declarations, resolves the native rules through the real 1.9 registry and compares the cited source definitions with the compiled reference. A new certified native row under an open source branch triggers a new review. The output preserves each historical identity alongside the native row IDs, release and rule pins, and exact unresolved sources and target paths. Omit the three candidate arguments for a baseline-only readback.
