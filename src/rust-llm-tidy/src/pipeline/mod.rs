//! Coordinate transformations and linting.
//!
//! - [`run`] processes files with optional project discovery.
//! - [`tidy_source`] processes a standalone buffer without I/O.

use crate::config::{self, CompiledConfig, FilePolicy, PostProcessStep};
use crate::input as paths;
use crate::languages::registry as langs;
use crate::project::csharp::CSharpIndex;
use crate::reporting::{FileReport, PostProcessFailure, RunReport};
use crate::rules::registry as check;
pub use buffer::tidy_source;
pub use files::file_io;
use rayon::prelude::*;
pub use run_options::RunOptions;
pub use source_options::SourceOptions;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod buffer;
mod changes;
mod file_execution;
mod files;
mod lint_context;
#[cfg(test)]
mod lint_context_tests;
mod run_options;
mod sole_caller;
mod source_options;

impl FileReport {
    /// Stop this file after an execution failure, retaining earlier changes.
    fn fail(&mut self, error: &anyhow::Error) {
        self.failure = Some(format!("{error:?}"));
        self.processed = false;
    }
}

/// Process selected files using explicit write and subprocess permissions.
///
/// Returns partial results when individual files or configured subprocesses
/// fail; inspect [`RunReport::ensure_success`] after consuming the report.
/// Configuration discovery is explicit through [`crate::config`].
///
/// TEXT007 defaults to AI reminder severity and changed-line reporting,
/// which requires Git permission in [`RunOptions`].
/// `passive_narration.enable: false` disables it unless explicitly included.
///
/// TEXT010 reports one file-context AI reminder for likely documentation, so it
/// needs `run` and never fires from [`tidy_source`].
///
/// File previews leave each pass reading the original disk source; see
/// [`tidy_source`] for final-buffer linting.
///
/// Cargo project discovery requires `options.cargo_discovery`;
/// otherwise Rust visibility uses standalone facts and MOD004 skips
/// its crate facts.
///
/// # Arguments
///
/// - `options`: inputs, selections, and explicit execution permissions
/// - `config`: loaded configuration, or language defaults when absent
///
/// # Returns
///
/// A [`RunReport`] with per-file reports, warnings, and subprocess
/// failures; partial when individual files or subprocesses fail.
///
/// # Example
///
/// ```rust
/// use rust_llm_tidy::{RunOptions, run};
///
/// let directory = tempfile::tempdir()?;
/// let path = directory.path().join("input.rs");
/// std::fs::write(&path, "pub fn load() {}\n")?;
/// let options = RunOptions {
///     paths: vec![path],
///     include: vec!["DOC001".into()],
///     ..RunOptions::default()
/// };
/// let report = run(&options, None)?;
/// assert_eq!(report.error_count(), 1);
/// assert_eq!(report.files[0].diagnostics[0].code, "DOC001");
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// Failures use [`anyhow::Error`] with the failing operation's context.
///
/// - Unknown rule selection: an included or excluded name is not registered
/// - Malformed extension: an extra extension cannot match a file suffix
/// - Input discovery failure: a selected path is missing, unreadable, or Git
///   lookup fails
/// - Project discovery failure: traversing a C# source directory fails
///
/// Changed-line reporting failures:
///
/// - Explicit baseline failure: the reference or HEAD cannot resolve locally,
///   or their merge-base is unavailable, even when no inputs are selected
/// - Snapshot failure: a scoped input or baseline cannot be read as bounded
///   UTF-8 source, or Git output exceeds the collection limits in
///   [`crate::input::changed_lines`]
///
/// # Remarks
///
/// Path selection excludes license documents by default; set
/// `exclude_license_documents: false` to disable the filter. See
/// [`crate::input`] for filename matching.
pub fn run(options: &RunOptions, config: Option<&CompiledConfig>) -> anyhow::Result<RunReport> {
    validate_selection(&options.include, &options.exclude, &options.extensions)?;

    let allowed = langs::allowed_extensions(config, &options.extensions);
    let discovery = [PathBuf::from(".")];
    let inputs = if options.paths.is_empty() && options.diff_base.is_some() {
        discovery.as_slice()
    } else {
        &options.paths
    };

    let paths = dedup_inputs(paths::resolve_inputs(
        inputs,
        options.git_changed,
        &allowed,
        config.is_none_or(CompiledConfig::exclude_license_documents),
    )?);
    let mut report = RunReport::default();
    let included: Option<HashSet<String>> =
        (!options.include.is_empty()).then(|| options.include.iter().cloned().collect());
    let disabled: HashSet<String> = options.exclude.iter().cloned().collect();

    // Recheck path policies after edits: atomic writes can replace symlinks.
    let policy_for = |path: &Path| effective_policy(path, config, included.as_ref(), &disabled);
    let mut context = lint_context::LintContext::new(config, options.all_lines);
    context.classify_documentation(&paths);
    report.warnings = context.capture(&paths, options, &policy_for)?;
    if paths.is_empty() {
        return Ok(report);
    }

    // Discover projects before editing so setup errors never leave a partial run.
    let visibility = resolve_visibility(&paths, options, &policy_for, &mut report.warnings);
    let parallel = should_parallelize(&paths);
    let can_lint = lints_may_run(included.as_ref(), &disabled);
    let has_csharp = can_lint
        && paths
            .iter()
            .any(|path| paths::ext_in(path.extension().and_then(|e| e.to_str()), &["cs"]));
    let mut csharp = has_csharp.then(|| CSharpIndex::build(&paths)).transpose()?;

    // Preserve input order in both execution modes.
    let mutate = |path: &PathBuf| {
        let mut file = FileReport {
            path: path.clone(),
            ..FileReport::default()
        };
        let policy = policy_for(path);
        if let Err(error) = file_execution::mutate(
            &mut file,
            &policy,
            visibility.as_ref(),
            !options.apply,
            &context,
        ) {
            file.fail(&error);
        }

        file
    };

    report.files = if parallel {
        paths.par_iter().map(mutate).collect()
    } else {
        paths.iter().map(mutate).collect()
    };

    // All mutations must finish before a lint reads facts from another file.
    if can_lint {
        if let Some(index) = &mut csharp {
            index.refresh(&paths);
        }

        let rust_callers = (options.cargo_discovery
            && sole_caller::selected(&paths, "rs", &policy_for))
        .then(|| sole_caller::rust(&paths, &mut report.warnings));
        let csharp_callers = csharp
            .as_ref()
            .filter(|_| sole_caller::selected(&paths, "cs", &policy_for))
            .map(sole_caller::csharp);
        let lint = |file: &mut FileReport| {
            if file.failure.is_some() {
                return;
            }

            let policy = policy_for(&file.path);
            file_execution::lint(
                file,
                &policy,
                &context,
                csharp.as_ref(),
                rust_callers.as_ref(),
                csharp_callers.as_ref(),
            );
        };

        if parallel {
            report.files.par_iter_mut().for_each(lint);
        } else {
            report.files.iter_mut().for_each(lint);
        }
    }

    collect_file_warnings(&mut report);

    if options.apply
        && options.post_process
        && let Some(config) = config
    {
        let processed = files::post_process_inputs(&mut report, context.rules());
        report.post_process_failures = run_post_process(config.post_process_steps(), &processed);
    }

    Ok(report)
}

