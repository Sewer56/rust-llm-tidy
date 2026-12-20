# TEXT005 - fenced code block without a language tag

**Warning** · Reports on all lines by default

<!-- guidance -->

Tag each opening fence with its language.
A missing tag or the exact tag `ignore` triggers a warning.

Before:

````markdown
~~~
cargo build
~~~

~~~ignore
cargo test
~~~
````

After:

````markdown
~~~sh
cargo build
~~~

~~~sh
cargo test
~~~
````

Why: Language tags enable syntax highlighting. Bare `ignore` skips Rust
doctest compilation and execution.

Suggestions:
- Prefer compilable Rust examples tagged `rust` and tested with doctests.
- Use `rust,ignore` only when a doctest genuinely cannot compile or run;
  explain why.
- Tag other languages accurately, such as `sh`; reserve `text` for plain text.

<!-- /guidance -->

The check skips closing fences, indented code and C# XML docs.
It accepts other tags, including `rust,ignore`, `ignore,foo` and `Ignore`,
without compiling the example.
