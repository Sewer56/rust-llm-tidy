# TEXT006 - verbose synonyms

**Hint** · Reports on all lines by default

<!-- guidance -->

Consider shorter wording when it preserves the meaning.

```text
Before: We utilize this helper in order to show the value.
After:  We use this helper to show the value.
```

Why: Unnecessary formal wording and framing can make the point harder to
understand.

Suggestions:
- Preserve meaning and adjust grammar to fit.
- Use the alternative only if it preserves technical meaning, uncertainty, and
  required wording.

<!-- /guidance -->

Keep precise technical terms.
For example, `canonical form` can mean that equivalent values share one
representation.
`Usual form` loses that guarantee.

- The first match on each line wins, with ties going to the longest phrase.
- Matching ignores ASCII case and uses only forms in the [wording dictionary].
  Letters, digits and `_` extend a word.
- Phrases can span spaces but not punctuation, code or line breaks.
  The check skips inline code and code blocks.

[wording dictionary]: text006_verbose_synonyms/suggestions.rs
