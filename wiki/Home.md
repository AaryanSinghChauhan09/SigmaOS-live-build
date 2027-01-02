# SigmaOS-live-build

SigmaOS Debian-compatible live ISO & squashfs build orchestrator (lb config, lb build, deb822 package lists)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `live-build`, `lb-config`, `lb-build`, `squashfs-live-iso`
- **Depends on:** `SigmaOS-debootstrap`, `SigmaOS-dpkg-dev`
- **Test evidence:** `cargo test --offline (3 AAA integration tests: dry-run/apply tree creation & validation, floating-suite & traversal rejection, Signed-By deb822 enforcement)`
- **Next milestone:** Integrate directly into SigmaOS-ISO scripts/build_debian_live.sh

## Overview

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

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-live-build)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
