//! Parsed declarations and their positions in the original source.
//!
//! - [`ParseResult`] keeps the source, syntax tree and top-level items together.
//! - [`SourceItem`] describes one declaration for reordering and linting.
//! - [`ReturnKind`] and [`VisibilityTier`] group signatures by documentation needs.

use crate::source::kind::ItemKind;
use crate::source::line_endings::end_past_newline;
use crate::source::member::TypeMember;
use core::ops::Range;
use std::fmt;

/// A source file and the declarations a language backend can reorder.
///
/// The syntax tree can contain more than the item list.
/// For example, Python checks use the tree directly and leave `items` empty.
pub struct ParseResult {
    /// Top-level items in file order, with spans into [`Self::source`].
    pub items: Vec<SourceItem>,

    /// The original source text.
    pub source: String,

    /// Reuse this tree for reference analysis and linting via [`Self::syntax_tree`].
    pub(crate) tree: tree_sitter::Tree,

    /// First item's start byte, or `0` without a preamble.
    ///
    /// A license, `//!` module docs and `#![...]` attributes can precede that item.
    /// Reordering preserves `source[..preamble_end]` verbatim.
    pub preamble_end: usize,

    /// Start of trailing comments or whitespace, or `source.len()` without a trailer.
    ///
    /// Reordering preserves `source[trailer_start..]` verbatim.
    pub trailer_start: usize,
}

/// A declaration with its source span and the facts needed by lint rules.
///
/// For reordering, `start..end` includes the gap after the previous item.
/// Diagnostics use [`Self::start_line`] instead, so a blank line before a
/// declaration moves with it but never becomes its reported line.
///
/// Rust keeps an entire `impl` together when reordering.
/// Its documentation checks also use this type for individual associated items.
/// C# uses [`TypeMember`] for declarations that can move inside a type.
#[derive(Debug, Clone)]
pub struct SourceItem {
    /// First byte to move, including leading comments and attributes.
    pub start: usize,

    /// Exclusive end byte, including the trailing newline for top-level items.
    pub end: usize,

    /// One-based line of the first attached doc or attribute, else the declaration.
    pub(crate) start_line: usize,

    /// Syntax category shared by the language backends.
    pub(crate) kind: ItemKind,

    /// Declared name, or the last path segment for a macro invocation.
    pub(crate) name: Option<String>,

    /// `Cache` in `impl<T> Cache<T>`; the impl itself has no declared name.
    pub(crate) impl_target: Option<String>,

    /// `#[cfg(test)] mod tests` excludes its contents from production checks.
    pub(crate) is_test_module: bool,

    /// `mod cache { ... }` has a body here; `mod cache;` refers to another file.
    pub(crate) is_inline: bool,

    /// `impl Read for Cache` implements a trait; `impl Cache` is inherent.
    pub(crate) is_trait_impl: bool,

    /// `None` for items such as Rust impls, distinct from a private declaration.
    pub(crate) visibility: Option<VisibilityTier>,

    /// Leading doc text in source order, including Rust `#[doc = "..."]` values.
    pub(crate) doc_comments: Vec<String>,

    /// A Rust return path ending in `Result`, including aliases like `io::Result`.
    pub(crate) returns_result: bool,

    /// Candidate enum name for DOC008, e.g. `Error` in `Result<T, crate::Error>`.
    pub(crate) result_error_type: Option<String>,

    /// Parameter names in order, excluding Rust receivers and destructuring.
    pub(crate) params: Vec<String>,

    /// DOC011's return classification, [`ReturnKind::NoValue`] for non-functions.
    pub(crate) return_kind: ReturnKind,

    /// Whether the Rust function can omit parameter and return sections.
    pub(crate) has_simple_body: bool,

    /// A test marker such as `#[test]` or `#[tokio::test]` on the function itself.
    pub(crate) is_test_fn: bool,

    /// A comment directly above the first attribute or the declaration itself.
    /// Plain comments count here even though they do not enter `doc_comments`.
    pub(crate) has_summary_comment: bool,

    /// Reordering cannot cross a preprocessor boundary. Rust uses region `0`.
    pub(crate) region: u32,

    /// Movable declarations inside a C# namespace or type, in source order.
    pub(crate) members: Vec<TypeMember>,
}

