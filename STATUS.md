# SigmaOS-arch — Current Working & Connection Status

## Component

- **Name:** SigmaOS-arch
- **Description:** arch(1)-compatible machine hardware name printer
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; output verified byte-identical against GNU `arch`.

## Contract

- Provides:  arch
- Depends on:
- Interconnect hook: `tools-sigmaos.sh`
