# OCSF 1.9.0 Rust workspace verification

The private Scaleway migration lab ran the workspace for source `f396bab22c5414689788dae177a6a06076e7a522` in both Cargo profiles. Each recorded selection uses the locked dependencies, all features and the repository's Rust toolchain. The runner enumerated Cargo targets, exercised ordinary tests and doctests, checked the executed names against the listing and ran all-target Clippy. The manifest identifies the raw logs by digest. [Run and toolchain](qualification.json) · [Test identities and outcomes](population.json.gz) · [Terminal archive digests](terminal-archive-digests.json)

| Profile | Cargo targets | Scheduled selections | Passed after reconciliation | Ignored in ordinary selection | Original nonzero selections |
| --- | ---: | ---: | ---: | ---: | ---: |
| debug | 291 | 361 | 1,932 | 54 | 12 |
| release | 291 | 361 | 1,932 | 54 | 12 |

The original nonzero selections retain their first result. Each disposition links the original terminal to the population-verifier correction or to the source-bound replay that supplies its remaining named outcomes. The explicit corpus campaign exercises eligible ignored cases separately. The whole-catalogue custom package replay required a runtime correction to retained profile-name ownership. [Test and verifier corrections](https://github.com/f1b0-gh/ecspect/pull/47) · [Package replay on original and corrected sources](../package-profile-ownership.json) · [Source-bound Antalya fixture correction](https://github.com/f1b0-gh/ecspect/pull/52)

The frozen query conversion suite passed 44 tests and reported two failures in each ordinary profile. Both tests required a query-owner wrapper at the start of the catalogue file. The repaired test follows that operator through later overlays, checks all 35 expanded record and state definitions and compares every traced final definition with its original. [Test correction](https://github.com/f1b0-gh/ecspect/pull/54) · [Debug receipts](query-owner-debug.tar.gz) · [Release receipts](query-owner-release.tar.gz)

Kubernetes terminated the original monolithic OSINT runs for memory exhaustion at 18 GiB in debug and 27 GiB in release. Both containers exited with code 137 before Cargo returned. In each profile, 23 subprocesses ran the original assertions across all 89 frozen group IDs and all 624 indexed contexts. Each context appears exactly once. The terminal manifest preserves the original process, pod, executable and memory evidence. [Debug range receipts](osint-bounded-debug.tar.gz) · [Release range receipts](osint-bounded-release.tar.gz) · [Maintained test isolation](https://github.com/f1b0-gh/ecspect/pull/53)
