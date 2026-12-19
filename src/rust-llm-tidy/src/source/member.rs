//! Locate declarations that can move inside a C# namespace or type.

use crate::source::kind::ItemKind;

/// One declaration inside the body of a [`crate::source::SourceItem`].
///
/// The C# parser records members only when it can move them as whole lines.
/// It keeps the body intact if a directive intervenes or two members share a line.
///
/// Rust reorders whole `impl` blocks, so it leaves the member list empty.
///
/// ```csharp
/// class Counter
/// {
///     int count;
///
///     // Reset the counter.
///     void Reset() { count = 0; }
/// }
/// ```
///
/// `Reset` starts just after the newline following `int count;`.
/// The blank line and comment move with `Reset`, while both braces stay in place.
#[derive(Debug, Clone)]
pub struct TypeMember {
    /// Start byte in the full source, including leading comments and blank lines.
    pub start: usize,

    /// Exclusive end byte after the trailing newline, where the next span starts.
    pub end: usize,

    /// Members can only trade places within the same preprocessor region.
    region: u32,

    /// The declaration kind, such as [`ItemKind::Fn`] for `Reset` above.
    kind: ItemKind,

    /// The first variable names a multi-field declaration: `x` in `int x, y;`.
    name: Option<String>,
}

impl TypeMember {
    /// Create a member entry.
    ///
    /// # Arguments
    ///
    /// - `start` / `end`: byte span including comments and the trailing newline.
    /// - `region`: preprocessor region id at the declaration line.
    /// - `kind` / `name`: declaration kind and optional name.
    pub fn new(
        start: usize,
        end: usize,
        region: u32,
        kind: ItemKind,
        name: Option<String>,
    ) -> Self {
        Self {
            start,
            end,
            region,
            kind,
            name,
        }
    }

    /// Classify this declaration for reordering.
    ///
    /// # Returns
    ///
    /// The parser's [`ItemKind`], e.g. [`ItemKind::Property`] for an indexer.
    #[inline]
    pub fn kind(&self) -> &ItemKind {
        &self.kind
    }

    /// Get the declared name.
    ///
    /// # Returns
    ///
    /// The member name or operator token, or [`None`] for unnamed members.
    #[inline]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Identify which members can move together.
    ///
    /// # Returns
    ///
    /// Region id at the declaration, or `0` without preprocessor conditionals.
    #[inline]
    pub fn region(&self) -> u32 {
        self.region
    }
}
