# ecspect-core architecture

Consumers need consistent field identities and mappings across catalogue releases. This library evaluates Nickel sources and constructs a checked catalogue.

## Operation and ownership

The selected sources enter evaluation and become typed catalogue data. Validation checks field identities and the relationships used during conversion. The library owns the in-memory model. Rejected catalogue entries cannot provide a successful mapping for callers.

[Entry point](src/lib.rs) · [Checks](tests/catalogue.rs) · [Package manifest](Cargo.toml)
