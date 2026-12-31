# ECSpect Nickel reconstruction

This is the staging repository for the user-authorized ECSpect replacement.
Read knowledge/spec.okf.md before changes; it records the project purpose and
required scope. It is a specification, not a claim that all delivery gates pass.
Use UPGRADING.md for a new OCSF release and upgradeplan.md for the worked 1.9.0 to 1.10.0 upgrade.
Nickel alone is maintained catalogue truth; YAML/JSON Schema are optional exports.
Rust 1.101.0, Arrow/Parquet 59.3.3. No unsafe, unwrap, expect or panic in runtime code.
Runtime/build must never depend on ecspect-old or the pipeline experiment.
Keep legacy comparisons in migration tooling, separate from distributed crates.
Retain all correspondence provenance and distinguish structural from semantic proof.
Use explicit package formatting; clean only owned inactive scratch under /tmp/ecspect.
Use temporary directories that clean up on exit. After sealing a grouped
candidate, remove superseded scratch views once their reconstruction inputs
are verified and no running process uses them. Check for leftovers before
reporting the work.
Do not read or import docs/archive. Do not claim full parity before its gates pass.

## Shared skills

Use [skills-dev](https://github.com/f1b0-gh/skills-dev) for relevant work:
`skills/rust-discipline/SKILL.md` for Rust policy, `skills/rust-skills/` for
selected Rust references, and `skills/clickhouse-sql/SKILL.md` for ClickHouse.
Read these in the shared repository or an installed copy; project contracts,
dependency constraints and validation commands take precedence over examples.
Keep maintained instructions and documentation in English.

## Antislop

Before completing code changes, run the pinned Antislop tool and policy from
`~/codex/lo` (`scripts/check-antislop.py` and `config/antislop.json`).
Scan the changed source and tests; adapt file selection to this repository.
Review findings in context, fix relevant issues, and explain false positives.
Report an unavailable tool or an unfinished scan instead of claiming a pass.


## Review user documentation

Identify the product that was actually delivered. Verify CSV releases against their manifest and source commit, and verify catalogue sites against the matching published site. Describe the CLI and SDK using their own distribution channel. Keep executable plans, qualification evidence and historical rollback contracts. Keep planning notes in contributor workspaces, outside the user site, guides and release archives. Retain the procedures and evidence that explain current behavior.
