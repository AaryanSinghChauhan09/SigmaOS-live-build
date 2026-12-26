#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS live ISO & squashfs build orchestrator (`SigmaOS-live-build`).
//!
//! Provides deterministic `lb config` generation, `deb822` signed-by archive
//! validation, pinned-suite enforcement, `SOURCE_DATE_EPOCH` reproducibility
//! checks, and `--dry-run`/`--apply` live-ISO build planning.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-live-build`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LiveBuildError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Floating suite name (e.g. `stable`, `testing`) is disallowed.
    #[error("floating suite '{0}' is disallowed; use a pinned suite")]
    FloatingSuite(String),

    /// Configuration or validation error.
    #[error("live-build validation error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Supported target architectures.
pub const SUPPORTED_ARCHES: &[&str] = &["amd64", "arm64", "armhf", "riscv64"];

/// Floating suite names rejected for reproducible live builds.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// Live-build configuration model (`lb config`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveBuildConfig {
    /// Pinned distribution suite (e.g. `trixie`).
    pub suite: String,
    /// Target architecture (`amd64`, `arm64`, `riscv64`).
    pub architecture: String,
    /// Reproducible build timestamp (`SOURCE_DATE_EPOCH`).
    pub source_date_epoch: u64,
    /// Archive keyring path for `Signed-By:`.
    pub keyring_path: String,
    /// Archive components (`main`, `non-free-firmware`).
    pub archive_areas: Vec<String>,
    /// Package list entries.
    pub packages: Vec<String>,
}

/// Structured result of a live-build validation or build plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    /// Pinned suite.
    pub suite: String,
    /// Target architecture.
    pub architecture: String,
    /// Reproducible `SOURCE_DATE_EPOCH`.
    pub source_date_epoch: u64,
    /// Ordered build stages.
    pub stages: Vec<String>,
    /// Whether execution was skipped due to `--dry-run`.
    pub dry_run: bool,
}

/// Validate that a path contains no `..` traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), LiveBuildError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(LiveBuildError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate a pinned suite name, rejecting floating suites.
pub fn validate_suite(suite: &str) -> Result<(), LiveBuildError> {
    let trimmed = suite.trim();
    if trimmed.is_empty() {
        return Err(LiveBuildError::Validation("suite cannot be empty".into()));
    }
    if FLOATING_SUITES.contains(&trimmed) {
        return Err(LiveBuildError::FloatingSuite(trimmed.to_string()));
    }
    Ok(())
}

/// Validate a target architecture.
pub fn validate_arch(arch: &str) -> Result<(), LiveBuildError> {
    let trimmed = arch.trim();
    if SUPPORTED_ARCHES.contains(&trimmed) {
        Ok(())
    } else {
        Err(LiveBuildError::Validation(format!(
            "unsupported architecture '{trimmed}'"
        )))
    }
}

/// Render a deterministic `auto/config` script from `LiveBuildConfig`.
pub fn render_auto_config(cfg: &LiveBuildConfig) -> Result<String, LiveBuildError> {
    validate_suite(&cfg.suite)?;
    validate_arch(&cfg.architecture)?;
    if cfg.keyring_path.trim().is_empty() {
        return Err(LiveBuildError::Validation(
            "keyring_path cannot be empty (signed-by required)".into(),
        ));
    }

    let areas = if cfg.archive_areas.is_empty() {
        "main non-free-firmware".to_string()
    } else {
        cfg.archive_areas.join(" ")
    };

    Ok(format!(
        "#!/bin/sh\n\
         set -eu\n\
         export SOURCE_DATE_EPOCH=\"{epoch}\"\n\
         lb config noauto \\\n\
           --distribution \"{suite}\" \\\n\
           --architectures \"{arch}\" \\\n\
           --archive-areas \"{areas}\" \\\n\
           --bootloader-efi grub-efi \\\n\
           --bootloader-bios grub-pc \\\n\
           --chroot-squashfs-compression-type zstd \\\n\
           \"${{@}}\"\n",
        epoch = cfg.source_date_epoch,
        suite = cfg.suite,
        arch = cfg.architecture,
        areas = areas
    ))
}

