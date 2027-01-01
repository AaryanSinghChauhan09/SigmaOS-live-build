# SigmaOS-live-build — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS Debian-compatible live ISO & squashfs build orchestrator (lb config, lb build, deb822 package lists)
- **Category / Domain:** `system` (Live Image, Installer, Preseed & First-Run Polish)
- **Primary Language:** `Rust` · **Source Files:** 2 (358 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `live-build`, `lb-config`, `lb-build`, `squashfs-live-iso`
- **Depends On:** `SigmaOS-debootstrap`, `SigmaOS-dpkg-dev`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-live-build-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Debian debian-installer/live-build/mmdebstrap, LMDE/Linux Mint welcome/mintstick/mintlocale, Ubuntu/Pop!_OS HWE & PipeWire, Tails ephemeral /run credentials, MX Linux live persistence.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Integrate directly into SigmaOS-ISO scripts/build_debian_live.sh
- **Test evidence:** cargo test --offline (3 AAA integration tests: dry-run/apply tree creation & validation, floating-suite & traversal rejection, Signed-By deb822 enforcement)
- Declared next milestone: Integrate directly into SigmaOS-ISO scripts/build_debian_live.sh
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
