//! Resolve Rust module references within a single crate.
//!
//! Blind spots: re-export veils, dyn and trait dispatch, paths inside
//! macro token trees, and single-segment `use` paths (`use a::{..}`
//! stays silent; scoped prefixes resolve).
//!
//! Cross-crate references (`other_crate::path`) resolve to nothing:
//! the rule analyzes each crate alone, so a module shared with a
//! dependent crate can still look sole-called.

use crate::input;
use crate::rules::transform::visibility::rust::{
    ModulePaths, ParsedFile, build_module_paths, find_cargo_toml, load_package, target_root,
};
use ahash::{AHashMap, AHashSet};
use std::fs;
use std::path::{Path, PathBuf};
use tree_sitter::Node;

/// Crate-level facts from one whole-crate parse.
///
/// Holds each parsed file's module-path segments, the collected
/// reference edges, and non-fatal module-resolution warnings.
pub(crate) struct RustCrateIndex {
    /// Resolved file -> module-path segments (crate root -> file).
    paths: ModulePaths,

    /// Reference edges, in file discovery order then source order.
    edges: Vec<ReferenceEdge>,
}

/// One resolved module reference: the referencing file, the resolved
/// target module's file, and the 1-based line of the reference.
///
/// A `crate::` path resolving to the file's own module yields
/// `from == target`.
pub(crate) struct ReferenceEdge {
    /// Path of the file containing the reference, in the form passed
    /// to the constructor (`build_all` canonicalizes to absolute).
    pub(crate) from: PathBuf,

    /// Path of the resolved target module's file (same form as `from`).
    pub(crate) target: PathBuf,

    /// 1-based line of the referencing path expression.
    pub(crate) line: usize,
}

impl RustCrateIndex {
    /// Index production references in files reachable from the crate root.
    pub(crate) fn from_parsed(root: &Path, files: &[ParsedFile]) -> anyhow::Result<Self> {
        let paths = build_module_paths(root, files)?;

        // Reverse map (module path -> file), built in discovery order so
        // duplicate module paths resolve to the first parsed file.
        let mut file_of = AHashMap::with_capacity(files.len());
        for pf in files {
            if let Some(segments) = paths.segments_for(&pf.path) {
                file_of
                    .entry(segments.join("::"))
                    .or_insert(pf.path.as_path());
            }
        }

        let mut edges = Vec::new();
        for pf in files {
            // Files reachable only through `#[cfg(test)]` are never production callers.
            if let Some(current) = paths.segments_for(&pf.path)
                && !paths.is_test_only(&pf.path)
            {
                collect_edges(pf, current, &file_of, &mut edges);
            }
        }

        Ok(RustCrateIndex { paths, edges })
    }