/// How DOC011 treats a Rust function's return type when checking `# Returns`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnKind {
    /// No declared return type, `()`, or `!`: nothing to document.
    NoValue,

    /// Exactly `bool` (references stripped): obvious from a good summary,
    /// so DOC011 only reminds.
    Bool,

    /// `Self`, `&Self`, or `&mut Self` (builder-style chaining): the
    /// receiver's meaning is self-evident, so DOC011 stays silent.
    SelfValue,

    /// `Result<(), E>` of any path, plus qualified unit aliases like
    /// `core::fmt::Result`. DOC002's `# Errors` section covers the
    /// contract, so DOC011 stays silent.
    ResultUnit,

    /// Other values, such as `String` or `Result<Cache, Error>`.
    /// The latter can need both `# Returns` and `# Errors`.
    Value,
}

/// Visibility for item ordering and documentation checks, most public first.
/// This describes the declaration, without resolving visibility through parents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VisibilityTier {
    /// Rust `pub` or C# `public`.
    Pub,

    /// Rust `pub(crate)`, `pub(super)` or `pub(in path)`.
    /// C# `internal` and `protected` modifiers also use this tier.
    PubRestricted,

    /// No explicit modifier, e.g. `fn helper() {}`, or C# `private`.
    Private,
}

impl ParseResult {
    /// Infer the fixed header and trailer from the movable items in file order.
    pub(crate) fn from_items(
        source: &str,
        tree: tree_sitter::Tree,
        items: Vec<SourceItem>,
    ) -> Self {
        let preamble_end = items.first().map_or(0, |item| item.start);
        let trailer_start = items.last().map_or(source.len(), |item| item.end);
        Self::new(items, source.to_owned(), tree, preamble_end, trailer_start)
    }

    /// Reuse the original parse for syntax-aware checks and reordering.
    ///
    /// # Returns
    ///
    /// The syntax tree for [`Self::source`].
    pub fn syntax_tree(&self) -> &tree_sitter::Tree {
        &self.tree
    }

    /// Create a parse result from its parts.
    ///
    /// Language backends use this to emit the shared item shape from their
    /// own grammar's tree.
    ///
    /// # Arguments
    ///
    /// - `items`: the parsed items in file order.
    /// - `source`: the full source text.
    /// - `tree`: the tree-sitter syntax tree parsed from `source`.
    /// - `preamble_end`: byte offset where the preamble ends (before the
    ///   first item).
    /// - `trailer_start`: byte offset where the trailer begins (after the
    ///   last item).
    pub fn new(
        items: Vec<SourceItem>,
        source: String,
        tree: tree_sitter::Tree,
        preamble_end: usize,
        trailer_start: usize,
    ) -> Self {
        Self {
            items,
            source,
            tree,
            preamble_end,
            trailer_start,
        }
    }
}

impl SourceItem {
    /// Attach the gap before this top-level item and the rest of its final line.
    /// The first item leaves the file header alone.
    ///
    /// For `fn a() {} fn b() {}`, `a` already owns the whole line.
    /// Give `b` an empty span without scanning the same line again.
    pub(crate) fn push_top_level(mut self, source: &str, items: &mut Vec<Self>) {
        if let Some(previous) = items.last() {
            self.start = previous.end;
        }

        if self.end < self.start {
            self.end = self.start;
        } else {
            self.end = end_past_newline(source, self.end);
        }

        items.push(self);
    }

    /// Start with the span and kind every declaration needs.
    /// Parsers fill in only the facts their language and declaration support.
    pub(crate) fn at(kind: ItemKind, span: Range<usize>, start_line: usize) -> Self {
        Self {
            start: span.start,
            end: span.end,
            start_line,
            kind,
            name: None,
            impl_target: None,
            is_test_module: false,
            is_inline: false,
            is_trait_impl: false,
            visibility: None,
            doc_comments: Vec::new(),
            returns_result: false,
            result_error_type: None,
            params: Vec::new(),
            return_kind: ReturnKind::NoValue,
            has_simple_body: false,
            is_test_fn: false,
            has_summary_comment: false,
            region: 0,
            members: Vec::new(),
        }
    }

    /// Get the declaration kind used for ordering and diagnostics.
    ///
    /// # Returns
    ///
    /// The [`ItemKind`] assigned by the parser.
    #[inline]
    pub fn kind(&self) -> &ItemKind {
        &self.kind
    }

    /// Get the declared name.
    ///
    /// # Returns
    ///
    /// The declared name, or [`None`] for unnamed items such as Rust impls.
    /// Use [`Self::impl_target_name`] for the type an impl belongs to.
    #[inline]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// True if this item is a function.
    #[inline]
    pub fn is_fn(&self) -> bool {
        self.kind == ItemKind::Fn
    }