/// Validate explicit selection before allocating per-file processing state.
pub(crate) fn validate_selection(
    include: &[String],
    exclude: &[String],
    extensions: &[String],
) -> anyhow::Result<()> {
    let valid = config::known_rules();
    for name in include.iter().chain(exclude) {
        if !valid.contains(&name.as_str()) {
            anyhow::bail!(
                "unknown op/rule `{name}` in --include/--exclude; valid: {}",
                valid.join(", ")
            );
        }
    }

    for ext in extensions {
        langs::validate_extension(ext)?;
    }

    Ok(())
}

/// Use Rayon for multiple files at 600 KiB of weighted work (5 KiB of Rust).
/// The 120× weight includes per-file parsing costs, calibrated on 26 workloads.
pub(crate) fn should_parallelize(paths: &[PathBuf]) -> bool {
    if paths.len() < 2 {
        return false;
    }

    let mut score = 0u64;
    for path in paths {
        let ext = path.extension().and_then(|e| e.to_str());
        let weight = if paths::ext_in(ext, &["rs"]) { 120 } else { 1 };
        let bytes = path.metadata().map_or(0, |m| m.len());
        score = score.saturating_add(bytes.saturating_mul(weight));
        if score >= 600 * 1024 {
            return true;
        }
    }

    false
}