    /// Index each Cargo target selected by a Rust input, in first-input order.
    /// A single manifest can have separate library, binary, example and test trees.
    ///
    /// Discovery failure warns once per crate and skips that crate;
    /// unreadable files skip silently, and a failed directory walk
    /// still indexes what it collected.
    pub(crate) fn build_all(inputs: &[PathBuf], warnings: &mut Vec<String>) -> Vec<Self> {
        // One group per crate: canonicalized manifest plus its inputs,
        // first-seen order.
        let mut crates: Vec<(PathBuf, Vec<&Path>)> = Vec::new();
        let mut group_of: AHashMap<PathBuf, usize> = AHashMap::new();
        let mut warned_manifestless = false;
        for input in inputs {
            if !input::ext_in(input.extension().and_then(|e| e.to_str()), &["rs"]) {
                continue;
            }

            match find_cargo_toml(input) {
                Ok(manifest) => {
                    let manifest = fs::canonicalize(&manifest).unwrap_or(manifest);
                    let group = group_of.entry(manifest).or_insert_with_key(|path| {
                        crates.push((path.clone(), Vec::new()));
                        crates.len() - 1
                    });
                    crates[*group].1.push(input);
                }
                Err(e) if !warned_manifestless => {
                    // Warn once for all manifest-less inputs, keeping
                    // multi-file runs quiet; inputs arrive sorted, so
                    // the named path is deterministic.
                    warnings.push(format!("rust crate index unavailable ({e})"));
                    warned_manifestless = true;
                }
                Err(_) => {}
            }
        }

        let mut indexes = Vec::with_capacity(crates.len());

        // Distinct roots already indexed; inputs may share a root.
        let mut seen_roots: AHashSet<PathBuf> = AHashSet::new();
        for (manifest, group) in crates {
            // Cargo describes every target in one response, even for a mixed lib/bin crate.
            let package = match load_package(&manifest) {
                Ok(package) => package,
                Err(error) => {
                    warnings.push(format!(
                        "rust crate index unavailable for {} ({error})",
                        manifest.display()
                    ));
                    continue;
                }
            };

            let mut warned_missing_target = false;
            for input in group {
                let root = match target_root(&package, input) {
                    Some(root) => root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
                    None if !warned_missing_target => {
                        warnings.push(format!(
                            "rust crate index unavailable for {0} (no lib/main target in {0})",
                            manifest.display()
                        ));
                        warned_missing_target = true;
                        continue;
                    }
                    None => continue,
                };

                if !seen_roots.contains(&root)
                    && let Some(index) = Self::index_crate(&root, warnings)
                {
                    seen_roots.insert(root);
                    indexes.push(index);
                }
            }
        }

        indexes
    }

    /// Parse and index one crate from its root source file.
    ///
    /// The caller canonicalizes `root` beforehand so it matches the
    /// canonicalized source paths collected below (symlinked temp
    /// dirs otherwise break the root lookup).
    fn index_crate(root: &Path, warnings: &mut Vec<String>) -> Option<Self> {
        let files = parse_crate_files(root, warnings);
        let index = match Self::from_parsed(root, &files) {
            Ok(i) => i,
            Err(e) => {
                warnings.push(format!("failed to build rust crate index ({e:?})"));
                return None;
            }
        };

        warnings.extend(index.warnings().iter().cloned());
        Some(index)
    }

    /// Module-path segments for `file`, root first.
    ///
    /// # Arguments
    ///
    /// - `file` - the file's path in the form passed to the
    ///   constructor (`build_all` canonicalizes to absolute).
    ///
    /// # Returns
    ///
    /// The module-path segments from the crate root to `file`; empty at
    /// the crate root; `None` for files outside the resolved tree.
    pub(crate) fn segments_for(&self, file: &Path) -> Option<&[Box<str>]> {
        self.paths.segments_for(file)
    }

    /// The collected reference edges.
    ///
    /// Files reachable from the crate root only through `#[cfg(test)]`
    /// `mod` chains contribute no edges; `#[cfg(test)]` regions inside
    /// a production file are skipped the same way.
    ///
    /// # Returns
    ///
    /// Edges in file discovery order, then source order within a file.
    pub(crate) fn edges(&self) -> &[ReferenceEdge] {
        &self.edges
    }

    /// Non-fatal module-resolution warnings.
    ///
    /// # Returns
    ///
    /// The collected warnings in discovery order; empty when every
    /// `mod` resolved.
    pub(crate) fn warnings(&self) -> &[String] {
        self.paths.warnings()
    }
}

/// Read a crate for visibility before edits or for MOD004 after edits.
/// Keep partial directory walks and skip unreadable files in both phases.
pub(crate) fn parse_crate_files(root: &Path, warnings: &mut Vec<String>) -> Vec<ParsedFile> {
    let dir = root.parent().unwrap_or(Path::new("."));
    let mut paths = Vec::new();
    let _ = input::collect_files(dir, &["rs"], &mut paths, true);
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(_) => continue,
        };

        // Match the resolved target root even when the input uses a symlink.
        let key = path.canonicalize().unwrap_or_else(|_| path.clone());
        match ParsedFile::new(key, source) {
            Ok(file) => files.push(file),
            Err(error) => warnings.push(format!("could not parse {}: {error}", path.display())),
        }
    }

    files
}

