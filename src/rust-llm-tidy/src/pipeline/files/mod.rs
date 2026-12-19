//! Check and transform individual files.

use self::file_io as io;
use crate::config::forbidden_character_rule::defaults;
use crate::config::{CompiledConfig, CompiledSymbolRule, ModuleSizeConfig};
use crate::languages::backend_for;
use crate::languages::registry as langs;
use crate::project::csharp as csharp_index;
use crate::reporting::{Change, Diagnostic, RunReport};
use crate::rules::lint as check;
use crate::source::ParseResult;
use crate::text::comments;
use crate::text::measurement::{line_marker_regions, measure};
use anyhow::Context;
pub(crate) use reorder::reorder_file;
pub(crate) use spacing::spacing_file;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
pub(crate) use vis::{VisContext, resolve_vis_context, vis_file};

pub mod file_io;
mod reorder;
mod spacing;
mod vis;

/// Collect diagnostics and skipped-check warnings using refreshed project facts.
pub(super) fn check_file(
    path: &Path,
    ext: &str,
    disabled: &HashSet<String>,
    context: &super::lint_context::LintContext<'_>,
    index: Option<&csharp_index::CSharpIndex>,
    callers: Option<&check::sole_caller::SoleCallerFindings>,
) -> anyhow::Result<(Vec<Diagnostic>, Vec<String>)> {
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let profile = langs::profile_for(ext);
    let config = context.config;
    let module_size = config.map(CompiledConfig::module_size).unwrap_or_default();
    let changed = context.changed_lines(path, &source);

    let mut diagnostics = Vec::new();
    let mut warnings = Vec::new();
    let mut symbols = check::symbols::SymbolObservations::default();
    if !disabled.contains(check::CODE_DUPLICATION) && context.duplication_source(ext) {
        diagnostics.extend(context.duplication(&source, &changed));
    }

    let owned;
    let parsed = if profile.backend
        && let Some(backend) = backend_for(ext)
    {
        let parsed = match index.and_then(|i| i.parsed(path)) {
            Some(parsed) => parsed,
            None => {
                owned = backend
                    .parse(&source)
                    .with_context(|| format!("failed to parse {}", path.display()))?;
                &owned
            }
        };
        diagnostics.extend(match index {
            Some(index) => backend.lint_indexed(parsed, &index.throws),
            None => backend.lint(parsed),
        });
        symbols = context.observe(parsed, ext, disabled)?;
        if let Some(replacement) = forbidden_diagnostics_parsed(disabled, config, parsed, ext) {
            diagnostics.retain(|d| d.code != check::CODE_FORBIDDEN_CHARACTERS);
            diagnostics.extend(replacement);
        }

        Some(parsed)
    } else {
        None
    };

    if !disabled.contains(check::CODE_SYM) {
        let text = check::symbols::text_regex::check(&source, ext, parsed, context.rules());
        symbols.hints.extend(text.hints);
        warnings.extend(text.warnings);
    }

    if let Some(parsed) = parsed
        && ext.eq_ignore_ascii_case("rs")
    {
        if !disabled.contains(check::CODE_MOD005) {
            emit_mod005(&mut diagnostics, &mut warnings, path);
        }

        check_rust_lengths(
            &mut diagnostics,
            parsed,
            path,
            module_size,
            config,
            disabled,
        );
    }

    if !disabled.contains(check::CODE_MOD004)
        && let Some(callers) = callers
    {
        diagnostics.extend_from_slice(callers.for_file(path));
    }

    if (profile.module_size == langs::ModuleSize::WholeFile
        || (profile.module_size == langs::ModuleSize::NonCode && module_size.include_non_code))
        && !disabled.contains(check::CODE_MODULE_SIZE)
    {
        diagnostics.extend(check::rust::mod001_module_size::check(
            &source,
            ext,
            module_size.max_lines,
            module_size.exclude_module_headers,
        ));
    }

    match profile.text_lints {
        langs::TextLints::Prose => diagnostics.extend(check::run_text_checks(&source, ext)),
        langs::TextLints::Lexicon => {
            diagnostics.extend(comments::text_checks(&source, ext));
        }
        langs::TextLints::Ast | langs::TextLints::None => {}
    }

    diagnostics.retain(|d| !disabled.contains(d.code));
    if !profile.backend
        && let Some(replacement) =
            forbidden_diagnostics_text(disabled, config, &source, ext, profile)
    {
        diagnostics.retain(|d| d.code != check::CODE_FORBIDDEN_CHARACTERS);
        diagnostics.extend(replacement);
    }

    if config.is_none_or(CompiledConfig::suppress_in_release_notes)
        && is_release_or_migration_note(path)
    {
        diagnostics.retain(|d| !check::is_narration_marker(d));
    }

    context.filter(path, &source, &changed, symbols, &mut diagnostics, disabled);
    Ok((diagnostics, warnings))
}