    /// The target type name for an impl block, if any.
    ///
    /// # Returns
    ///
    /// The impl target's type name, or `None` for non-impl items.
    #[inline]
    pub fn impl_target_name(&self) -> Option<&str> {
        self.impl_target.as_deref()
    }

    /// True if this is a `mod` item gated by `#[cfg(test)]`.
    #[inline]
    pub fn is_test_module(&self) -> bool {
        self.is_test_module
    }

    /// True only for inline `mod x { ... }` definitions (body present); false
    /// for file-based `mod x;` declarations and every non-mod item.
    #[inline]
    pub fn is_inline(&self) -> bool {
        self.is_inline
    }

    /// True for `impl Trait for Type` (trait impl), false for `impl Type` (inherent).
    #[inline]
    pub fn is_trait_impl(&self) -> bool {
        self.is_trait_impl
    }

    /// Get the visibility used for ordering and documentation checks.
    ///
    /// # Returns
    ///
    /// An unmarked Rust function has `Some(VisibilityTier::Private)`.
    /// An `impl` block has [`None`] because it cannot carry a visibility modifier.
    #[inline]
    pub fn visibility(&self) -> Option<VisibilityTier> {
        self.visibility
    }

    /// Read leading documentation in source order.
    ///
    /// # Returns
    ///
    /// Both `/// foo` and `#[doc = " foo"]` yield `" foo"`, including the space.
    /// Undocumented items have an empty slice.
    pub fn doc_comments(&self) -> &[String] {
        &self.doc_comments
    }

    /// True for fn items whose return type path ends in `Result`
    /// (a `-> Result<...>` signature).
    #[inline]
    pub fn returns_result(&self) -> bool {
        self.returns_result
    }

    /// Final path segment of the `Result` error type, if any.
    ///
    /// `None` for non-fn items, fns not returning `Result`, and non-path
    /// error types. This is a name only: resolving it to a type is the
    /// caller's job (DOC008 matches it against same-file top-level enums).
    ///
    /// # Returns
    ///
    /// `Some("Error")` for `Result<T, crate::Error>`.
    /// A qualified foreign path such as `std::io::Error` yields [`None`].
    #[inline]
    pub fn result_error_type(&self) -> Option<&str> {
        self.result_error_type.as_deref()
    }

    /// Get named parameters, excluding `self` and destructuring patterns.
    ///
    /// # Returns
    ///
    /// `fn put(&mut self, key: K, value: V)` yields `["key", "value"]`.
    /// Items without named parameters have an empty slice.
    #[inline]
    pub fn params(&self) -> &[String] {
        &self.params
    }

    /// The declared return type's [`ReturnKind`].
    ///
    /// # Returns
    ///
    /// The classification recorded at parse time, or set later via
    /// [`SourceItem::with_return_kind`].
    #[inline]
    pub fn return_kind(&self) -> ReturnKind {
        self.return_kind
    }

    /// True for fn items carrying a test marker: `#[test]`, `#[...::test]`,
    /// `#[rstest]`, `#[...::rstest]`, `#[test_case]`, or `#[...::test_case]`.
    #[inline]
    pub fn is_test_fn(&self) -> bool {
        self.is_test_fn
    }

    /// Check for a summary above the item or its first attribute.
    ///
    /// # Returns
    ///
    /// `true` for a line or block comment with no intervening blank line.
    #[inline]
    pub fn has_summary_comment(&self) -> bool {
        self.has_summary_comment
    }

    /// Locate the first line a diagnostic should point to.
    ///
    /// # Returns
    ///
    /// One-based line of the first doc comment, attribute or declaration.
    /// Leading blank lines in [`Self::start`] do not affect this choice.
    #[inline]
    pub fn start_line(&self) -> usize {
        self.start_line
    }

    /// The preprocessor region id of this item.
    ///
    /// Reordering permutes items only within one region, so no item
    /// crosses a preprocessor conditional boundary. `0` for languages
    /// without preprocessor conditionals (Rust).
    ///
    /// # Returns
    ///
    /// The region id this item belongs to.
    #[inline]
    pub fn region(&self) -> u32 {
        self.region
    }

    /// Get the members available for reordering inside this declaration.
    ///
    /// # Returns
    ///
    /// [`TypeMember`] entries in source order.
    ///
    /// An empty slice can mean the body must stay intact, as with a C# `#if`.
    /// Rust reorders top-level items only and always leaves this slice empty.
    pub fn members(&self) -> &[TypeMember] {
        &self.members
    }

