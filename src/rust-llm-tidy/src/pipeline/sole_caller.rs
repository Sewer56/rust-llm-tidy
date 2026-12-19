//! Collect MOD004 findings by caller file after the transformation pass.
//!
//! Rust resolves references within each Cargo target. C# resolves them within
//! a project's reference closure, which may overlap other projects' closures.

use crate::config::FilePolicy;
use crate::input;
use crate::languages::csharp::analysis::namespace_refs::NamespaceRefIndex;
use crate::project::csharp::CSharpIndex;
use crate::project::rust_crate::RustCrateIndex;
use crate::rules::lint::csharp::mod004_sole_caller as csharp_mod004;
use crate::rules::lint::rust::mod004_sole_caller as rust_mod004;
use crate::rules::lint::sole_caller::SoleCallerFindings;
use crate::rules::registry::CODE_MOD004;
use ahash::AHashMap;
use std::path::{Path, PathBuf};

/// Reuse the refreshed C# parses in sorted scope order.
/// Only the owning scope may emit a finding for a shared file.
pub(super) fn csharp(index: &CSharpIndex) -> SoleCallerFindings {
    let scopes = index.scopes();
    let mut merged = SoleCallerFindings::new(AHashMap::new());
    for scope in scopes.list() {
        let parses = scope
            .files
            .iter()
            .filter_map(|file| index.parsed(file).map(|parse| (file.as_path(), parse)));
        let mut findings = csharp_mod004::analyze(&NamespaceRefIndex::from_parses(parses));
        findings.retain_anchors(|file| scopes.owned_by(file, scope.project.as_deref()));
        merged.merge(findings);
    }

    merged
}

/// Build one graph per Rust target when the caller permits Cargo discovery.
pub(super) fn rust(paths: &[PathBuf], warnings: &mut Vec<String>) -> SoleCallerFindings {
    let mut merged = SoleCallerFindings::new(AHashMap::new());
    for index in RustCrateIndex::build_all(paths, warnings) {
        merged.merge(rust_mod004::analyze(&index));
    }

    merged
}

/// One enabled input needs facts from the whole project, even from files
/// that don't report findings themselves.
pub(super) fn selected(
    paths: &[PathBuf],
    ext: &str,
    policy_for: &impl Fn(&Path) -> FilePolicy,
) -> bool {
    for path in paths {
        if !input::ext_in(path.extension().and_then(|e| e.to_str()), &[ext]) {
            continue;
        }

        let policy = policy_for(path);
        if policy.skip || policy.disabled.contains("lints") || policy.disabled.contains(CODE_MOD004)
        {
            continue;
        }

        if policy
            .enabled
            .as_ref()
            .is_none_or(|set| set.contains("lints") || set.contains(CODE_MOD004))
        {
            return true;
        }
    }

    false
}
