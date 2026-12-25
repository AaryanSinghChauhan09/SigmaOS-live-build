# SigmaOS-live-build Wiki

`SigmaOS-live-build` is the SigmaOS live ISO & squashfs build orchestrator (`sigmaos-live-build`).

## Implemented Features

- `plan`: Generates `auto/config` and `config/archives/sigmaos.sources` with pinned suites, `Signed-By:` keyrings, and `SOURCE_DATE_EPOCH` (`--dry-run` default, `--apply`, `--json`).
- `validate`: Audits live-build directory compliance.

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`3/3` AAA integration tests passing)
