# Checking a telemetry source against a detection

ECSpect helps a detection engineer decide whether a source supplies the fields and relationships a detection requires. A matching field name alone leaves type, release and mapping questions open.

## One operation

The [CLI](crates/ecspect-cli) selects the catalogue inputs and operation. The core evaluates the Nickel definitions, resolves the selected releases and checks the requested relationship. The SDK exposes the same domain model to callers embedding the checks.

```mermaid
flowchart TD
    N[Nickel catalogue] --> C[ECSpect core]
    M[Correspondences] --> C
    C -->|Validated model| S[Embedded SDK]
    C -->|Check result| T[Command line]
```

## State and failure handling

The maintained [catalogue](catalogue) and [correspondences](correspondences) hold the field definitions and mappings. The [core](crates/ecspect-core/src) owns validation. Generated exports are derived views of the selected inputs.

When release compatibility cannot be established, the caller needs to see which constraint failed. The [compatibility implementation](crates/ecspect-core/src/compatibility.rs) defines the checks. The [CLI compatibility tests](crates/ecspect-cli/tests/compatibility_check.rs) check how this decision reaches the user.