/// Render a `deb822` `.sources` file enforcing `Signed-By:` (never `apt-key`).
pub fn render_deb822_sources(cfg: &LiveBuildConfig) -> Result<String, LiveBuildError> {
    validate_suite(&cfg.suite)?;
    validate_safe_path(Path::new(&cfg.keyring_path))?;
    if cfg.keyring_path.trim().is_empty() {
        return Err(LiveBuildError::Validation(
            "deb822 sources require Signed-By keyring path".into(),
        ));
    }
    let areas = if cfg.archive_areas.is_empty() {
        "main non-free-firmware".to_string()
    } else {
        cfg.archive_areas.join(" ")
    };

    Ok(format!(
        "Types: deb\n\
         URIs: https://deb.debian.org/debian\n\
         Suites: {suite} {suite}-updates\n\
         Components: {areas}\n\
         Signed-By: {keyring}\n\
         \n\
         Types: deb\n\
         URIs: https://security.debian.org/debian-security\n\
         Suites: {suite}-security\n\
         Components: {areas}\n\
         Signed-By: {keyring}\n",
        suite = cfg.suite,
        areas = areas,
        keyring = cfg.keyring_path
    ))
}

/// Initialize or plan a `live-build` workspace tree.
pub fn init_or_plan_tree(
    root: &Path,
    cfg: &LiveBuildConfig,
    dry_run: bool,
) -> Result<BuildPlan, LiveBuildError> {
    validate_safe_path(root)?;
    let auto_cfg = render_auto_config(cfg)?;
    let deb822 = render_deb822_sources(cfg)?;

    let stages = vec![
        format!("bootstrap {} ({})", cfg.suite, cfg.architecture),
        format!(
            "chroot install {} packages with deb822 Signed-By={}",
            cfg.packages.len(),
            cfg.keyring_path
        ),
        "binary_rootfs squashfs (zstd, deterministic mtime)".into(),
        format!(
            "binary_iso xorriso hybrid UEFI+BIOS (SOURCE_DATE_EPOCH={})",
            cfg.source_date_epoch
        ),
    ];

    if !dry_run {
        fs::create_dir_all(root.join("auto")).map_err(|e| LiveBuildError::Io(e.to_string()))?;
        fs::create_dir_all(root.join("config/archives"))
            .map_err(|e| LiveBuildError::Io(e.to_string()))?;
        fs::create_dir_all(root.join("config/package-lists"))
            .map_err(|e| LiveBuildError::Io(e.to_string()))?;
        fs::write(root.join("auto/config"), auto_cfg)
            .map_err(|e| LiveBuildError::Io(e.to_string()))?;
        fs::write(root.join("config/archives/sigmaos.sources"), deb822)
            .map_err(|e| LiveBuildError::Io(e.to_string()))?;
        if !cfg.packages.is_empty() {
            fs::write(
                root.join("config/package-lists/sigmaos.list.chroot"),
                format!("{}\n", cfg.packages.join("\n")),
            )
            .map_err(|e| LiveBuildError::Io(e.to_string()))?;
        }
    }

    Ok(BuildPlan {
        suite: cfg.suite.clone(),
        architecture: cfg.architecture.clone(),
        source_date_epoch: cfg.source_date_epoch,
        stages,
        dry_run,
    })
}

/// Validate an existing `live-build` workspace directory for compliance.
pub fn validate_tree(root: &Path) -> Result<(), LiveBuildError> {
    validate_safe_path(root)?;
    let auto_cfg = root.join("auto/config");
    if !auto_cfg.is_file() {
        return Err(LiveBuildError::Validation(format!(
            "missing {}",
            auto_cfg.display()
        )));
    }
    let raw_auto = fs::read_to_string(&auto_cfg).map_err(|e| LiveBuildError::Io(e.to_string()))?;
    if !raw_auto.contains("SOURCE_DATE_EPOCH") {
        return Err(LiveBuildError::Validation(
            "auto/config must pin SOURCE_DATE_EPOCH for reproducible builds".into(),
        ));
    }
    for suite in FLOATING_SUITES {
        let dist_flag = format!("--distribution \"{suite}\"");
        let dist_flag_unquoted = format!("--distribution {suite}");
        if raw_auto.contains(&dist_flag) || raw_auto.contains(&dist_flag_unquoted) {
            return Err(LiveBuildError::FloatingSuite((*suite).to_string()));
        }
    }
    let sources = root.join("config/archives/sigmaos.sources");
    if !sources.is_file() {
        return Err(LiveBuildError::Validation(format!(
            "missing {}",
            sources.display()
        )));
    }
    let raw_sources =
        fs::read_to_string(&sources).map_err(|e| LiveBuildError::Io(e.to_string()))?;
    if !raw_sources.contains("Signed-By:") || raw_sources.contains("apt-key") {
        return Err(LiveBuildError::Validation(
            "sources must use Signed-By: and never apt-key".into(),
        ));
    }
    for suite in FLOATING_SUITES {
        let token = format!("Suites: {suite}");
        if raw_sources.contains(&token) {
            return Err(LiveBuildError::FloatingSuite((*suite).to_string()));
        }
    }
    Ok(())
}
