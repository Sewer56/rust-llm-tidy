//! Isolated subprocess checks for explicit Cargo project-discovery permission.

use rust_llm_tidy::{RunOptions, config, run};
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{self, Command};

/// Act as a Cargo sentinel, isolated library caller, or parent test harness.
fn main() {
    if env::args().nth(1).as_deref() == Some("metadata") {
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(env::var_os("TIDY_DISCOVERY_SENTINEL").unwrap())
            .unwrap();
        writeln!(log, "metadata").unwrap();
        process::exit(1);
    }

    if env::var_os("TIDY_DISCOVERY_PROBE").is_some() {
        discovery_probe();
    } else {
        discovery_should_require_permission_and_enabled_visibility();
        println!("Cargo discovery permission scenarios passed");
    }
}

/// Exercise library discovery without mutating the parent test environment.
fn discovery_probe() {
    let mode = env::var("TIDY_DISCOVERY_PROBE").unwrap();
    let source = PathBuf::from(env::var_os("TIDY_DISCOVERY_SOURCE").unwrap());
    let config_path = source.parent().unwrap().join("excluded.yml");
    let compiled =
        (mode == "config_excluded").then(|| config::load_and_compile(&config_path).unwrap());
    let excluded = mode == "excluded" || mode == "allowed_excluded";
    let options = RunOptions {
        paths: vec![source.with_file_name("other.rs"), source],
        all_lines: true,
        cargo_discovery: mode.starts_with("allowed") || mode == "config_excluded",
        exclude: if excluded {
            vec!["vis".into()]
        } else {
            Vec::new()
        },
        ..RunOptions::default()
    };

    let report = run(&options, compiled.as_ref()).unwrap();

    if !report.warnings.is_empty() {
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.contains("crate-aware vis unavailable")
                    || warning.contains("rust crate index unavailable"))
        );
    }
}

/// Run each permission/selection scenario with an isolated environment.
fn discovery_should_require_permission_and_enabled_visibility() {
    // Arrange
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("Cargo.toml"),
        "[package]\nname = 'fixture'\nversion = '0.1.0'\n",
    )
    .unwrap();
    let source = directory.path().join("input.rs");
    fs::write(&source, "fn main() {}\n").unwrap();
    fs::write(directory.path().join("other.rs"), "fn helper() {}\n").unwrap();
    fs::write(
        directory.path().join("excluded.yml"),
        "exclude:\n  - rules: [vis]\n",
    )
    .unwrap();
    let sentinel = directory.path().join("cargo-sentinel");

    // Both files share one manifest. Visibility runs before edits, MOD004 after.
    for (mode, expected_calls) in [
        ("default", 0),
        ("excluded", 0),
        ("allowed", 2),
        ("allowed_excluded", 1),
        ("config_excluded", 1),
    ] {
        // Act
        fs::write(&sentinel, "").unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .env("TIDY_DISCOVERY_PROBE", mode)
            .env("TIDY_DISCOVERY_SOURCE", &source)
            .env("TIDY_DISCOVERY_SENTINEL", &sentinel)
            .env("CARGO", env::current_exe().unwrap())
            .output()
            .unwrap();

        // Assert
        assert!(
            output.status.success(),
            "{mode}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let calls = fs::read_to_string(&sentinel).unwrap();
        assert_eq!(calls.lines().count(), expected_calls, "{mode}");
    }
}
