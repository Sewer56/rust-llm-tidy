//! Resolve file policies from a validated configuration.

// `load` is `pub(super)` so sibling `config` unit tests can reuse its
// `compile` fixture helper; `compiled` itself stays private.
use super::{
    DuplicationConfig, FilePolicy, LinkConfig, MethodLengthConfig, ModuleSizeConfig,
    PassiveNarrationConfig, PerfCode, PostProcessStep, ReportingScope,
};
use globset::GlobSet;
pub use load::load_and_compile;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use symbol_rules::CompiledSymbolRule;

pub(super) mod load;
pub(crate) mod symbol_rules;

/// A loaded and validated config, ready to answer `policy_for` queries.
#[derive(Debug)]
pub struct CompiledConfig {
    /// Resolved TEXT009 replacement-or-default entries plus additions.
    forbidden_characters: Vec<super::ForbiddenCharacterRule>,

    /// Canonicalized directory of the config file. Patterns are resolved
    /// relative to this.
    config_dir: PathBuf,

    /// Matches `exclude_files` patterns.
    exclude_files_set: GlobSet,

    /// Skip conventional license documents during discovery.
    exclude_license_documents: bool,

    /// One group per `include` entry (whitelist mode).
    include_groups: Vec<CompiledRuleGroup>,

    /// One group per `exclude` entry (blacklist mode).
    exclude_groups: Vec<CompiledRuleGroup>,

    /// Stored so file execution can run post-processing without re-parsing.
    post_process: Vec<PostProcessStep>,

    /// Link-hoist threshold settings (`None` = always hoist at threshold 1).
    links: Option<LinkConfig>,

    /// Module-size threshold settings (`None` = default threshold 500).
    module_size: Option<ModuleSizeConfig>,

    /// Method-length threshold settings (`None` = default threshold 100).
    method_length: Option<MethodLengthConfig>,

    /// Validated run-wide DUP001 settings.
    duplication: DuplicationConfig,

    /// Replacement list from the `extensions:` key; empty = keep the defaults.
    extensions: Vec<String>,

    /// Additions from the `extra_extensions:` key, allowed on top of the
    /// effective base list.
    extra_extensions: Vec<String>,

    /// Resolved `passive_narration` settings (section defaults when the
    /// top-level key is absent).
    passive_narration: PassiveNarrationConfig,

    /// Selected built-in families; absent enables every built-in family.
    configured_perf_hints: Option<Vec<PerfCode>>,

    /// Validated overrides, separate from lint enablement.
    lint_scopes: HashMap<String, ReportingScope>,

    /// Symbol patterns compiled once when the configuration is loaded.
    symbol_rules: Vec<CompiledSymbolRule>,
}

/// A compiled `include`/`exclude` group: one glob set plus its rule names.
#[derive(Debug)]
struct CompiledRuleGroup {
    set: GlobSet,
    rules: Vec<String>,
}

impl CompiledConfig {
    /// Resolved TEXT009 policy, including an empty effective list.
    pub(crate) fn forbidden_characters(&self) -> &[super::ForbiddenCharacterRule] {
        &self.forbidden_characters
    }

    /// Resolved textual-duplication settings, independent of file selection.
    pub(crate) fn duplication(&self) -> DuplicationConfig {
        self.duplication
    }

    /// Configured reporting override; absent leaves the severity default intact.
    pub(crate) fn scope_for(&self, code: &str) -> Option<ReportingScope> {
        self.lint_scopes.get(code).copied()
    }

    /// Compiled symbol policies in configuration order.
    pub(crate) fn symbol_rules(&self) -> &[CompiledSymbolRule] {
        &self.symbol_rules
    }

    /// Whether discovery skips conventional license documents.
    pub(crate) fn exclude_license_documents(&self) -> bool {
        self.exclude_license_documents
    }

    /// Whether to apply `passive_narration.suppress_in_release_notes`.
    pub(crate) fn suppress_in_release_notes(&self) -> bool {
        self.passive_narration.suppress_in_release_notes
    }

    /// Whether `passive_narration.enable` permits TEXT007 by default.
    pub(crate) fn passive_narration(&self) -> bool {
        self.passive_narration.enable
    }

    /// Resolve omitted selection to all built-in families.
    pub(crate) fn perf_hints(&self) -> &[PerfCode] {
        self.configured_perf_hints
            .as_deref()
            .unwrap_or(PerfCode::ALL)
    }

    /// Borrow the post-processing steps so the pipeline can run them after the
    /// per-file loop.
    ///
    /// # Returns
    ///
    /// The compiled steps in run order; empty when none are configured.
    pub fn post_process_steps(&self) -> &[PostProcessStep] {
        &self.post_process
    }

    /// The replacement extension list from the `extensions:` key; empty =
    /// keep the defaults.
    ///
    /// # Returns
    ///
    /// The configured `extensions:` list.
    pub fn extension_override(&self) -> &[String] {
        &self.extensions
    }

    /// The user-added extensions from the `extra_extensions:` key, allowed
    /// in addition to the effective base list.
    ///
    /// # Returns
    ///
    /// The user-added extension list; empty when the key is absent.
    pub fn extra_extensions(&self) -> &[String] {
        &self.extra_extensions
    }