/// Collect references in source order, skipping entire `#[cfg(test)]` subtrees.
fn collect_edges(
    pf: &ParsedFile,
    current: &[Box<str>],
    file_of: &AHashMap<String, &Path>,
    out: &mut Vec<ReferenceEdge>,
) {
    let source = pf.source.as_str();
    let root = pf.tree.root_node();
    let mut cursor = root.walk();
    let mut key = String::new();
    loop {
        let node = cursor.node();
        if is_chain_head(node)
            && let Ok(text) = node.utf8_text(source.as_bytes())
            && let Some(target) = resolve_target(text, current, file_of, &mut key)
        {
            out.push(ReferenceEdge {
                from: pf.path.clone(),
                target: target.to_path_buf(),
                line: node.start_position().row + 1,
            });
        }

        if !is_test_gated(node, source) && cursor.goto_first_child() {
            continue;
        }

        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// True when `node` is the outermost link of a scoped path chain, so its
/// text carries the whole path (the parent covers inner links).
fn is_chain_head(node: Node) -> bool {
    matches!(node.kind(), "scoped_identifier" | "scoped_type_identifier")
        && !node.parent().is_some_and(|parent| {
            matches!(
                parent.kind(),
                "scoped_identifier" | "scoped_type_identifier"
            )
        })
}

/// Resolve one path's segments against the referencing module path.
///
/// Resolution rules:
///
/// - A leading `crate` restarts at the root.
/// - Each leading `super` drops one segment from `current`; overflow
///   skips the path. A leading `self` stays put.
/// - Otherwise the path is bare and must resolve under `current`.
///
/// The target is the longest prefix present in `file_of` that is
/// longer than the base. Two cases therefore contribute nothing:
///
/// - A path staying inside the referencing module.
/// - An unmatched path: an extern crate or a path matching no module
///   prefix.
fn resolve_target<'a>(
    path: &str,
    current: &[Box<str>],
    file_of: &AHashMap<String, &'a Path>,
    key: &mut String,
) -> Option<&'a Path> {
    let mut segments = path.split("::").peekable();
    let mut depth = current.len();
    if segments.next_if_eq(&"crate").is_some() {
        depth = 0;
    } else {
        while let Some(segment) = segments.next_if(|s| matches!(*s, "super" | "self")) {
            if segment == "super" {
                depth = depth.checked_sub(1)?;
            }
        }
    }

    // In `a::b`, `super::c::f` probes `a::c` and `a::c::f`, never `a` alone.
    key.clear();
    for segment in &current[..depth] {
        key.push_str(segment);
        key.push_str("::");
    }

    let mut target = None;
    for segment in segments {
        key.push_str(segment);
        if let Some(&file) = file_of.get(key.as_str()) {
            target = Some(file);
        }

        key.push_str("::");
    }

    target
}

/// True when `node` is a gate-kind item preceded by a `#[cfg(test)]`
/// attribute run (attributes are preceding siblings in the grammar).
fn is_test_gated(node: Node, source: &str) -> bool {
    is_gate_kind(node.kind()) && has_cfg_test_attribute(node, source)
}

/// Item kinds whose subtree a preceding `#[cfg(test)]` gate covers.
fn is_gate_kind(kind: &str) -> bool {
    matches!(
        kind,
        "mod_item"
            | "use_declaration"
            | "function_item"
            | "static_item"
            | "const_item"
            | "struct_item"
            | "enum_item"
            | "impl_item"
    )
}

/// Scan `node`'s contiguous preceding `attribute_item` run for
/// `#[cfg(test)]`; comments do not break the run.
///
/// The attribute text must equal `cfg(test)` after trimming, so
/// `cfg_attr` and other predicates never match.
fn has_cfg_test_attribute(node: Node, source: &str) -> bool {
    let mut prev = node.prev_named_sibling();
    while let Some(item) = prev {
        match item.kind() {
            "attribute_item" => {
                let gated = (0..item.named_child_count() as u32).any(|i| {
                    item.named_child(i).is_some_and(|attr| {
                        attr.kind() == "attribute" && attr_text_is_cfg_test(attr, source)
                    })
                });
                if gated {
                    return true;
                }
            }
            // Comments are trivia and do not break the attribute run.
            "line_comment" | "block_comment" => {}
            _ => return false,
        }

        prev = item.prev_named_sibling();
    }

    false
}

