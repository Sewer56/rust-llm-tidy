//! Built-in C# PERF001 reminders, kept apart from the matcher for easy
//! auditing.
//!
//! Scope: standard collections with a capacity constructor. Linked,
//! tree-based, immutable, and concurrent collections stay out; their
//! construction semantics need separate consideration.
//!
//! Every message follows the shared diagnostic shape: finding, `Why:`,
//! `Suggestions:`.

use crate::config::{CompiledSymbolRule, SymbolLanguage};

/// Constructor names and guidance, in first-match order.
const REMINDERS: &[(&str, &str)] = &[
    (
        "List::new",
        concat!(
            "`new List<T>()` starts with zero capacity.\n\n",
            "Why: The list may copy its items several times as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `new List<T>(count)`.\n",
            "- Otherwise, keep `new List<T>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "Dictionary::new",
        concat!(
            "`new Dictionary<K, V>()` starts with zero capacity.\n\n",
            "Why: The dictionary may move its entries each time it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of keys, try `new Dictionary<K, V>(count)`.\n",
            "- Otherwise, keep `new Dictionary<K, V>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "HashSet::new",
        concat!(
            "`new HashSet<T>()` starts with zero capacity.\n\n",
            "Why: The set may move its items each time it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of unique items, try `new HashSet<T>(count)`.\n",
            "- Otherwise, keep `new HashSet<T>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "Queue::new",
        concat!(
            "`new Queue<T>()` uses the default capacity.\n\n",
            "Why: The queue may copy its items several times as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `new Queue<T>(count)`.\n",
            "- Otherwise, keep `new Queue<T>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "Stack::new",
        concat!(
            "`new Stack<T>()` uses the default capacity.\n\n",
            "Why: The stack may copy its items several times as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `new Stack<T>(count)`.\n",
            "- Otherwise, keep `new Stack<T>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "PriorityQueue::new",
        concat!(
            "`new PriorityQueue<TElement, TPriority>()` starts with zero capacity.\n\n",
            "Why: The queue may copy its items several times as it grows.\n\n",
            "Suggestions:\n",
            "- For a known count, try `new PriorityQueue<TElement, TPriority>(count)`.\n",
            "- Otherwise, keep the default. Guessing too high wastes memory."
        ),
    ),
    (
        "SortedList::new",
        concat!(
            "`new SortedList<K, V>()` starts with zero capacity.\n\n",
            "Why: The list may copy its keys and values several times as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of keys, try `new SortedList<K, V>(count)`.\n",
            "- Otherwise, keep `new SortedList<K, V>()`. Guessing too high wastes memory."
        ),
    ),
    (
        "ArrayList::new",
        concat!(
            "`new ArrayList()` starts with zero capacity.\n\n",
            "Why: The list may copy its items several times as it grows.\n\n",
            "Suggestions:\n",
            "- If you know the item count, try `new ArrayList(count)`.\n",
            "- Otherwise, keep `new ArrayList()`. Guessing too high wastes memory."
        ),
    ),
    (
        "Hashtable::new",
        concat!(
            "`new Hashtable()` uses the default capacity.\n\n",
            "Why: The table may move its entries each time it grows.\n\n",
            "Suggestions:\n",
            "- If you know the number of keys, try `new Hashtable(count)`.\n",
            "- Otherwise, keep `new Hashtable()`. Guessing too high wastes memory."
        ),
    ),
    (
        "StringBuilder::new",
        concat!(
            "`new StringBuilder()` uses the default capacity.\n\n",
            "Why: Appending text may require several new buffers.\n\n",
            "Suggestions:\n",
            "- If you know the length in `char` values, try `new StringBuilder(length)`.\n",
            "- Otherwise, keep `new StringBuilder()`. Guessing too high wastes memory."
        ),
    ),
];

/// Built-in C# reminders enabled by the PERF001 family.
pub(super) fn reminders() -> Vec<CompiledSymbolRule> {
    REMINDERS
        .iter()
        .map(|(symbol, message)| super::capacity_reminder(SymbolLanguage::Csharp, symbol, message))
        .collect()
}