/// Collapse path aliases before dispatch.
///
/// The input resolver dedups literal paths only. Aliases (`.` vs
/// `./src`, symlinks, hardlinks) would otherwise run twice and emit
/// duplicate records.
///
/// Each inode keeps its first spelling, so displayed paths and output
/// order are unchanged.
fn dedup_inputs(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut by_path: HashSet<PathBuf> = HashSet::new();
    #[cfg(unix)]
    let mut by_inode: HashSet<(u64, u64)> = HashSet::new();

    paths
        .into_iter()
        .filter(|p| {
            let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
            if !by_path.insert(canon) {
                return false;
            }

            #[cfg(unix)]
            use std::os::unix::fs::MetadataExt;
            #[cfg(unix)]
            {
                match std::fs::metadata(p) {
                    Ok(m) => by_inode.insert((m.dev(), m.ino())),
                    Err(_) => true, // unstat-able; path key already accepted it
                }
            }

            #[cfg(not(unix))]
            {
                true
            }
        })
        .collect()
}

/// Resolve configuration and explicit selections before discovery or execution.
fn effective_policy(
    path: &Path,
    config: Option<&CompiledConfig>,
    included: Option<&HashSet<String>>,
    disabled: &HashSet<String>,
) -> FilePolicy {
    let mut policy = config
        .map(|config| config.policy_for(path))
        .unwrap_or_default();
    if policy.skip {
        return policy;
    }

    if let Some(included) = included {
        policy.enabled = Some(included.clone());
        policy.disabled.clear();
    }

    policy.disabled.extend(disabled.iter().cloned());
    if let Some(enabled) = &mut policy.enabled {
        enabled.retain(|rule| !disabled.contains(rule));
    }

    policy
}

/// Resolve the crate-aware visibility context from the eligible Rust inputs.
///
/// Returns `None` when cargo discovery is off or no input selects `vis`, so
/// processing falls back to standalone narrowing facts.
fn resolve_visibility(
    paths: &[PathBuf],
    options: &RunOptions,
    policy_for: &impl Fn(&Path) -> FilePolicy,
    warnings: &mut Vec<String>,
) -> Option<files::VisContext> {
    if !options.cargo_discovery {
        return None;
    }

    let profile = langs::profile_for("rs");
    for path in paths {
        if !paths::ext_in(path.extension().and_then(|ext| ext.to_str()), &["rs"]) {
            continue;
        }

        let policy = policy_for(path);
        if !policy.skip && profile.op_enabled("vis", &policy.enabled, &policy.disabled) {
            return files::resolve_vis_context(path, warnings);
        }
    }

    None
}

/// Fold each file's phase warnings into the report, prefixed by its path.
fn collect_file_warnings(report: &mut RunReport) {
    for file in &report.files {
        report.warnings.extend(
            file.warnings
                .iter()
                .map(|warning| format!("{}: {warning}", file.path.display())),
        );
    }
}

/// Execute configured commands only for eligible files, without invoking a
/// shell.
fn run_post_process(steps: &[PostProcessStep], files: &[&Path]) -> Vec<PostProcessFailure> {
    let mut failures = Vec::new();
    for step in steps {
        let exts: Vec<_> = step.extensions.iter().map(String::as_str).collect();
        for &file in files {
            if !exts.is_empty()
                && !paths::ext_in(file.extension().and_then(|ext| ext.to_str()), &exts)
            {
                continue;
            }

            let output = std::process::Command::new(&step.command)
                .args(&step.args)
                .arg(file)
                .output();
            let (spawn_failed, message) = match output {
                Ok(out) if out.status.success() => continue,
                Ok(out) => (
                    false,
                    String::from_utf8_lossy(&out.stderr).trim().to_string(),
                ),
                Err(error) => (true, error.to_string()),
            };

            failures.push(PostProcessFailure {
                path: file.to_owned(),
                command: step.command.clone(),
                spawn_failed,
                message,
            });
        }
    }

    failures
}

fn profile_lints_enabled(
    profile: &langs::Profile,
    enabled: &Option<HashSet<String>>,
    disabled: &HashSet<String>,
) -> bool {
    match enabled {
        Some(_) => profile.allows("lints") && lints_may_run(enabled.as_ref(), disabled),
        None => profile.op_enabled("lints", enabled, disabled),
    }
}

