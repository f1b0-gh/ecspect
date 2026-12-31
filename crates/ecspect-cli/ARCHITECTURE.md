# ecspect-cli architecture

A detection engineer needs to check source coverage without embedding the catalogue library. This executable selects a catalogue and runs the requested check.

## Operation and ownership

The CLI parses the operation and release selection, invokes the catalogue implementation and reports the decision. It owns file and console I/O. If the requested inputs violate the contract, the command reports the failure and the caller can correct its selection.

[Entry point](src/main.rs) · [Checks](tests/contract_boundary.rs) · [Package manifest](Cargo.toml)