/// Fix table alignment, nested fence delimiters, and repeated inline links in a
/// single file.
///
/// Reads the source and applies the shared buffer transformation pipeline.
///
/// Each pass is gated by the file's [`langs::Profile`] against the active
/// rule selection. Text fixes process whole Markdown/plaintext documents or
/// parser-verified standalone line-comment groups, never arbitrary source.
///
/// Writes the result back via [`io::atomic_write`] unless `--dry-run` is
/// given.
///
/// Every edit reports a [`Change`] in both dry-run and in-place
/// modes:
///
/// - fences via the transformation module's anchors
/// - tables as one per-file record ([`super::changes::table_changes`])
/// - link hoists as one record per before/after pair
///   ([`super::changes::link_changes`])
///
/// A no-op pass borrows its text back and yields no record.
///
/// # Errors
/// Returns an error when reading source or atomically writing the result fails,
/// or applicable exclusions cannot parse a complete declaration tree.
pub(crate) fn fix_file(
    path: &Path,
    dry_run: bool,
    profile: &langs::Profile,
    enabled: &Option<HashSet<String>>,
    disabled: &HashSet<String>,
    links_min_occurrences: usize,
    rules: &[CompiledSymbolRule],
) -> anyhow::Result<Vec<Change>> {
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    let ranges = super::lint_context::protected_ranges(&source, ext, rules)?;
    let (out, change_records) = super::buffer::fix_source_protected(
        &source,
        ext,
        profile,
        enabled,
        disabled,
        links_min_occurrences,
        &ranges,
    );
    if !dry_run && out != source {
        io::atomic_write(path, &out)
            .with_context(|| format!("failed to write {}", path.display()))?;
    }
    Ok(change_records)
}

/// Withhold files with matching post-processing opt-outs; fail closed on reads
/// or declaration parsing required by applicable opt-outs.
pub(super) fn post_process_inputs(
    report: &mut RunReport,
    rules: &[CompiledSymbolRule],
) -> Vec<PathBuf> {
    let mut processed = Vec::with_capacity(report.files.len());
    for file in &mut report.files {
        if !file.processed {
            continue;
        }
        let ext = file
            .path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");
        let exclusions: Vec<_> = rules
            .iter()
            .filter(|rule| rule.exclude_post_process && rule.applies_to_extension(ext))
            .collect();
        if exclusions.is_empty() {
            processed.push(file.path.clone());
            continue;
        }

        let protection = fs::read_to_string(&file.path)
            .map_err(anyhow::Error::from)
            .and_then(|source| {
                let backend =
                    backend_for(ext).context("post-processing exclusion needs a parser")?;
                check::symbols::excludes_post_process(&backend.parse(&source)?, ext, &exclusions)
            });

        match protection {
            Ok(false) => processed.push(file.path.clone()),
            Ok(true) => report.warnings.push(format!(
                "post-processing skipped for {}: matching declaration sets exclude_post_process",
                file.path.display()
            )),
            Err(error) => file.fail(&error),
        }
    }
    processed
}