    /// Effective link-hoist threshold for files with extension `ext` (no
    /// leading dot).
    ///
    /// Lookup order: `by_extension[ext]`, else the global `min_occurrences`,
    /// else 1. `ext` is matched exactly against the config's extension keys.
    ///
    /// # Arguments
    ///
    /// - `ext` - the file extension to look up, without a leading dot (e.g.
    ///   `rs`).
    ///
    /// # Returns
    ///
    /// The effective threshold for `ext`: the per-extension override, else
    /// the global `min_occurrences`, else 1.
    pub fn links_min_occurrences_for(&self, ext: &str) -> usize {
        match &self.links {
            None => 1,
            Some(links) => links
                .by_extension
                .get(ext)
                .copied()
                .unwrap_or(links.min_occurrences),
        }
    }

    /// Effective MOD001 line budget.
    ///
    /// Lookup order: `module_size.max_lines`, else the default 500.
    ///
    /// # Returns
    ///
    /// The effective MOD001 line budget for a file.
    pub fn module_size_max_lines(&self) -> usize {
        self.module_size().max_lines
    }

    /// Resolve the file-size policy, retaining defaults for an absent section.
    pub(crate) fn module_size(&self) -> ModuleSizeConfig {
        self.module_size.unwrap_or_default()
    }

    /// Resolve the method-length policy, retaining defaults for an absent
    /// section.
    pub(crate) fn method_length(&self) -> MethodLengthConfig {
        self.method_length.unwrap_or_default()
    }

    /// Match the resolved file path against config-relative globs.
    /// Symlinks match by target, not by link name.
    ///
    /// # Arguments
    ///
    /// - `file`: absolute path or path relative to the working directory
    ///
    /// # Returns
    ///
    /// The matched [`FilePolicy`], or the default policy for an unresolved
    /// path or a file outside the configuration directory.
    pub fn policy_for(&self, file: &Path) -> FilePolicy {
        let canon = match file.canonicalize() {
            Ok(path) => path,
            Err(_) => return FilePolicy::default(),
        };
        let relative = match canon.strip_prefix(&self.config_dir) {
            Ok(path) => path.to_string_lossy(),
            Err(_) => return FilePolicy::default(),
        };
        let matching_rules = |groups: &[CompiledRuleGroup]| -> HashSet<String> {
            groups
                .iter()
                .filter(|group| group.set.is_match(&*relative))
                .flat_map(|group| group.rules.iter().cloned())
                .collect()
        };
        let mut policy = FilePolicy {
            skip: self.exclude_files_set.is_match(&*relative),
            ..FilePolicy::default()
        };
        if self.include_groups.is_empty() {
            policy.disabled = matching_rules(&self.exclude_groups);
        } else {
            // An unmatched include list runs nothing, not the defaults.
            policy.enabled = Some(matching_rules(&self.include_groups));
        }

        policy
    }
}

#[cfg(test)]
mod tests {
    use super::load::{compile, compile_fixture};

    /// `MOD003` resolves as a rule name in both whitelist and blacklist
    /// groups.
    #[test]
    fn mod003_should_be_valid_in_rule_groups() {
        let (include, dir) = compile_fixture(
            "include:\n  - paths: [\"lib.rs\"]\n    rules: [\"MOD003\"]\n",
            &[("lib.rs", "pub fn x() {}\n")],
        );
        let policy = include.policy_for(&dir.path().join("lib.rs"));
        assert!(
            policy
                .enabled
                .as_ref()
                .is_some_and(|rules| rules.contains("MOD003")),
            "include should enable MOD003: {policy:?}"
        );

        let (exclude, dir) = compile_fixture(
            "exclude:\n  - paths: [\"lib.rs\"]\n    rules: [\"MOD003\"]\n",
            &[("lib.rs", "pub fn x() {}\n")],
        );
        let policy = exclude.policy_for(&dir.path().join("lib.rs"));
        assert!(
            policy.disabled.contains("MOD003"),
            "exclude should disable MOD003: {policy:?}"
        );
    }

    #[test]
    fn policy_for_matches_relative_path() {
        let (cc, dir) = compile_fixture(
            "exclude_files:\n  - \"src/lib.rs\"\nexclude:\n  - paths: [\"src/lib.rs\"]\n    rules: [\"links\"]\n",
            &[("src/lib.rs", "pub fn example() {}\n")],
        );
        let lib = dir.path().join("src/lib.rs");
        let policy = cc.policy_for(&lib);
        assert!(policy.skip, "exclude_files should mark the file skipped");
        assert!(
            policy.disabled.contains("links"),
            "exclude should disable `links`: {policy:?}"
        );
    }

    #[test]
    fn file_outside_config_dir_returns_empty_policy() {
        let cc = compile(
            "exclude_files:\n  - \"**\"\n",
            &[("src/lib.rs", "pub fn example() {}\n")],
        );
        // A file that exists but is outside the config dir yields an empty
        // policy via the strip_prefix failure path (canonicalize succeeds).
        let outside_dir = tempfile::tempdir().unwrap();
        let outside = outside_dir.path().join("outside.rs");
        std::fs::write(&outside, "pub fn x() {}\n").unwrap();
        let policy = cc.policy_for(&outside);
        assert!(!policy.skip);
        assert!(policy.disabled.is_empty());
    }
}
