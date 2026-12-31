# ecspect-sdk-core architecture

Applications need to validate selected data against ECSpect without launching the CLI. This SDK exposes the validation and bounded publication operations to native callers.

## Operation and ownership

Callers supply the selected dataset and descriptors. The SDK prepares the operation and returns the checked result or its failure. The embedding application owns the surrounding process and destination. Incompatible descriptors prevent the application from using a result as validated data.

[Entry point](src/lib.rs) · [Checks](tests/dataset.rs) · [Package manifest](Cargo.toml)