/// True when `attr`'s trimmed text is exactly `cfg(test)`.
fn attr_text_is_cfg_test(attr: Node, source: &str) -> bool {
    attr.utf8_text(source.as_bytes())
        .is_ok_and(|t| t.trim() == "cfg(test)")
}

#[cfg(test)]
mod tests {
    use super::{ParsedFile, RustCrateIndex};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn src(path: &str) -> PathBuf {
        PathBuf::from(path)
    }

    /// Parse `(path, source)` pairs into [`ParsedFile`]s (discovery
    /// order = slice order).
    fn parse_files(sources: Vec<(PathBuf, String)>) -> Vec<ParsedFile> {
        sources
            .into_iter()
            .map(|(p, s)| ParsedFile::new(p, s).expect("test source must parse"))
            .collect()
    }

    /// Build the index over the synthetic crate rooted at `src/lib.rs`.
    fn index(sources: Vec<(PathBuf, String)>) -> RustCrateIndex {
        let files = parse_files(sources);
        RustCrateIndex::from_parsed(&src("src/lib.rs"), &files).expect("index builds")
    }

    /// The `(from, target, line)` triples of an index's edges.
    fn edge_triples(idx: &RustCrateIndex) -> Vec<(&Path, &Path, usize)> {
        idx.edges()
            .iter()
            .map(|e| (e.from.as_path(), e.target.as_path(), e.line))
            .collect()
    }

    // Construction: module-path mapping.

