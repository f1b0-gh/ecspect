# OCSF 1.10.0 Rust workspace verification

The private Scaleway migration lab ran the workspace for source `e4c4576e52ce6e043906ded328a30153d7dadf76` in both Cargo profiles. Each recorded selection uses the locked dependencies, all features and the repository's Rust toolchain. The runner enumerated Cargo targets, exercised ordinary tests and doctests, checked the executed names against the listing and ran all-target Clippy. The manifest identifies the raw logs by digest. [Run and toolchain](qualification.json) · [Test identities and outcomes](population.json.gz) · [Terminal archive digests](terminal-archive-digests.json)

| Profile | Cargo targets | Scheduled selections | Passed after reconciliation | Ignored in ordinary selection | Original nonzero selections |
| --- | ---: | ---: | ---: | ---: | ---: |
| debug | 297 | 369 | 1,962 | 55 | 3 |
| release | 297 | 369 | 1,962 | 55 | 3 |

The enrolled workers ran 73 debug selections assigned to other pods. The original dispatcher held the selection lock until it received the executing worker’s Cargo output. Each receipt identifies both pods, the original logs and the executable hash. [Worker handoff receipts](worker-handoffs-debug.tar.gz)

The debug worker archive also preserves the interrupted supplementary Cargo listing. The original worker ran the email-header suite after a website reservation interrupted its supplementary Cargo listing. The eight-case library group kept its earlier memory-guard log alongside its complete ordinary run. Only the complete selections contribute test outcomes.

The debug Cargo run on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned 101 for `native_antalya_read_owner`. One case passed and eight refused the original Arrow fixtures with `Content(Coverage)`. All nine passed when the unchanged Rust tests used the six fixture files from `879a146076ca62463ef86e69ed50df4badb2d844`. The population table includes those nine replayed outcomes. [Fixture archives and reproduction procedure](https://github.com/f1b0-gh/ecspect/pull/52)

The debug query conversion suite on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned 101. Forty-four tests passed. The records and states owner tests both required an import at the start of the catalogue file. On `dcb1de64f81c499cccad2cad9f503a8d7977a71f`, those two tests checked the complete expanded declarations and passed against the original Cargo-selected libraries. The table counts the 44 original passes and the two corrected results. [Ordinary and corrected terminal receipts](query-owner-debug.tar.gz) · [Test correction](https://github.com/f1b0-gh/ecspect/pull/54)

The frozen debug OSINT test on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned Cargo 101 after the resource guard sent SIGTERM at 11.88 GiB of its 13 GiB cgroup limit. Twenty-three separate subprocesses exercised the four-group batches and final singleton with the original assertions and Cargo-selected dependencies. All 89 registrations and 624 contexts passed. The table counts the single libtest identity once. [Original and bounded receipts](osint-bounded-debug.tar.gz) · [Maintained Cargo verification](../osint-qualification/qualification.json) · [Test correction](https://github.com/f1b0-gh/ecspect/pull/53)

The enrolled workers ran 61 release selections assigned to other pods. The original dispatcher held the selection lock until it received the executing worker’s Cargo output. Each receipt identifies both pods, the original logs and the executable hash. [Worker handoff receipts](worker-handoffs-release.tar.gz)

The release Cargo run on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned 101 for `native_antalya_read_owner`. One case passed and eight refused the original Arrow fixtures with `Content(Coverage)`. All nine passed when the unchanged Rust tests used the six fixture files from `879a146076ca62463ef86e69ed50df4badb2d844`. The population table includes those nine replayed outcomes. [Fixture archives and reproduction procedure](https://github.com/f1b0-gh/ecspect/pull/52)

The release query conversion suite on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned 101. Forty-four tests passed. The records and states owner tests both required an import at the start of the catalogue file. On `dcb1de64f81c499cccad2cad9f503a8d7977a71f`, those two tests checked the complete expanded declarations and passed against the original Cargo-selected libraries. The table counts the 44 original passes and the two corrected results. [Ordinary and corrected terminal receipts](query-owner-release.tar.gz) · [Test correction](https://github.com/f1b0-gh/ecspect/pull/54)

The frozen release OSINT test on `e4c4576e52ce6e043906ded328a30153d7dadf76` returned Cargo 101 after the resource guard sent SIGTERM at 11.90 GiB of its 13 GiB cgroup limit. Twenty-three separate subprocesses exercised the four-group batches and final singleton with the original assertions and Cargo-selected dependencies. All 89 registrations and 624 contexts passed. The table counts the single libtest identity once. [Original and bounded receipts](osint-bounded-release.tar.gz) · [Maintained Cargo verification](../osint-qualification/qualification.json) · [Test correction](https://github.com/f1b0-gh/ecspect/pull/53)

The ordinary debug proxy test returned zero after all 23 cases in 8,052.334 seconds. The same process continued through a temporary cgroup increase from 13 to 15 GiB. The 13 GiB limit was restored after the genuine terminal. Per-case memory sampling began after the first 9 cases had already passed. [Original Cargo archive](debug-proxy-ordinary.tgz) · [Memory summary](debug-proxy-memory.json) · [Observed samples](debug-proxy-memory-samples.jsonl)

The original workers stopped 3 earlier debug attempts and 7 earlier release attempts at resource guards. The archive maps each partial attempt to the final ordinary selection. Only the final selections contribute to the table. [Resource-guarded attempts](resource-guarded-attempts.tar.gz)