/// Resolved TEXT009 diagnostics for a parsed backend file.
///
/// Returns `None` when disabled; callers replace backend defaults so entry
/// scopes and complete comment extraction use the same path for every policy.
fn forbidden_diagnostics_parsed(
    disabled: &HashSet<String>,
    config: Option<&CompiledConfig>,
    parsed: &ParseResult,
    ext: &str,
) -> Option<Vec<Diagnostic>> {
    if disabled.contains(check::CODE_FORBIDDEN_CHARACTERS) {
        return None;
    }
    let rules = config
        .map(CompiledConfig::forbidden_characters)
        .unwrap_or_else(|| defaults());
    Some(check::text::forbidden_characters::parsed_diagnostics(
        parsed, ext, rules,
    ))
}

/// Emit a layout hint, warning instead of failing on unreadable directories.
fn emit_mod005(diagnostics: &mut Vec<Diagnostic>, warnings: &mut Vec<String>, path: &Path) {
    match check::rust::mod005_lone_mod::check(path) {
        Ok(finding) => diagnostics.extend(finding),
        Err(error) => warnings.push(format!(
            "MOD005 skipped for {}: could not read module directory: {error}",
            path.display()
        )),
    }
}

/// MOD001 and LEN001 need the file path or limits unavailable to backend lints.
fn check_rust_lengths(
    diagnostics: &mut Vec<Diagnostic>,
    parsed: &ParseResult,
    path: &Path,
    module_size: ModuleSizeConfig,
    config: Option<&CompiledConfig>,
    disabled: &HashSet<String>,
) {
    if !disabled.contains(check::CODE_MODULE_SIZE) {
        diagnostics.extend(check::rust::mod001_module_size::check_with_options(
            parsed,
            path,
            module_size.max_lines,
            module_size.include_in_file_tests,
            module_size.include_test_files,
            module_size.exclude_module_headers,
        ));
    }

    if !disabled.contains(check::CODE_LEN001) {
        let method_length = config
            .map(CompiledConfig::method_length)
            .unwrap_or_default();
        diagnostics.extend(check::rust::len001_method_length::check(
            parsed,
            method_length.max_lines,
        ));
    }
}

/// Resolved TEXT009 diagnostics for a backend-less text file.
///
/// Returns `None` when disabled; replaces defaults
/// like [`forbidden_diagnostics_parsed`].
fn forbidden_diagnostics_text(
    disabled: &HashSet<String>,
    config: Option<&CompiledConfig>,
    source: &str,
    ext: &str,
    profile: &langs::Profile,
) -> Option<Vec<Diagnostic>> {
    if disabled.contains(check::CODE_FORBIDDEN_CHARACTERS) {
        return None;
    }
    let rules = config
        .map(CompiledConfig::forbidden_characters)
        .unwrap_or_else(|| defaults());

    let regions = match profile.text_lints {
        langs::TextLints::Prose => line_marker_regions(source, ext),
        langs::TextLints::Lexicon => comments::doc_regions(source, ext),
        _ => Vec::new(),
    };
    Some(check::text::forbidden_characters::scoped_diagnostics(
        &measure(regions),
        rules,
        profile.text_lints == langs::TextLints::Prose,
    ))
}

/// Whether `path` is a release or migration note: a `CHANGELOG*` or
/// `MIGRATION*` basename at any depth, or any path under a `releases`
/// directory.
///
/// Matching is case-insensitive and independent of the config directory.
fn is_release_or_migration_note(path: &Path) -> bool {
    fn lower(s: &OsStr) -> String {
        s.to_string_lossy().to_lowercase()
    }

    let file = path.file_name().map(lower);
    let named = file.is_some_and(|n| n.starts_with("changelog") || n.starts_with("migration"));
    named
        || path
            .components()
            .any(|c| lower(c.as_os_str()) == "releases")
}
