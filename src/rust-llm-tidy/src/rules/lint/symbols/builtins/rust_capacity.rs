//! Built-in Rust PERF001 reminders, kept apart from the matcher for
//! easy auditing.
//!
//! Scope: standard-library containers with a capacity-setting
//! alternative (`new` -> `with_capacity`). Containers without one
//! (`LinkedList`, `BTreeMap`, `BTreeSet`) stay out.
//!
//! Every message follows the shared diagnostic shape: finding, `Why:`,
//! `Suggestions:`.

use crate::config::{CompiledSymbolRule, SymbolLanguage};

/// Constructor names and guidance, in first-match order.
const REMINDERS: &[(&str, &str)] = &[
    (
        "Vec::new",
        concat!(
            "`Vec::new()` starts with zero capacity.\n\n",
            "Why: The vector may need several allocations as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `Vec::with_capacity(count)`.\n",
            "- Otherwise, keep `Vec::new()`. Guessing too high wastes memory."
        ),
    ),
    (
        "String::new",
        concat!(
            "`String::new()` starts with zero capacity.\n\n",
            "Why: The string may need several allocations as you add text.\n\n",
            "Suggestions:\n",
            "- If you know the length in bytes, try `String::with_capacity(len)`.\n",
            "- Otherwise, keep `String::new()`. Guessing too high wastes memory."
        ),
    ),
    (
        "VecDeque::new",
        concat!(
            "`VecDeque::new()` starts with zero capacity.\n\n",
            "Why: The queue may need several allocations as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `VecDeque::with_capacity(count)`.\n",
            "- Otherwise, keep `VecDeque::new()`. Guessing too high wastes memory."
        ),
    ),
    (
        "BinaryHeap::new",
        concat!(
            "`BinaryHeap::new()` starts with zero capacity.\n\n",
            "Why: The heap may need several allocations as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `BinaryHeap::with_capacity(count)`.\n",
            "- Otherwise, keep `BinaryHeap::new()`. Guessing too high wastes memory."
        ),
    ),
    (
        "HashMap::new",
        concat!(
            "`HashMap::new()` starts with zero capacity.\n\n",
            "Why: The map may need to rehash its keys each time it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of keys, try `HashMap::with_capacity(count)`.\n",
            "- Otherwise, keep `HashMap::new()`. Guessing too high wastes memory."
        ),
    ),
    (
        "HashSet::new",
        concat!(
            "`HashSet::new()` starts with zero capacity.\n\n",
            "Why: The set may need to rehash its items each time it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of unique items, try `HashSet::with_capacity(count)`.\n",
            "- Otherwise, keep `HashSet::new()`. Guessing too high wastes memory."
        ),
    ),
];

/// Built-in Rust reminders enabled by the PERF001 family.
pub(super) fn reminders() -> Vec<CompiledSymbolRule> {
    REMINDERS
        .iter()
        .map(|(symbol, message)| super::capacity_reminder(SymbolLanguage::Rust, symbol, message))
        .collect()
}
