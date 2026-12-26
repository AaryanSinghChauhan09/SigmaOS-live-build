use std::fs;
use std::path::Path;

use sigmaos_live_build_lib::{
    init_or_plan_tree, render_deb822_sources, validate_safe_path, validate_tree, LiveBuildConfig,
    LiveBuildError,
};

fn sample_config() -> LiveBuildConfig {
    LiveBuildConfig {
        suite: "trixie".into(),
        architecture: "amd64".into(),
        source_date_epoch: 1_735_000_000,
        keyring_path: "/usr/share/keyrings/debian-archive-keyring.gpg".into(),
        archive_areas: vec!["main".into(), "non-free-firmware".into()],
        packages: vec!["pipewire".into(), "wireplumber".into()],
    }
}

#[test]
fn init_dry_run_and_apply_validates_tree() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_live_build_tree_test");
    let _ = fs::remove_dir_all(&root);
    let cfg = sample_config();

    // Act
    let dry = init_or_plan_tree(&root, &cfg, true).expect("dry plan succeeds");
    let exists_dry = root.exists();
    let applied = init_or_plan_tree(&root, &cfg, false).expect("apply succeeds");
    let validation = validate_tree(&root);
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert!(dry.dry_run);
    assert!(!exists_dry);
    assert!(!applied.dry_run);
    assert_eq!(applied.stages.len(), 4);
    assert!(validation.is_ok());
}

#[test]
fn rejects_floating_suites_and_path_traversal() {
    // Arrange
    let mut cfg = sample_config();
    cfg.suite = "stable".into();
    let bad = Path::new("../bad-root");

    // Act
    let suite_err = render_deb822_sources(&cfg).expect_err("floating suite must fail");
    let trav_err = validate_safe_path(bad).expect_err("traversal must fail");

    // Assert
    assert_eq!(suite_err, LiveBuildError::FloatingSuite("stable".into()));
    assert!(matches!(trav_err, LiveBuildError::UnsafePath(_)));
}

#[test]
fn validate_tree_rejects_missing_signed_by() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_live_build_bad_sources");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("auto")).expect("create auto");
    fs::create_dir_all(root.join("config/archives")).expect("create archives");
    fs::write(root.join("auto/config"), "#!/bin/sh\n").expect("write config");
    fs::write(
        root.join("config/archives/sigmaos.sources"),
        "Types: deb\nSuites: trixie\n",
    )
    .expect("write invalid sources");

    // Act
    let err = validate_tree(&root).expect_err("missing Signed-By must fail");
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert!(matches!(err, LiveBuildError::Validation(_)));
}

#[test]
fn deb822_includes_security_pocket_and_supports_armhf() {
    // Arrange
    let mut cfg = sample_config();
    cfg.architecture = "armhf".into();

    // Act
    let sources = render_deb822_sources(&cfg).expect("armhf + security stanza");

    // Assert
    assert!(sources.contains("Suites: trixie trixie-updates"));
    assert!(sources.contains("Suites: trixie-security"));
    assert!(sources.contains("URIs: https://security.debian.org/debian-security"));
    assert!(sources.contains("Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg"));
}