    /// Set the preprocessor region id (see [`SourceItem::region`]).
    ///
    /// # Arguments
    ///
    /// - `region` - the preprocessor region id to assign to this item.
    pub fn with_region(mut self, region: u32) -> Self {
        self.region = region;
        self
    }

    /// Attach in-type members (see [`SourceItem::members`]).
    ///
    /// # Arguments
    ///
    /// - `members` - the in-type members to attach, replacing any existing
    ///   ones.
    pub fn with_members(mut self, members: Vec<TypeMember>) -> Self {
        self.members = members;
        self
    }

    /// Set the fn's return-type classification
    /// (see [`SourceItem::return_kind`]).
    ///
    /// # Arguments
    ///
    /// - `kind` - the return-type classification to assign.
    pub fn with_return_kind(mut self, kind: ReturnKind) -> Self {
        self.return_kind = kind;
        self
    }

    /// Set the `Result` error type's final path segment
    /// (see [`SourceItem::result_error_type`]).
    ///
    /// # Arguments
    ///
    /// - `error_type` - the error type's final path segment to set; `None`
    ///   clears it.
    pub fn with_result_error_type(mut self, error_type: Option<String>) -> Self {
        self.result_error_type = error_type;
        self
    }

    /// Set whether a comment sits above the item's attributes
    /// (see [`SourceItem::has_summary_comment`]).
    ///
    /// # Arguments
    ///
    /// - `value` - whether a comment sits above the item's attributes.
    pub fn with_summary_comment(mut self, value: bool) -> Self {
        self.has_summary_comment = value;
        self
    }

    #[allow(clippy::too_many_arguments)]
    /// Create a parsed item in region `0` with no attached members.
    /// Use [`Self::with_region`] and [`Self::with_members`] for C# declarations.
    ///
    /// # Arguments
    ///
    /// - `start`/`end`/`start_line` - item byte offsets (start including
    ///   prefix comments) and its 1-based start line.
    /// - `kind`/`name`/`impl_target` - the item's kind and name (name absent
    ///   if none), and for impl blocks the target type name.
    /// - `is_test_module`/`is_inline`/`is_trait_impl` - the item's test-module,
    ///   inline-`mod`, and trait-impl markers.
    /// - `visibility` - the item's visibility tier, when its kind has one.
    /// - `doc_comments`/`returns_result` - doc lines in order; `Result` return.
    /// - `params`/`is_test_fn` - named parameter idents (no `self`), and
    ///   whether the fn carries a test marker.
    pub fn new(
        start: usize,
        end: usize,
        start_line: usize,
        kind: ItemKind,
        name: Option<String>,
        impl_target: Option<String>,
        is_test_module: bool,
        is_inline: bool,
        is_trait_impl: bool,
        visibility: Option<VisibilityTier>,
        doc_comments: Vec<String>,
        returns_result: bool,
        params: Vec<String>,
        is_test_fn: bool,
    ) -> Self {
        Self {
            name,
            impl_target,
            is_test_module,
            is_inline,
            is_trait_impl,
            visibility,
            doc_comments,
            returns_result,
            params,
            is_test_fn,
            ..Self::at(kind, start..end, start_line)
        }
    }
}

impl fmt::Debug for ParseResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParseResult")
            .field("items", &self.items)
            .field("source", &self.source)
            .field("preamble_end", &self.preamble_end)
            .field("trailer_start", &self.trailer_start)
            // `tree` is intentionally omitted: its `Debug` output is verbose and
            // the syntax tree is already represented by `items` + `source`.
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// New items carry region `0` and no members; the builders override
    /// both.
    ///
    /// The Rust parse relies on the defaults (no preprocessor
    /// conditionals, no in-type reordering).
    #[test]
    fn region_and_members_default_then_override() {
        let item = SourceItem::new(
            0,
            10,
            1,
            ItemKind::Fn,
            Some("a".into()),
            None,
            false,
            false,
            false,
            Some(VisibilityTier::Private),
            Vec::new(),
            false,
            Vec::new(),
            false,
        );

        assert_eq!(item.region(), 0, "region defaults to 0");
        assert!(item.members().is_empty(), "no members by default");

        let member = TypeMember::new(9, 18, 2, ItemKind::Fn, Some("helper".into()));
        let item = item.with_region(2).with_members(vec![member]);

        assert_eq!(item.region(), 2);
        assert_eq!(item.members().len(), 1);
        assert_eq!(item.members()[0].name(), Some("helper"));
        assert_eq!(item.members()[0].region(), 2);
        assert_eq!(item.members()[0].kind(), &ItemKind::Fn);
    }
}
