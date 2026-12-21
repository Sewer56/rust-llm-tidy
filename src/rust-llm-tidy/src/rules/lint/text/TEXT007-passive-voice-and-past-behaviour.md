# TEXT007 - passive voice and past behaviour

**AI reminder** · Reports only on changed lines by default

<!-- guidance -->

Say who does what and how the code works today.

Example:

```text
Before: Errors are returned by the scanner.
After:  The scanner returns errors.

Before: The parser no longer rejects empty files.
After:  The parser accepts empty files.
```

Why: Readers need to know what to expect when they use the code.

Suggestions:
- Check the code before you rewrite the sentence.
- Name who does the work only if you know.
- Keep facts about state and past events that matter at runtime.
- Describe current limits and guarantees without a history of changes.
- Put changes that affect existing callers in migration notes.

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
