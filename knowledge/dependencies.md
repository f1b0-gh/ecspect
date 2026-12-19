# Reconstruction dependency scope

Reuse Nickel 2.2.0, serde/serde_json, sha2 and chrono from the qualified experiment.
Nickel evaluates maintained definitions; serde supplies typed interchange; sha2
identifies immutable plans; chrono validates date values. No network/publisher
dependency is introduced in the first stage. Cargo.lock retains exact resolutions.
Nickel transitively includes serde_yaml; the catalogue does not consume YAML.
Optional backend features are now assembled in the working candidate; their
combined compilation and service qualification remain separate release gates.
The advisory snapshots below retain their dates and scope.

## Common candidate adoption — 2026-11-23

The working tree adopts the previously resolved candidate manifests and lock,
without new resolution or a change to Rust 1.99.1. Arrow array/schema and Parquet
59.3.3 implement the native analytical representation behind `analytics`.
Parquet disables default features and enables `arrow`, `zstd`, and `snap`.
The optional `antalya` feature reuses registry `antalya-rs` 0.1.1 with default
features disabled and `arrow` enabled, plus the existing SHA-256 implementation
for publication receipts. `antalya-tls` adds the client's Rustls TLS feature.
Tokio 1.54.1 is declared with default features disabled; the SDK's direct use
is a dev-dependency (`rt`, `macros`) for its asynchronous adapter tests.
No async server is introduced by this source assembly.

These dependencies supply the user-requested analytics and Antalya integration;
they are not presented as a package-count reduction. The four resolved SDK
profiles contain 149/208/279/331 packages (default/analytics/Antalya/TLS).
Checksums, sources and the 328 registry identities in the full lock match the
reviewed same-day advisory capture. Six inherited advisories on five packages
remained open at the time of this capture.
The adoption proof is `evidence/common-main-adoption/verification.json`.
Combined tests, native-library coverage and standalone packaging remain required.

## Compact candidate observation — 2026-11-24

The complete-lock registry queries from that run
cover all 328 crates.io versions without reusing the prior day's responses. The
same six advisories on five packages remain open. Four dependency contexts are
associated after checking unchanged manifests, lock and toolchain. This does
not qualify native libraries, affected API reachability or consumer behavior.
The fresh published Nickel parent check still does not provide a compatible
version bump that removes the two memory-safety findings. No dependency change,
exception or security approval was introduced.

## Advisory snapshot — 2026-11-19

OSV queried all 138 resolved registry packages. The compressed query/results and
full advisory texts are retained under `evidence/dependency-advisor*.json.gz`.
Affected paths include transitive Nickel dependencies: bitmaps 3.2.1
(RUSTSEC-2025-0167 invalid values, RUSTSEC-2026-0247 unmaintained),
imbl-sized-chunks (RUSTSEC-2026-0292 panic/drop unsoundness; fix starts at 0.2.0),
paste and unsafe-libyaml (unmaintained). Direct chrono 0.4.45 is reported
unmaintained (RUSTSEC-2026-0543). This is **not a clean dependency qualification**.
An upstream-compatible Nickel dependency update and date-library decision remain
release work; no assertion disabling or silent fork is used to conceal them.

The prior site packages used Astrok's exact Astro 7.4.2 peer. npm reported advisories
GHSA-mh32-jxcr-mh9f (dynamic tag attribute injection) and GHSA-r3h5-4585-7x3w
(Node image endpoint). This static preview has neither dynamic tag names nor a
Node adapter/image endpoint. The publication migration below replaces this
version; the Rust findings above are unaffected.

Site-only development dependencies reuse Astrok versions: Playwright 1.64.1 for browser checks, @astrojs/check 0.9.12 and TypeScript 6.0.3 for type checks. They do not enter the Rust runtime or deployed static pages.

## Astrok and Node.js update — 2026-12-19

The site now requires Node.js 26 and pins `@astrokjs/astro`, `@astrokjs/okf`
and `@astrokjs/theme` to `0.2.0-beta.1` from npm. The Astro and OKF packages
now depend directly on `parse5` 7.3.0, already in the lockfile. Astro 7.4.13
and all other package versions are unchanged.

`npm audit --package-lock-only` reported six moderate findings involving
`css-what` and `semver` both before and after the update.

## Published Astrok packages — 2026-11-21

