//! Crate-aware visibility narrowing: the `vis` step's context and per-file pass.

use super::super::changes;
use super::file_io as io;
use crate::config::CompiledSymbolRule;
use crate::pipeline::lint_context;
use crate::project::rust_crate::parse_crate_files;
use crate::reporting::Change;
use crate::rules::transform::visibility::rust::{
    ModuleTree, ParsedFile, ReexportSet, build_module_tree, collect_crate_reexports,
    discover_crate_root, narrow_vis_in_tree_protected,
};
use anyhow::Context;
use core::iter;
use std::fs;
use std::path::Path;

/// Crate-aware context for the `vis` step: a prebuilt module tree (per-file
/// floor) + crate-wide re-export set, built ONCE before iterating files.
///
/// `None` when crate-root discovery fails (standalone file); each file is then
/// narrowed with `floor = None` and a per-file re-export guard.
pub(crate) struct VisContext {
    tree: ModuleTree,
    reexports: ReexportSet,
}

/// Discover the crate for the first eligible Rust input.
/// On failure, warn and fall back to standalone narrowing.
pub(crate) fn resolve_vis_context(first: &Path, warnings: &mut Vec<String>) -> Option<VisContext> {
    let root = match discover_crate_root(first) {
        Ok(root) => root.canonicalize().unwrap_or(root),
        Err(e) => {
            warnings.push(format!(
                "crate-aware vis unavailable ({e}); narrowing standalone"
            ));
            return None;
        }
    };

    let files = parse_crate_files(&root, warnings);
    let tree = match build_module_tree(&root, &files) {
        Ok(tree) => tree,
        Err(error) => {
            warnings.push(format!("failed to build module tree ({error:?})"));
            return None;
        }
    };

    warnings.extend_from_slice(tree.warnings());
    let reexports = collect_crate_reexports(&files);
    Some(VisContext { tree, reexports })
}

/// Narrow visibility in a single source file.
///
/// - With a [`VisContext`] (crate root discovered), the file's tree floor and
///   crate-wide re-export guard apply only to nodes in the resolved crate
///   module tree.
/// - Files outside that tree (e.g. an integration test, example, bench, or a
///   fixture under `tests/`) are narrowed standalone. The crate-wide re-export
///   set is built only from the crate `src/` dir and would miss the file's own
///   `pub use`.
/// - Without a [`VisContext`] (no crate root), every file narrows standalone with
///   `floor = None` and a per-file re-export guard.
///
/// # Errors
/// Returns an error when reading the source, parsing for protection or the
/// standalone guard, narrowing, or writing the result fails.
pub(crate) fn vis_file(
    path: &Path,
    dry_run: bool,
    ctx: Option<&VisContext>,
    rules: &[CompiledSymbolRule],
) -> anyhow::Result<Vec<Change>> {
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let ranges = lint_context::protected_ranges(&source, "rs", rules)?;

    let in_crate = ctx.and_then(|ctx| {
        let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        ctx.tree.contains(&canon).then_some((ctx, canon))
    });
    let output = match in_crate {
        Some((ctx, canon)) => narrow_vis_in_tree_protected(
            &source,
            ctx.tree.floor_for(&canon),
            &ctx.reexports,
            &ranges,
        ),
        None => {
            // Standalone: build a per-file re-export guard from this file only.
            let pf = ParsedFile::new(path.to_path_buf(), source.clone())?;
            let reexports = collect_crate_reexports(iter::once(&pf));
            narrow_vis_in_tree_protected(&source, None, &reexports, &ranges)
        }
    }
    .with_context(|| format!("failed to narrow {}", path.display()))?;

    // Records are reported in both modes; only the write is mode-gated.
    let change_records = changes::vis_changes(&source, &output);
    if !dry_run && output != source {
        io::atomic_write(path, &output)
            .with_context(|| format!("failed to write {}", path.display()))?;
    }

    Ok(change_records)
}