/// Check explicit selection before building project-wide lint facts.
fn lints_may_run(included: Option<&HashSet<String>>, disabled: &HashSet<String>) -> bool {
    !disabled.contains("lints")
        && included.is_none_or(|set| {
            set.contains("lints") || check::LINT_CODES.iter().any(|code| set.contains(*code))
        })
}

#[cfg(test)]
mod tests {
    use super::{dedup_inputs, file_execution, lint_context::LintContext, sole_caller};
    use crate::config::FilePolicy;
    use crate::project::rust_crate::RustCrateIndex;
    use crate::reporting::FileReport;
    use crate::rules::lint::CODE_MOD004;
    use crate::rules::lint::rust::mod004_sole_caller;
    use crate::rules::lint::sole_caller::SoleCallerFindings;
    use crate::rules::transform::visibility::rust::ParsedFile;
    use rstest::rstest;
    use std::collections::HashSet;
    use std::fs;
    use std::path::PathBuf;

    // ── Project findings ──────────────────────────────────────────────────────

    struct Mod004Fixture {
        _dir: tempfile::TempDir,
        target: PathBuf,
        rust: Option<SoleCallerFindings>,
        csharp: Option<SoleCallerFindings>,
    }

    /// Only `load.rs` calls `xbe`.
    fn rust_mod004_fixture() -> Mod004Fixture {
        let dir = tempfile::tempdir().unwrap();
        let lib = dir.path().join("lib.rs");
        let load = dir.path().join("load.rs");
        let xbe = dir.path().join("xbe.rs");
        fs::write(&lib, "//! Module docs.\nmod load;\nmod xbe;\n").unwrap();
        fs::write(&load, "//! Module docs.\nfn go() { crate::xbe::f(); }\n").unwrap();
        fs::write(&xbe, "//! Module docs.\nfn f() {}\n").unwrap();

        // Facts straight from the pure constructor.
        let sources = [&lib, &load, &xbe]
            .iter()
            .map(|path| {
                let source = fs::read_to_string(path).unwrap();
                ParsedFile::new((*path).clone(), source).expect("test source must parse")
            })
            .collect::<Vec<_>>();
        let index = RustCrateIndex::from_parsed(&lib, &sources).expect("index builds");
        Mod004Fixture {
            _dir: dir,
            target: load,
            rust: Some(mod004_sole_caller::analyze(&index)),
            csharp: None,
        }
    }

    /// Only `Caller.cs` refers to `Widget`.
    fn csharp_mod004_fixture() -> Mod004Fixture {
        let dir = tempfile::tempdir().unwrap();
        let caller = dir.path().join("Caller.cs");
        let lib = dir.path().join("Lib.cs");
        fs::write(
            &caller,
            "namespace App.Run\n{\n    using App.Core;\n\n    class Runner\n    {\n        Widget value;\n    }\n}\n",
        )
        .unwrap();
        fs::write(&lib, "namespace App.Core\n{\n    class Widget { }\n}\n").unwrap();

        // Facts straight from the shared parse cache.
        let inputs = [caller.clone(), lib.clone()];
        let index = crate::project::csharp::CSharpIndex::build(&inputs).unwrap();
        let findings = sole_caller::csharp(&index);
        Mod004Fixture {
            _dir: dir,
            target: caller,
            rust: None,
            csharp: Some(findings),
        }
    }

    /// MOD004's precomputed findings reach the report through the lint
    /// phase, and the per-file disabled gate suppresses them.
    #[rstest]
    #[case::rust_enabled(rust_mod004_fixture(), false, 1)]
    #[case::rust_excluded(rust_mod004_fixture(), true, 0)]
    #[case::csharp_enabled(csharp_mod004_fixture(), false, 1)]
    #[case::csharp_excluded(csharp_mod004_fixture(), true, 0)]
    fn lint_should_respect_mod004_selection(
        #[case] fixture: Mod004Fixture,
        #[case] excluded: bool,
        #[case] expected: usize,
    ) {
        // Arrange
        let mut policy = FilePolicy {
            enabled: Some(HashSet::from(["lints".into()])),
            ..FilePolicy::default()
        };
        if excluded {
            policy.disabled.insert(CODE_MOD004.into());
        }

        let mut report = FileReport {
            path: fixture.target,
            ..FileReport::default()
        };

        // Act
        file_execution::lint(
            &mut report,
            &policy,
            &LintContext::new(None, false),
            None,
            fixture.rust.as_ref(),
            fixture.csharp.as_ref(),
        );

        // Assert
        assert!(report.failure.is_none());
        let count = report
            .diagnostics
            .iter()
            .filter(|d| d.code == CODE_MOD004)
            .count();
        assert_eq!(count, expected);
    }

