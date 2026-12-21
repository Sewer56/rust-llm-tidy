//! Character blacklists with user-owned diagnostic titles and messages.

use anyhow::bail;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// One TEXT009 blacklist entry. Each character shares the title and message.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForbiddenCharacterRule {
    /// Unicode scalar values to reject in text, not strings or sequences.
    pub characters: Vec<char>,

    /// Nonblank diagnostic title.
    pub title: Box<str>,

    /// Complete nonblank rewrite guidance, preserved verbatim.
    pub message: Box<str>,

    /// Select documentation and ordinary comments independently.
    #[serde(default)]
    pub scope: ForbiddenCharacterScope,
}

/// TEXT009 entry applicability; omitted fields enable their category.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ForbiddenCharacterScope {
    /// Documentation files, doc comments, docstrings, and doc attributes.
    pub docs: bool,

    /// Ordinary standalone, trailing, and block comments.
    pub comments: bool,
}

impl Default for ForbiddenCharacterScope {
    fn default() -> Self {
        Self {
            docs: true,
            comments: true,
        }
    }
}

/// Default style policy; custom lists replace it, including an empty list.
pub(crate) fn defaults() -> &'static [ForbiddenCharacterRule] {
    static RULES: LazyLock<Vec<ForbiddenCharacterRule>> = LazyLock::new(|| {
        vec![
            ForbiddenCharacterRule {
                characters: vec!['\u{2014}'],
                title: "Use natural phrasing without em dashes".into(),
                message: concat!(
                    "Why: A long aside can interrupt the main point.\n\n",
                    "Suggestions:\n",
                    "- Start a new sentence if the dash introduces a second idea.\n",
                    "- For a short aside, try commas or parentheses.\n",
                    "- Read it back to check that the meaning hasn't changed."
                )
                .into(),
                scope: ForbiddenCharacterScope::default(),
            },
            ForbiddenCharacterRule {
                characters: vec!['\u{2013}'],
                title: "Use plain punctuation instead of en dashes".into(),
                message: concat!(
                    "Why: A dash between numbers can look like a minus sign.\n\n",
                    "Suggestions:\n",
                    "- Write ranges with `to`, as in `2 to 5 seconds`.\n",
                    "- For other uses, choose plain punctuation that keeps the meaning."
                )
                .into(),
                scope: ForbiddenCharacterScope::default(),
            },
            ForbiddenCharacterRule {
                characters: vec!['\u{2018}', '\u{2019}'],
                title: "Use straight single quotes and apostrophes".into(),
                message: concat!(
                    "Why: Curly quotes can break commands that readers copy.\n\n",
                    "Suggestions:\n",
                    "- Use `'` for single quotes and apostrophes without changing the words."
                )
                .into(),
                scope: ForbiddenCharacterScope::default(),
            },
            ForbiddenCharacterRule {
                characters: vec!['\u{201C}', '\u{201D}'],
                title: "Use straight double quotes".into(),
                message: concat!(
                    "Why: Curly quotes can break commands that readers copy.\n\n",
                    "Suggestions:\n",
                    "- Use `\"` on both sides of the quote without changing the words."
                )
                .into(),
                scope: ForbiddenCharacterScope::default(),
            },
            ForbiddenCharacterRule {
                characters: vec!['\u{2026}'],
                title: "Use plain punctuation instead of the ellipsis character".into(),
                message: concat!(
                    "Why: Searching for `...` won't find a single ellipsis character.\n\n",
                    "Suggestions:\n",
                    "- Use `...` to mark a pause or show where words are missing."
                )
                .into(),
                scope: ForbiddenCharacterScope::default(),
            },
        ]
    });
    &RULES
}

/// Validate entries before file processing so matches have unambiguous guidance.
///
/// # Errors
/// Rejects empty character lists, blank titles/messages, repeated characters
/// within an entry, or characters whose entries enable overlapping scopes.
pub(super) fn validate(rules: &[ForbiddenCharacterRule], base_len: usize) -> anyhow::Result<()> {
    let mut seen = HashSet::new();
    for (index, rule) in rules.iter().enumerate() {
        let (setting, index) = if index < base_len {
            ("forbidden_characters", index)
        } else {
            ("extra_forbidden_characters", index - base_len)
        };

        if rule.characters.is_empty()
            || rule.title.trim().is_empty()
            || rule.message.trim().is_empty()
        {
            bail!("{setting}[{index}] requires nonempty characters and nonblank title and message");
        }

        let mut entry = HashSet::with_capacity(rule.characters.len());
        for &character in &rule.characters {
            if !entry.insert(character)
                || (rule.scope.docs && !seen.insert((character, true)))
                || (rule.scope.comments && !seen.insert((character, false)))
            {
                bail!(
                    "duplicate character U+{:04X} in {setting}[{index}]; list each character once per entry and use non-overlapping scopes",
                    character as u32
                );
            }
        }
    }

    Ok(())
}