    #[test]
    fn index_should_expose_module_segments_per_file() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod a;\n".into()),
            (src("src/a/mod.rs"), "mod b;\n".into()),
            (src("src/a/b.rs"), "pub fn f() {}\n".into()),
        ]);
        let segs: Vec<String> = idx
            .segments_for(&src("src/a/b.rs"))
            .expect("b.rs in tree")
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(segs, vec!["a", "b"]);
        assert_eq!(
            idx.segments_for(&src("src/lib.rs")),
            Some([].as_slice()),
            "crate root has no segments"
        );
    }

    // Core behavior: reference edges across path forms.

    #[test]
    fn index_should_record_load_to_xbe_edge_when_load_calls_crate_path() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod load;\nmod xbe;\n".into()),
            (
                src("src/load/mod.rs"),
                "pub fn go() {\n    crate::xbe::parse_xbe_header();\n}\n".into(),
            ),
            (
                src("src/xbe.rs"),
                "pub fn parse_xbe_header() {}\npub struct Header;\n".into(),
            ),
        ]);
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/load/mod.rs"), Path::new("src/xbe.rs"), 2)],
            "one load -> xbe edge at the call's line"
        );
        assert!(idx.segments_for(&src("src/load/mod.rs")).is_some());
        assert!(idx.segments_for(&src("src/xbe.rs")).is_some());
    }

    #[test]
    fn index_should_record_signature_only_edge_when_return_type_uses_crate_path() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod load;\nmod xbe;\n".into()),
            (
                src("src/load/mod.rs"),
                "pub fn make() -> crate::xbe::Header {\n    todo!()\n}\n".into(),
            ),
            (src("src/xbe.rs"), "pub struct Header;\n".into()),
        ]);
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/load/mod.rs"), Path::new("src/xbe.rs"), 1)],
            "type-position paths count like any other reference"
        );
    }

    #[test]
    fn index_should_record_root_edge_when_root_uses_bare_module_path() {
        let idx = index(vec![
            (
                src("src/lib.rs"),
                "use load::XbeFormat;\nmod load;\nmod xbe;\n".into(),
            ),
            (src("src/load/mod.rs"), "pub struct XbeFormat;\n".into()),
            (src("src/xbe.rs"), "pub fn f() {}\n".into()),
        ]);
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/lib.rs"), Path::new("src/load/mod.rs"), 1)],
            "bare multi-segment path resolves via its first module segment"
        );
    }

    #[test]
    fn index_should_resolve_super_path_when_nested_module_references_sibling() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod a;\n".into()),
            (src("src/a/mod.rs"), "mod inner;\nmod b;\n".into()),
            (
                src("src/a/inner.rs"),
                "pub fn t() { super::b::f(); }\n".into(),
            ),
            (src("src/a/b.rs"), "pub fn f() {}\n".into()),
        ]);
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/a/inner.rs"), Path::new("src/a/b.rs"), 1)],
            "super unwinds to the parent module before resolving"
        );
    }

    #[test]
    fn index_should_pick_deepest_module_when_nested_prefixes_both_match() {
        let idx = index(vec![
            (
                src("src/lib.rs"),
                "mod a;\npub fn go() { crate::a::b::f(); }\n".into(),
            ),
            (src("src/a/mod.rs"), "mod b;\npub fn g() {}\n".into()),
            (src("src/a/b.rs"), "pub fn f() {}\n".into()),
        ]);

        // Both `a` and `a::b` match the path `crate::a::b::f`; the
        // deepest module prefix must win.
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/lib.rs"), Path::new("src/a/b.rs"), 2)],
            "deepest matching module prefix wins"
        );
    }

    // Edge cases: silent paths and gated regions.

    #[test]
    fn index_should_stay_silent_when_paths_match_no_module() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod load;\n".into()),
            (
                src("src/load/mod.rs"),
                "use crate::std::HashMap;\nuse std::collections::BTreeMap;\nfn g<T>() { g::<u8>(); Vec::<u8>::new(); }\n".into(),
            ),
        ]);
        assert!(
            idx.edges().is_empty(),
            "extern crates, unmatched paths, and turbofish contribute nothing: {:?}",
            edge_triples(&idx)
        );
    }

    #[test]
    fn index_should_skip_references_when_inside_cfg_test_gate() {
        // Arrange
        let module =
            "#[cfg(test)]\n// unit tests below\nmod tests {\n    use crate::xbe::Header;\n}\n";

        // Act
        let idx = index(vec![
            (src("src/lib.rs"), "mod load;\nmod xbe;\n".into()),
            (
                src("src/load/mod.rs"),
                format!("{module}use crate::xbe::Header;\n"),
            ),
            (src("src/xbe.rs"), "pub struct Header;\n".into()),
        ]);

        // Assert
        assert_eq!(
            edge_triples(&idx),
            [(Path::new("src/load/mod.rs"), Path::new("src/xbe.rs"), 6)]
        );
    }

    #[test]
    fn index_should_skip_stray_file_when_outside_module_tree() {
        let idx = index(vec![
            (src("src/lib.rs"), "mod load;\nmod xbe;\n".into()),
            (src("src/load/mod.rs"), "pub fn go() {}\n".into()),
            (src("src/xbe.rs"), "pub fn f() {}\n".into()),
            // Stray file: never declared by any `mod`.
            (
                src("src/stray.rs"),
                "pub fn s() { crate::xbe::f(); }\n".into(),
            ),
        ]);
        assert!(
            idx.edges().is_empty(),
            "files outside the module tree contribute no edges"
        );
        assert!(
            idx.segments_for(&src("src/stray.rs")).is_none(),
            "stray file resolves to no module path"
        );
    }

    #[test]
    fn index_should_skip_edges_when_file_only_reached_through_gated_mod() {
        let idx = index(vec![
            (
                src("src/lib.rs"),
                "mod xbe;\n#[cfg(test)]\nmod ctx;\n".into(),
            ),
            (
                src("src/ctx.rs"),
                "pub fn t() { crate::xbe::f(); }\n".into(),
            ),
            (src("src/xbe.rs"), "pub fn f() {}\n".into()),
        ]);
        assert!(
            idx.edges().is_empty(),
            "a file reached only through a gated mod is no production caller: {:?}",
            edge_triples(&idx)
        );

        // The gated file still resolves to a module path (it is in the tree).
        assert!(idx.segments_for(&src("src/ctx.rs")).is_some());
    }

    #[test]
    fn index_should_keep_edges_when_file_also_reached_ungated() {
        let idx = index(vec![
            (
                src("src/lib.rs"),
                "#[cfg(test)]\n#[path = \"shared.rs\"]\nmod t;\n\
                 #[path = \"shared.rs\"]\nmod p;\nmod xbe;\n"
                    .into(),
            ),
            (
                src("src/shared.rs"),
                "pub fn g() { crate::xbe::f(); }\n".into(),
            ),
            (src("src/xbe.rs"), "pub fn f() {}\n".into()),
        ]);
        assert_eq!(
            edge_triples(&idx),
            vec![(Path::new("src/shared.rs"), Path::new("src/xbe.rs"), 1)],
            "an ungated mod edge keeps the file a production caller"
        );
    }

    // Discovery wrapper contract (real manifests; no crate deps).

    #[test]
    fn build_all_should_return_empty_without_warning_when_no_rs_input() {
        let mut warnings = Vec::new();
        let idx = RustCrateIndex::build_all(&[PathBuf::from("docs/README.md")], &mut warnings);
        assert!(idx.is_empty(), "no .rs input selects no crate");
        assert!(warnings.is_empty(), "missing .rs input is not a warning");
    }

    /// `build_all` discovers crates through their `Cargo.toml`, so the
    /// happy path needs a real (dependency-free) manifest fixture.
    #[test]
    fn build_all_should_index_crate_when_manifest_resolves() {
        // Arrange
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::create_dir_all(dir.join("src/load")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), "mod load;\nmod xbe;\n").unwrap();
        fs::write(
            dir.join("src/load/mod.rs"),
            "pub fn go() { crate::xbe::f(); }\n",
        )
        .unwrap();
        fs::write(dir.join("src/xbe.rs"), "pub fn f() {}\n").unwrap();

        // Act
        let mut warnings = Vec::new();
        let idx = RustCrateIndex::build_all(&[dir.join("src/lib.rs")], &mut warnings);

        // Assert
        assert_eq!(idx.len(), 1, "{warnings:?}");
        assert_eq!(idx[0].edges().len(), 1);
        let edge = &idx[0].edges()[0];
        assert!(
            edge.from.ends_with("load/mod.rs"),
            "{}",
            edge.from.display()
        );
        assert!(
            edge.target.ends_with("src/xbe.rs"),
            "{}",
            edge.target.display()
        );
        assert_eq!(edge.line, 1);
    }

    /// Every crate owning an input gets its own index, whatever the
    /// sorted input order.
    #[test]
    fn build_all_should_index_every_crate_when_inputs_span_two_crates() {
        // Arrange
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        for (crate_name, callee) in [("alpha", "util"), ("beta", "codec")] {
            let root = dir.join(crate_name);
            fs::create_dir_all(root.join("src/caller")).unwrap();
            fs::write(
                root.join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                ),
            )
            .unwrap();
            fs::write(
                root.join("src/lib.rs"),
                format!("mod caller;\nmod {callee};\n"),
            )
            .unwrap();
            fs::write(
                root.join("src/caller/mod.rs"),
                format!("pub fn go() {{ crate::{callee}::f(); }}\n"),
            )
            .unwrap();
            fs::write(root.join(format!("src/{callee}.rs")), "pub fn f() {}\n").unwrap();
        }

        let mut warnings = Vec::new();

        // The pipeline resolves directories before this call; the
        // sorted file list mirrors a whole-workspace run.
        let inputs = [
            dir.join("alpha/src/caller/mod.rs"),
            dir.join("alpha/src/lib.rs"),
            dir.join("alpha/src/util.rs"),
            dir.join("beta/src/caller/mod.rs"),
            dir.join("beta/src/lib.rs"),
            dir.join("beta/src/codec.rs"),
        ];

        // Act
        let indexes = RustCrateIndex::build_all(&inputs, &mut warnings);

        // Assert
        assert_eq!(
            indexes.len(),
            2,
            "one index per crate; warnings: {warnings:?}"
        );
        let edge_counts: Vec<usize> = indexes.iter().map(|i| i.edges().len()).collect();
        assert_eq!(edge_counts, [1, 1], "each crate sees its own edge");
    }

    /// A package with both library and binary targets gets one index
    /// per target root, so the index covers each target's tree.
    #[test]
    fn build_all_should_index_both_targets_when_package_has_lib_and_bin() {
        // Arrange
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [lib]\npath = \"src/lib.rs\"\n\
             [[bin]]\nname = \"fixture\"\npath = \"src/main.rs\"\n",
        )
        .unwrap();
        fs::write(dir.join("src/lib.rs"), "mod xbe;\n").unwrap();
        fs::write(dir.join("src/xbe.rs"), "pub fn f() {}\n").unwrap();
        fs::write(
            dir.join("src/main.rs"),
            "mod binutil;\nfn main() { binutil::g(); }\n",
        )
        .unwrap();
        fs::write(dir.join("src/binutil.rs"), "pub fn g() {}\n").unwrap();

        // Act
        let mut warnings = Vec::new();
        let indexes = RustCrateIndex::build_all(
            &[dir.join("src/lib.rs"), dir.join("src/main.rs")],
            &mut warnings,
        );

        // Assert
        assert_eq!(
            indexes.len(),
            2,
            "one index per target root; warnings: {warnings:?}"
        );

        // Sorted inputs put the lib root first; only the bin tree
        // references a module.
        let edge_counts: Vec<usize> = indexes.iter().map(|i| i.edges().len()).collect();
        assert_eq!(edge_counts, [0, 1], "only the bin tree records an edge");
        let edge = &indexes[1].edges()[0];
        assert!(
            edge.from.ends_with("src/main.rs"),
            "{}",
            edge.from.display()
        );
        assert!(
            edge.target.ends_with("src/binutil.rs"),
            "{}",
            edge.target.display()
        );
        assert_eq!(edge.line, 2);
    }

    /// A broken crate warns and drops out while the healthy crate
    /// still indexes; the manifest-less input warns once.
    #[test]
    fn build_all_should_skip_broken_crate_and_warn_once_for_manifestless_input() {
        // Arrange
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::create_dir_all(dir.join("good/src")).unwrap();
        fs::create_dir_all(dir.join("bad/src")).unwrap();
        fs::write(
            dir.join("good/Cargo.toml"),
            "[package]\nname = \"good\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(dir.join("good/src/lib.rs"), "pub fn f() {}\n").unwrap();

        // Invalid manifest: `cargo metadata` fails for this crate only.
        fs::write(dir.join("bad/Cargo.toml"), "[package]\nname =\n").unwrap();
        fs::write(dir.join("bad/src/lib.rs"), "pub fn g() {}\n").unwrap();
        fs::create_dir_all(dir.join("loose")).unwrap();
        fs::write(dir.join("loose/stray.rs"), "pub fn h() {}\n").unwrap();

        // Act
        let mut warnings = Vec::new();
        let indexes = RustCrateIndex::build_all(
            &[
                dir.join("loose/stray.rs"),
                dir.join("bad/src/lib.rs"),
                dir.join("good/src/lib.rs"),
            ],
            &mut warnings,
        );

        // Assert
        assert_eq!(indexes.len(), 1, "only the good crate indexes");
        assert_eq!(warnings.len(), 2, "one warning each: {warnings:?}");
        assert!(
            warnings[0].contains("no Cargo.toml found walking up from")
                && warnings[0].contains("stray.rs"),
            "{}",
            warnings[0]
        );
        assert!(
            warnings[1].contains("rust crate index unavailable for") && warnings[1].contains("bad"),
            "{}",
            warnings[1]
        );
    }
}