    /// A config `exclude` group disabling `lints` for every `.cs` input
    /// keeps the C# MOD004 gate closed.
    #[test]
    fn csharp_mod004_should_be_absent_when_config_disables_lints_group() {
        // Arrange
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(
            dir.join(".rust-llm-tidy.yml"),
            "exclude:\n  - paths: [\"*.cs\"]\n    rules: [\"lints\"]\n",
        )
        .unwrap();
        let caller = dir.join("Caller.cs");
        let lib = dir.join("Lib.cs");
        fs::write(&caller, "class Runner { Widget value; }\n").unwrap();
        fs::write(&lib, "class Widget { }\n").unwrap();

        // Match the run's per-file policy.
        let config = crate::config::load_and_compile(&dir.join(".rust-llm-tidy.yml"))
            .expect("config compiles");
        let inputs = [caller, lib];

        // Act
        let selected = sole_caller::selected(&inputs, "cs", &|path| config.policy_for(path));

        // Assert
        assert!(!selected);
    }

    /// A read failure between phases revokes post-processing eligibility.
    /// Successful linting retains eligibility even when diagnostics report
    /// errors.
    #[rstest]
    #[case::clean("class C {}", false, false)]
    #[case::diagnostic("class C { public void Caller() { throw new E(); } }", false, true)]
    #[case::read_failure("class C {}", true, false)] // <- remove between phases
    fn lint_should_revoke_processing_only_on_read_failure(
        #[case] source: &str,
        #[case] remove: bool,
        #[case] errors: bool,
    ) {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mut report = FileReport {
            path: dir.path().join("Caller.cs"),
            ..FileReport::default()
        };
        fs::write(&report.path, source).unwrap();
        let policy = FilePolicy {
            enabled: Some(HashSet::from(["tables".into(), "lints".into()])),
            ..FilePolicy::default()
        };
        let context = LintContext::new(None, false);
        file_execution::mutate(&mut report, &policy, None, false, &context).unwrap();
        assert!(report.processed);
        if remove {
            fs::remove_file(&report.path).unwrap(); // <- missing at lint time
        }

        // Act
        file_execution::lint(&mut report, &policy, &context, None, None, None); // <- read

        // Assert
        assert_eq!(report.failure.is_some(), remove); // <- read failure
        assert_eq!(report.processed, !remove);
        assert_eq!(
            report
                .diagnostics
                .iter()
                .any(|d| d.severity == crate::reporting::Severity::Error),
            errors
        );
    }

    // ── Path aliases ──────────────────────────────────────────────────────────

    #[test]
    fn dedups_aliases_preserving_first_spelling() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        fs::write(dir.join("b.rs"), "fn b() {}\n").unwrap();

        // Same inode spelled three ways: plain, `./` component, literal
        // duplicate. Only the first spelling must survive, in order.
        let input = vec![
            dir.join("a.rs"),
            dir.join(".").join("a.rs"),
            dir.join("b.rs"),
            dir.join("a.rs"),
        ];
        assert_eq!(
            dedup_inputs(input),
            vec![dir.join("a.rs"), dir.join("b.rs")]
        );
    }

    #[cfg(unix)]
    #[test]
    fn dedups_symlink_and_hardlink_aliases() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        std::os::unix::fs::symlink(dir.join("a.rs"), dir.join("link.rs")).unwrap();

        // Hardlink: distinct resolved path, same (dev, ino) - a symlink-only
        // dedup would miss it.
        fs::hard_link(dir.join("a.rs"), dir.join("hard.rs")).unwrap();

        let out = dedup_inputs(vec![
            dir.join("a.rs"),
            dir.join("link.rs"),
            dir.join("hard.rs"),
        ]);
        assert_eq!(out, vec![dir.join("a.rs")]);
    }
}
