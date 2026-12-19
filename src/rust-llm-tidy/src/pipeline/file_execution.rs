//! Apply transformations and lint each file against refreshed project facts.

use super::files::{self, VisContext};
use super::lint_context::LintContext;
use crate::config::{CompiledConfig, FilePolicy, SymbolLanguage};
use crate::languages::{backend_for, registry as langs};
use crate::project::csharp::CSharpIndex;
use crate::reporting::FileReport;
use crate::rules::lint::sole_caller::SoleCallerFindings;
use crate::rules::registry as check;
use std::collections::HashSet;
use std::path::Path;

/// Record lint findings or revoke post-processing if the check fails.
pub(super) fn lint(
    report: &mut FileReport,
    policy: &FilePolicy,
    context: &LintContext<'_>,
    index: Option<&CSharpIndex>,
    rust_callers: Option<&SoleCallerFindings>,
    csharp_callers: Option<&SoleCallerFindings>,
) {
    if !lints_enabled(&report.path, context, policy) {
        return;
    }

    // Only C# files can reuse a project parse. Looking up Rust or Python paths
    // in that cache would canonicalize every miss, even in a mixed project.
    let ext = report
        .path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");
    let (index, callers) = match SymbolLanguage::for_extension(ext) {
        Some(SymbolLanguage::Csharp) => (index, csharp_callers),
        Some(SymbolLanguage::Rust) => (None, rust_callers),
        None => (None, None),
    };
    let disabled = lint_disabled_set(&policy.enabled, &policy.disabled, context.config);
    match files::check_file(&report.path, ext, &disabled, context, index, callers) {
        Ok((diagnostics, warnings)) => {
            // Keep only the survivors, not each file's pre-filter allocation.
            report.diagnostics.extend(diagnostics);
            report.warnings = warnings;
        }
        Err(error) => report.fail(&error),
    }
}

/// Shared by pre-mutation snapshot capture and post-mutation linting.
pub(super) fn lints_enabled(path: &Path, context: &LintContext<'_>, policy: &FilePolicy) -> bool {
    if policy.skip || policy.disabled.contains("lints") {
        return false;
    }

    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let profile = langs::profile_for(ext);
    let enabled = &policy.enabled;
    let disabled = &policy.disabled;

    // File-only exceptions: data files can opt into MOD001, and explicitly
    // declared source extensions can run DUP001 without a language profile.
    let non_code_size = profile.module_size == langs::ModuleSize::NonCode
        && context
            .config
            .is_some_and(|c| c.module_size().include_non_code)
        && !disabled.contains(check::CODE_MODULE_SIZE)
        && enabled
            .as_ref()
            .is_none_or(|set| set.contains("lints") || set.contains(check::CODE_MODULE_SIZE));

    non_code_size
        || super::profile_lints_enabled(profile, enabled, disabled)
        || context.duplication_enabled(ext, enabled, disabled)
}

/// Resolve the disabled lint codes for the active selection.
pub(super) fn lint_disabled_set(
    enabled: &Option<HashSet<String>>,
    disabled: &HashSet<String>,
    config: Option<&CompiledConfig>,
) -> HashSet<String> {
    match enabled {
        // Without the group, only explicitly selected codes run.
        Some(set) if !set.contains("lints") => check::LINT_CODES
            .iter()
            .filter(|c| !set.contains(**c))
            .map(|c| c.to_string())
            .chain(disabled.iter().cloned())
            .collect(),
        // Explicit code inclusion overrides the TEXT007 config opt-out;
        // selecting the whole group respects it.
        _ => {
            let narration_enabled = config.is_none_or(CompiledConfig::passive_narration)
                || enabled
                    .as_ref()
                    .is_some_and(|set| set.contains(check::CODE_PASSIVE_NARRATION));
            let mut codes = disabled.clone();
            if !narration_enabled {
                codes.insert(check::CODE_PASSIVE_NARRATION.to_string());
            }

            codes
        }
    }
}

/// Record each pass immediately so a later failure keeps earlier changes.
/// Each pass reads the current file, which stays unchanged in preview mode.
pub(super) fn mutate(
    report: &mut FileReport,
    policy: &FilePolicy,
    visibility: Option<&VisContext>,
    dry_run: bool,
    context: &LintContext<'_>,
) -> anyhow::Result<()> {
    if policy.skip {
        return Ok(());
    }

    let path = &report.path;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let profile = langs::profile_for(ext);
    let backend = backend_for(ext);
    let enabled = |op| profile.op_enabled(op, &policy.enabled, &policy.disabled);
    let ast_enabled =
        |op| profile.backend && enabled(op) && backend.is_some_and(|b| b.ast_ops().contains(&op));
    let fix = ["tables", "fences", "links"].into_iter().any(enabled);
    let reorder = ast_enabled("reorder");
    let vis = ast_enabled("vis");
    let spacing = ast_enabled("spacing");
    let rules = context.rules();

    if fix {
        let links_min = context
            .config
            .map_or(1, |c| c.links_min_occurrences_for(ext));
        report.changes.extend(files::fix_file(
            path,
            dry_run,
            profile,
            &policy.enabled,
            &policy.disabled,
            links_min,
            rules,
        )?);
    }

    if reorder {
        report
            .changes
            .extend(files::reorder_file(path, dry_run, rules)?);
    }

    if vis {
        report
            .changes
            .extend(files::vis_file(path, dry_run, visibility, rules)?);
    }

    if spacing {
        report
            .changes
            .extend(files::spacing_file(path, dry_run, rules)?);
    }

    // Even a clean file qualifies for post-processing if a transform ran.
    report.processed = fix || reorder || vis || spacing;
    Ok(())
}
