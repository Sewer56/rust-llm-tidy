# TEXT007 - passive voice and past behaviour

**AI reminder** · Reports only on changed lines by default

<!-- guidance -->

This AI reminder flags possible passive voice and implementation history.
Check the meaning before rewriting.

```text
Before: Errors are returned by the scanner.
After:  The scanner returns errors.

Before: This no longer panics.
After:  This returns an error. (Only if that's what the code does.)
```

Why: Passive actions can obscure who does what. Readers usually need current
behavior, not implementation history.

Suggestions:
- Check the implementation before rewriting. Keep valid state descriptions
  and runtime history.
- Name the actor and action when known; do not invent an actor.
- State verified current behavior in the present tense. Remove redundant
  `now` or `currently` labels and old/new comparisons.
- Delete a sentence only if it describes implementation history alone.
- Preserve conditions, guarantees, limitations and code identifiers.
- Keep history out of comments and API docs, even in tests and helpers.
  Reserve migration notes for public API compatibility concerns.

<!-- /guidance -->

## Detection details

Each line gets at most one reminder.
Passive voice takes priority over history wording.

- Passive voice: a form of `be` followed by a likely past participle.
  State descriptions such as `is required` and `is deprecated` pass.
- History: `no longer`, `previously` or `prior to this change`.
  Runtime descriptions such as `before validation` pass.

See [detection exceptions] for more examples.

## When to run TEXT007

TEXT007 defaults to changed lines.
Use `--all-lines` or `lint_scopes: {TEXT007: all}` to check whole files.

To turn it off:

```yaml
passive_narration:
  enable: false
```

Explicitly including `TEXT007` overrides this setting, but including `lints`
doesn't.
Exclusions and [reporting scope] still apply.

## Release notes

By default, the history check skips `CHANGELOG*`, `MIGRATION*` and files
under `releases/`, regardless of case.
Passive voice still counts.

To check both in release notes:

```yaml
passive_narration:
  suppress_in_release_notes: false
```

[detection exceptions]: text007_passive_narration/mod.rs
[reporting scope]: ../../../../../../docs/lints.md#reporting-scope
