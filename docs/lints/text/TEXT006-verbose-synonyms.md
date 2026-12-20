# TEXT006 - verbose synonyms

**Hint** · Reports on all lines by default

Consider shorter wording when it preserves the meaning.

```text
Before: We utilize this helper in order to show the value.
After:  We use this helper to show the value.
```

Keep precise technical terms.  
For example, `canonical form` can mean that equivalent values share one
representation.  
`Usual form` loses that guarantee.

- The first match on each line wins, with ties going to the longest phrase.
- Matching ignores ASCII case and uses only forms in the [wording dictionary].
  Letters, digits and `_` extend a word.
- Phrases can span spaces but not punctuation, code or line breaks.
  The check skips inline code and code blocks.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT006 README.md
README.md:1: hint[TEXT006]: wording has a simpler alternative: `utilize`.
Why: Unnecessary formal wording and framing can make the point harder to understand.
Suggestions:
  - Before: `utilize`
  - After: `use`
  - Preserve meaning and adjust grammar to fit.
  - Use the alternative only if it preserves technical meaning, uncertainty, and required wording. (file)
```

For `Use the canonical form.` the advice depends on the meaning:

```text
$ rust-llm-tidy --no-config --include TEXT006 guide.md
guide.md:1: hint[TEXT006]: wording has a simpler alternative: `canonical`.
Why: Unnecessary formal wording and framing can make the point harder to understand.
Suggestions:
  - Before: `canonical`
  - After: `standard` or `usual`, depending on meaning; keep and explain precise technical uses such as `canonical form`
  - Preserve meaning and adjust grammar to fit.
  - Use the alternative only if it preserves technical meaning, uncertainty, and required wording. (file)
```

[wording dictionary]: ../../../src/rust-llm-tidy/src/rules/lint/text/text006_verbose_synonyms/suggestions.rs