Replace the three local `@astrok` archives with npm `@astrokjs/astro`,
`@astrokjs/okf` and `@astrokjs/theme` 0.1.0-beta.1. These retain the existing
OKF publishing, parsing and theme responsibilities; no new application feature
or Rust dependency is introduced. Upstream is https://github.com/f1b0-gh/astrok.
The published Astro peer requires ^7.4.13, so Astro moves from 7.4.2 to 7.4.13
and markdown-remark from 7.3.4 to the upstream installation version 7.3.9.
Node remains 24. Optional Starlight/Solid peers are not activated.

`evidence/site-publication/` retains registry metadata, exact before/after
package/source inventories and npm audit responses. The candidate audit returns
zero reported vulnerabilities, including the two formerly reported Astro
advisories. This is npm advisory coverage, not a guarantee of security or an
independent audit of every native binary. The registry provides no global
advisory database revision; response digests and retrieval time are retained.

This is not a dependency reduction: lockfile package locations increase from
465 to 493, distinct package versions from 462 to 486, and multiversion families
from 17 to 35 (excess versions 17 to 39). Astro 7.4.13 requires Rolldown ~1.3.2
while Vite 8.3.8 requires ~1.2.18, including their platform bindings and WASM
dependencies. Their latest published releases still have these incompatible
bounds. No override, fork or platform omission conceals them. Exact parents
are in `rolldown-parents.json`; inherited divergences remain visible in the
full inventory. ECSpect site maintainers must reassess upstream alignment by
2026-12-21 or before release, whichever comes first. This recorded debt is not
an assertion that the final dependency non-regression gate has passed.

## Exact numeric boundary

Add num-bigint 0.4.8 (default features disabled; std only) for exact decimal
coefficient/scale arithmetic, preserving the historical independently tested
numeric contract. No JSON Schema engine is introduced. serde_json raw_value
preserves original JSON numeric tokens; float_roundtrip prevents an additional
reader rounding step for finite target representations. arbitrary_precision is
not enabled: its private visitor protocol must not reinterpret user object keys.
The targeted OSV query for num-bigint 0.4.8 returned no advisories on 2026-11-19;
this does not clear the other open dependency findings above.

## Native lexical constraints

Declare regex 1.13.2 directly, reusing the exact already-resolved Nickel transitive
version/features. Its linear matching engine checks compiled catalogue patterns;
no arbitrary regex is evaluated by Nickel for an event. ECMA-to-Rust pattern
translation is a migration-only step using the historical converter. The normal
build/runtime does not depend on jsonschema, jsonschema-regex or fancy-regex.
The targeted OSV query returned no regex 1.13.2 advisories on 2026-11-19.

## Native package metadata

Declare nickel-lang-parser =0.3.0 directly to inspect the actual Nickel token
stream before evaluating plan/package metadata. This rejects imports, including
unused expressions and interpolations, without treating comment/string text as
executable syntax. The version was already resolved through Nickel 2.2.0.
Before/after Cargo metadata confirms no added or removed package/version and no
resolved feature changes. This is not a new clean advisory assessment; the
existing Nickel dependency findings remain open. The same parser now checks all
retained `.ncl` payload ASTs and their local import graph, including annotations,
patterns and unevaluated terms. This rejects missing/external/non-Nickel imports
and cycles before payload evaluation. AST traversal limits apply after parsing;
trusted input is still required. Composition admission is a separate native
control; its verification/replay and full milestone qualification remain work.

## Atomic package publication — 2026-11-20

Add `rustix =1.1.6` only for Linux, with default features disabled and `std,fs`.
The required operation is a safe `renameat_with(..., RenameFlags::NOREPLACE)`:
`std::fs::rename` can replace an empty destination created concurrently, so a
check before that call cannot implement the package publication contract.
No runtime unsafe code or shell subprocess is introduced. Other platforms remain
unqualified for this publication operation; source capture is a separate API.

Cargo metadata adds rustix 1.1.6, linux-raw-sys 0.12.1 and errno 0.3.15 without
changing existing package versions. The resolved graph additionally enables
bitflags `std` and Windows networking/diagnostic features in windows-sys via
rustix's transitive target declarations; this is not a Windows runtime qualification.
Exact before/after metadata and feature deltas are retained in the active package
run (`composition-dependency-delta.json`). The targeted OSV batch query returned
no advisories for those three added versions (`composition-dependency-osv.json`).
The pre-existing Nickel/chrono/site findings above remain open.
