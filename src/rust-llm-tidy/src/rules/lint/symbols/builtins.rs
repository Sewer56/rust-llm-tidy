//! Built-in symbol policies evaluated by the shared usage engine.

use crate::config::{
    ArrayKind, CompiledSymbolRule, SymbolAction, SymbolLanguage, SymbolMatcher, SymbolTarget,
};
use crate::reporting::Severity;
use crate::rules::registry::CODE_SYM;

#[cfg(test)]
mod capacity_tests;
mod csharp_capacity;
mod rust_capacity;

/// Remind only for explicit sized vectors, without inspecting surrounding loops.
pub(crate) fn array_reminder() -> CompiledSymbolRule {
    CompiledSymbolRule {
        extensions: [false, true],
        text_extensions: None,
        comments: Default::default(),
        array_kind: Some(ArrayKind::ExplicitSizedVector),
        target: SymbolTarget::Usage,
        matcher: SymbolMatcher::Literal("new[]".into()),
        action: SymbolAction::Hint,
        exclude_lints: 0,
        exclude_edits: false,
        exclude_post_process: false,
        title: Some("PERF002: array initialization reminder".into()),
        summary: Some("Check whether the array needs its default values."),
        message: Some(
            concat!(
                "`new T[length]` sets each element to its default value.\n\n",
                "Why: This can cost time if you overwrite the whole array right away.\n\n",
                "Suggestions:\n",
                "- Keep `new` if you need the defaults or use an array initializer.\n",
                "- Only skip clearing if you write every element before any read.\n",
                "- If your runtime supports it, try `GC.AllocateUninitializedArray<T>(length)`.\n",
                "- Measure the difference. The runtime still clears arrays that hold references."
            )
            .into(),
        ),
        scope: None,
        severity: Severity::Reminder,
        zero_arguments: None,
        no_initializer: Some(true),
        capacity_reminder: false,
        code: CODE_SYM,
    }
}

/// Compile the selected language's PERF001 capacity reminders.
pub(crate) fn capacity_reminders(language: SymbolLanguage) -> Vec<CompiledSymbolRule> {
    match language {
        SymbolLanguage::Rust => rust_capacity::reminders(),
        SymbolLanguage::Csharp => csharp_capacity::reminders(),
    }
}

/// Build a literal constructor policy without a separate matching implementation.
fn capacity_reminder(language: SymbolLanguage, symbol: &str, message: &str) -> CompiledSymbolRule {
    CompiledSymbolRule {
        text_extensions: None,
        comments: Default::default(),
        extensions: [
            language == SymbolLanguage::Rust,
            language == SymbolLanguage::Csharp,
        ],
        array_kind: None,
        target: SymbolTarget::Usage,
        matcher: SymbolMatcher::Literal(symbol.into()),
        action: SymbolAction::Hint,
        exclude_lints: 0,
        exclude_edits: false,
        exclude_post_process: false,
        title: Some("PERF001: API performance reminder".into()),
        summary: Some("If you know the size, consider setting the initial capacity."),
        message: Some(message.into()),
        scope: None,
        severity: Severity::Reminder,
        zero_arguments: Some(true),
        no_initializer: (language == SymbolLanguage::Csharp).then_some(true),
        capacity_reminder: true,
        code: CODE_SYM,
    }
}
