//! Topological sort of named items by reference edges (Kahn's algorithm).
//!
//! [`toposort`] returns a reading order where callers precede callees;
//! [`TieBreak`] controls how zero-in-degree and cycle nodes are ordered.
//! `main` is always seeded first regardless of in-degree.
//!
//! [`with_references`] also puts helpers in the order they are first called.
//!
//! The per-phase sorts in [`compute_order`] call this
//! with the tie-break their language profile selected via
//! [`PhaseStrategy::Dependency`].
//!
//! [`compute_order`]: crate::rules::transform::reorder::graph::compute_order
//! [`PhaseStrategy::Dependency`]: crate::rules::transform::reorder::graph::PhaseStrategy::Dependency

use core::cmp::Reverse;
use std::collections::BinaryHeap;

/// Tracks the order helpers are first called in, across related groups.
pub(super) struct ReferenceOrder {
    targets: Vec<Vec<usize>>,
    ranks: Vec<usize>,
    next: usize,
}

/// Tie-breaking strategy for topological sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieBreak {
    /// Sort zero-in-degree nodes alphabetically by name.
    Alphabetical,

    /// Keep original file order for zero-in-degree nodes.
    Stable,
}

impl ReferenceOrder {
    /// Creates the tracker with no helpers called yet.
    ///
    /// # Arguments
    ///
    /// - `len`: number of items in the file or type body.
    /// - `edges`: `(referencer, referenced)` pairs, in source order per caller.
    ///
    /// # Returns
    ///
    /// A tracker that ranks each helper when its first caller is placed.
    pub(super) fn new(len: usize, edges: &[(usize, usize)]) -> Self {
        let mut targets = vec![Vec::new(); len];
        for &(from, to) in edges {
            if from < len && to < len {
                targets[from].push(to);
            }
        }

        Self {
            targets,
            ranks: vec![usize::MAX; len],
            next: 0,
        }
    }

    fn record_references(&mut self, caller: usize) {
        for &target in &self.targets[caller] {
            if self.ranks[target] == usize::MAX {
                self.ranks[target] = self.next;
                self.next += 1;
            }
        }
    }
}

/// Compute a topological ordering of item indices by reference dependencies.
///
/// # Arguments
///
/// - `names` - the item names in original file order (borrowed); index `i`
///   corresponds to the value being sorted.
/// - `edges` - reference dependency edges as `(referencer_position,
///   referenced_position)` pairs, already filtered to positions within this
///   phase.
/// - `tie_break` - controls ordering of zero-in-degree nodes and cycle nodes.
///
/// # Returns
///
/// The permutation: `order[i]` is the `names` index of the item at output
/// position `i`.
///
/// # Ordering guarantees
///
/// 1. **Entry points first.** `main` sorts before all other functions
///    regardless of in-degree. Other functions with zero in-degree also
///    sort before remaining functions.
/// 2. **Callers before callees.** If `foo` calls `bar`, `foo` appears before
///    `bar` in the output.
/// 3. **Mutual recursion preserved.** Functions in a cycle stay as a contiguous
///    block. With `Alphabetical` tie-break, cycles are sorted alphabetically.
/// 4. **Unrelated functions stable.** Functions with no calls between them
///    are ordered by the tie-break strategy.
pub fn toposort(names: &[&str], edges: &[(usize, usize)], tie_break: TieBreak) -> Vec<usize> {
    with_references(names, edges, tie_break, None)
}

