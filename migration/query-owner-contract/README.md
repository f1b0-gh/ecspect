# Query owner contract qualification

The query conversion integration test checks the `query-native-owners.ncl` application in 18 state definitions and 17 record definitions. Later catalogue changes nested this application inside additional overlays. The original tests required the import to begin at the first byte of the public entry point and rejected two definitions before completing their comparisons.

The test now observes the input and output of the maintained operator in a temporary catalogue. It independently constructs the expected record by grouping `event.action` and `span.id` and setting `query_info_data.mode` to `value_exact`. It compares the entire expanded operator result and the entire final definition after subsequent overlays. The latter must match the corresponding untouched catalogue entry after the observation is removed.

The original 1.9 release Cargo selection ran all 46 tests. Forty-four passed and the record and state contract tests each reported `explicit query owner wrapper required`. An independent worker reproduced the two failures. The source-specific corrected release harness retained the original 46-test listing and both changed tests passed. A separate frozen native CLI run compared all 35 expanded operator results and final maintained definitions. The attached archive contains the ordinary Cargo output, the two-test replay, the faithful dependency selection and the 35-definition comparison.

[Original 1.9 release receipts](original-release.tgz) · [Frozen source and test commits](source-proofs.json)

## Additional profile receipts

Both original 1.9 workspace profiles passed 44 of 46 ordinary tests and returned Cargo 101 on the same two owner assertions. Their corrected, source-bound harnesses retained the 46-test list and passed both affected names. The 1.10 candidate release profile has the same verified before-and-after results.

[OCSF 1.9.0 debug](original-debug.tgz) · [OCSF 1.9.0 release](original-release.tgz) · [OCSF 1.10.0 candidate release](successor-release.tgz)
