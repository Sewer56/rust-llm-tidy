# TEXT005 - fenced code block without a language tag

**Warning** · Reports on all lines by default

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

The check skips closing fences, indented code and C# XML docs.  
It accepts other tags, including `rust,ignore`, `ignore,foo` and `Ignore`,
without compiling the example.

## CLI output

```text
$ rust-llm-tidy --no-config --include TEXT005 README.md
README.md:1: warning[TEXT005]: fenced code block has no language tag.
Why:
  - Language tags give readers language cues and useful syntax highlighting.
  - Tested examples help readers apply them correctly.
Suggestions:
  - Prefer compilable Rust examples tagged ```rust and tested with doctests.
  - Use ```rust,ignore only when a doctest genuinely cannot compile or run; explain why.
  - Tag other languages accurately, such as ```sh; reserve ```text for plain text. (file)
README.md:5: warning[TEXT005]: fenced code block uses bare `ignore`.
Why:
  - Language tags give readers language cues and useful syntax highlighting.
  - Tested examples help readers apply them correctly.
  - Bare `ignore` skips Rust doctest compilation and execution.
Suggestions:
  - Prefer compilable Rust examples: replace `ignore` with `rust` and pass doctests.
  - Use ```rust,ignore only when a doctest genuinely cannot compile or run; explain why.
  - Tag other languages accurately, such as ```sh; reserve ```text for plain text. (file)
```