/// [`toposort`], but helpers can follow the order they are first called in.
///
/// # Arguments
///
/// - `names` - the item names in original file order.
/// - `edges` - `(referencer_position, referenced_position)` pairs within
///   this phase.
/// - `tie_break` - controls ordering of zero-in-degree nodes and cycle nodes.
/// - `references` - the group's item indices and the shared first-call
///   tracker; `None` behaves exactly like [`toposort`].
///
/// # Returns
///
/// The permutation: `order[i]` is the `names` index of the item at output
/// position `i`.
///
/// # Remarks
///
/// With a tracker, `main` still comes first and callers still precede callees.
/// When several items are ready, the one called first goes next.
///
/// `tie_break` orders items nobody has called yet.
pub(super) fn with_references(
    names: &[&str],
    edges: &[(usize, usize)],
    tie_break: TieBreak,
    mut references: Option<(&[usize], &mut ReferenceOrder)>,
) -> Vec<usize> {
    let n = names.len();

    // Build adjacency list: caller -> Vec<callee>. Edges are already phase
    // positions, so no name-string lookup is needed here.
    let mut callees = vec![Vec::new(); n];
    let mut callers_left = vec![0; n];
    for &(caller, callee) in edges {
        if caller < n && callee < n {
            callees[caller].push(callee);
            callers_left[callee] += 1;
        }
    }

    let mut order = Vec::with_capacity(n);
    let mut placed = vec![false; n];

    // ── Phase 1: entry points first ──────────────────────────────────
    // Seed with `main` first, regardless of in-degree.
    if let Some(main) = names.iter().position(|&name| name == "main") {
        order.push(main);
        placed[main] = true;

        if let Some((group, references)) = &mut references {
            references.record_references(group[main]);
        }

        for &callee in &callees[main] {
            callers_left[callee] -= 1;
        }
    }

    // ── Phase 2: standard Kahn iteration ─────────────────────────────
    let name_key = |item: usize| match tie_break {
        TieBreak::Alphabetical => names[item],
        TieBreak::Stable => "",
    };

    let mut ready = BinaryHeap::new();
    for (item, &count) in callers_left.iter().enumerate() {
        if count == 0 && !placed[item] {
            let priority = match &references {
                Some((group, references)) => references.ranks[group[item]],
                None => 0,
            };

            ready.push(Reverse((priority, name_key(item), item)));
        }
    }

    while let Some(Reverse((priority, _, caller))) = ready.pop() {
        placed[caller] = true;
        order.push(caller);

        if let Some((group, references)) = &mut references {
            references.record_references(group[caller]);
        }

        for &callee in &callees[caller] {
            callers_left[callee] -= 1;

            if callers_left[callee] == 0 && !placed[callee] {
                let priority = match &references {
                    // We placed every local caller, so the callee's rank is final.
                    Some((group, references)) => references.ranks[group[callee]],
                    // Finish the current batch before picking up newly ready items.
                    None => priority + 1,
                };

                ready.push(Reverse((priority, name_key(callee), callee)));
            }
        }
    }

    // ── Phase 3: remaining nodes (cycles) in sorted order ────────────
    let mut remaining: Vec<_> = (0..n).filter(|&item| !placed[item]).collect();

    if tie_break == TieBreak::Alphabetical {
        remaining.sort_unstable_by_key(|&item| (names[item], item));
    }

    if let Some((group, references)) = &mut references {
        for &item in &remaining {
            references.record_references(group[item]);
        }
    }

    order.extend(remaining);
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A → B → C linear chain: A calls B, B calls C.
    /// Expected order: A, B, C.
    #[test]
    fn test_linear_chain() {
        let fns = vec!["a", "b", "c"];

        // (a,b)=(0,1), (b,c)=(1,2)
        let edges: Vec<(usize, usize)> = vec![(0, 1), (1, 2)];

        let order = toposort(&fns, &edges, TieBreak::Stable);

        assert_eq!(order, vec![0, 1, 2]);
    }

    /// Diamond: A calls B and C; B and C both call D.
    #[test]
    fn test_diamond() {
        let fns = vec!["a", "b", "c", "d"];

        // a=0,b=1,c=2,d=3
        let edges: Vec<(usize, usize)> = vec![(0, 1), (0, 2), (1, 3), (2, 3)];

        let order = toposort(&fns, &edges, TieBreak::Stable);

        let a_pos = order.iter().position(|&i| i == 0).unwrap();
        let b_pos = order.iter().position(|&i| i == 1).unwrap();
        let c_pos = order.iter().position(|&i| i == 2).unwrap();
        let d_pos = order.iter().position(|&i| i == 3).unwrap();

        assert!(a_pos < b_pos, "a must be before b");
        assert!(a_pos < c_pos, "a must be before c");
        assert!(b_pos < d_pos, "b must be before d");
        assert!(c_pos < d_pos, "c must be before d");
    }

    /// Without reference ranks, finish each batch of ready items first.
    #[test]
    fn should_finish_each_batch_without_reference_order() {
        // Arrange
        // `build` calls `apply`, but `run` is already ready.
        let names = ["apply", "build", "run"];
        let edges = [(1, 0)];

        // Act
        let order = toposort(&names, &edges, TieBreak::Alphabetical);

        // Assert
        assert_eq!(order, [1, 2, 0]);
    }

    /// `main` should sort first even when another function calls it.
    #[test]
    fn should_put_main_first_when_called() {
        // Arrange
        // `run` calls `main`.
        let names = ["run", "main"];
        let edges = [(0, 1)];

        // Act
        let order = toposort(&names, &edges, TieBreak::Stable);

        // Assert
        assert_eq!(order, [1, 0]);
    }

    /// A ↔ B mutual recursion.
    #[test]
    fn test_mutual_recursion_block() {
        let fns = vec!["a", "b", "c"];

        // a=0,b=1,c=2; (a,b)=(0,1), (b,a)=(1,0)
        let edges: Vec<(usize, usize)> = vec![(0, 1), (1, 0)];

        let order = toposort(&fns, &edges, TieBreak::Stable);

        let c_pos = order.iter().position(|&i| i == 2).unwrap();
        let a_pos = order.iter().position(|&i| i == 0).unwrap();
        let b_pos = order.iter().position(|&i| i == 1).unwrap();

        assert!(
            c_pos < a_pos,
            "c (zero in-degree) must appear before cycle block"
        );
        assert!(
            c_pos < b_pos,
            "c (zero in-degree) must appear before cycle block"
        );

        let diff = a_pos.abs_diff(b_pos);
        assert_eq!(diff, 1, "a and b must be adjacent (mutual recursion block)");
        assert!(
            a_pos < b_pos,
            "a must stay before b (original file order in cycle)"
        );
    }

    /// Functions with no calls between them should keep their original file order.
    #[test]
    fn test_unrelated_fns_stable() {
        let fns = vec!["a", "b", "c"];
        let edges: Vec<(usize, usize)> = vec![];

        let order = toposort(&fns, &edges, TieBreak::Stable);
        assert_eq!(order, vec![0, 1, 2]);
    }

    /// `toposort` with `Alphabetical` tie-break sorts independent items by name.
    #[test]
    fn test_toposort_alphabetical_tie_break() {
        let fns = vec!["zebra", "alpha", "moon"];
        let edges: Vec<(usize, usize)> = vec![];

        let order = toposort(&fns, &edges, TieBreak::Alphabetical);

        let names: Vec<&str> = order.iter().map(|&i| fns[i]).collect();
        assert_eq!(names, vec!["alpha", "moon", "zebra"]);
    }

    /// `toposort` with `Stable` tie-break preserves original file order for
    /// independent items.
    #[test]
    fn test_toposort_stable_tie_break() {
        let fns = vec!["zebra", "alpha", "moon"];
        let edges: Vec<(usize, usize)> = vec![];

        let order = toposort(&fns, &edges, TieBreak::Stable);

        let names: Vec<&str> = order.iter().map(|&i| fns[i]).collect();
        assert_eq!(names, vec!["zebra", "alpha", "moon"]);
    }

    /// `toposort` with `Alphabetical` sorts cycle members alphabetically.
    #[test]
    fn test_toposort_alphabetical_cycles() {
        let fns = vec!["z", "a", "m"];

        // z=0, a=1, m=2; (z,a)=(0,1), (a,z)=(1,0)
        let edges: Vec<(usize, usize)> = vec![(0, 1), (1, 0)];

        let order = toposort(&fns, &edges, TieBreak::Alphabetical);

        let names: Vec<&str> = order.iter().map(|&i| fns[i]).collect();

        // m has zero in-degree, appears first (alphabetically it's the only one)
        assert_eq!(names[0], "m");

        // a and z form a cycle, alphabetical: a before z
        assert_eq!(names[1], "a");
        assert_eq!(names[2], "z");
    }

    /// File with no cross-function calls: identity ordering.
    #[test]
    fn test_no_calls() {
        let fns = vec!["main", "helper_a", "helper_b"];
        let edges: Vec<(usize, usize)> = vec![];

        let order = toposort(&fns, &edges, TieBreak::Stable);

        assert_eq!(order[0], 0, "main should be first");
        let remaining: Vec<usize> = order[1..].to_vec();
        assert_eq!(remaining, vec![1, 2]);
    }
}
