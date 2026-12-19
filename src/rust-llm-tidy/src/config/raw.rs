//! Deserialized `.rust-llm-tidy.yml` model (`Config`) and its rule groups.

use super::{
    DuplicationConfig, LinkConfig, MethodLengthConfig, ModuleSizeConfig, PassiveNarrationConfig,
    PerfCode, PostProcessStep, ReportingScope, SymbolRule,
};
use serde::Deserialize;
use std::collections::HashMap;

/// Raw serde view of `.rust-llm-tidy.yml`. Paths/globs are relative to the
/// config file's directory.
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// TEXT009 replacement entries; absent uses defaults, empty removes them.
    pub forbidden_characters: Option<Vec<super::ForbiddenCharacterRule>>,

    /// TEXT009 entries added to the replacement list or built-in defaults.
    pub extra_forbidden_characters: Vec<super::ForbiddenCharacterRule>,

    /// Whitelist: for matched paths, run ONLY these rules.
    ///
    /// - Mutually exclusive with `exclude` (both present -> config-load error).
    /// - Empty/absent = not whitelist mode.
    pub include: Vec<RuleGroup>,

    /// Blacklist: for matched paths, never run these rules. Mutually exclusive
    /// with `include`.
    pub exclude: Vec<RuleGroup>,

    /// Skip files matching any of these patterns.
    pub exclude_files: Vec<String>,

    /// Skip conventional license documents during discovery. Default: `true`.
    ///
    /// Setting `false` retains extension filters and `exclude_files` rules.
    pub exclude_license_documents: bool,

    /// External commands run on every processed file after rust-llm-tidy.
    pub post_process: Vec<PostProcessStep>,

    /// Link-hoist threshold settings. Absent = always hoist (threshold 1).
    pub links: Option<LinkConfig>,

    /// Module-size threshold settings. Absent = the default threshold 500.
    pub module_size: Option<ModuleSizeConfig>,

    /// Method-length threshold settings. Absent = the default threshold 100.
    pub method_length: Option<MethodLengthConfig>,

    /// Run-wide DUP001 thresholds and whitespace mode; absent keeps defaults.
    pub duplication: DuplicationConfig,

    /// Full allowed-extension list, replacing the defaults when non-empty
    /// (empty keeps the defaults). No leading dot; case-insensitive.
    pub extensions: Vec<String>,

    /// Extra extensions allowed in addition to the effective base
    /// (`extensions` when non-empty, else the defaults).
    pub extra_extensions: Vec<String>,

    /// Settings under the top-level `passive_narration` key; absent keeps
    /// the section defaults (see [`PassiveNarrationConfig`]).
    pub passive_narration: Option<PassiveNarrationConfig>,

    /// Built-in families (`PERF001`, `PERF002`); absent enables both,
    /// and an empty list disables both. Custom symbol rules are independent.
    pub perf_hints: Option<Vec<PerfCode>>,

    /// Per-lint reporting boundaries. Keys must be registered lint codes.
    pub lint_scopes: HashMap<String, ReportingScope>,

    /// Ordered symbol hints and independent declaration exclusions.
    pub symbol_rules: Vec<SymbolRule>,
}

/// One entry under `include` or `exclude`: path globs plus the rule names to
/// (include|exclude) for files they match.
///
/// An omitted `paths` matches every file (implied `["**"]`).
#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct RuleGroup {
    pub paths: Vec<String>,
    pub rules: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            forbidden_characters: None,
            extra_forbidden_characters: Vec::new(),
            include: Vec::new(),
            exclude: Vec::new(),
            exclude_files: Vec::new(),
            exclude_license_documents: true,
            post_process: Vec::new(),
            links: None,
            module_size: None,
            method_length: None,
            duplication: DuplicationConfig::default(),
            extensions: Vec::new(),
            extra_extensions: Vec::new(),
            passive_narration: None,
            perf_hints: None,
            lint_scopes: HashMap::new(),
            symbol_rules: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::config::compiled::load::compile;

    /// YAML defaults keep license-document exclusion on until disabled.
    #[test]
    fn license_exclusion_should_default_to_enabled() {
        assert!(Config::default().exclude_license_documents);
        assert!(compile("{}\n", &[]).exclude_license_documents());
        assert!(compile("exclude_license_documents: true\n", &[]).exclude_license_documents());
        assert!(!compile("exclude_license_documents: false\n", &[]).exclude_license_documents());
    }
}
