# SigmaOS-live-build

SigmaOS live ISO & squashfs build orchestrator (`sigmaos-live-build`).

## Capabilities

- **Reproducible `auto/config` & `deb822` Synthesis (`plan`):** Enforces pinned suites (rejecting `stable`/`testing`), `Signed-By:` keyrings, `SOURCE_DATE_EPOCH`, `zstd` squashfs compression, and hybrid UEFI/BIOS GRUB configuration.
- **Compliance Validation (`validate`):** Verifies `auto/config` and `config/archives/sigmaos.sources` integrity without `apt-key` or floating suites.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-debootstrap](https://github.com/AaryanSinghChauhan09/SigmaOS-debootstrap) — declared dependency
- [SigmaOS-dpkg-dev](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-dev) — declared dependency
