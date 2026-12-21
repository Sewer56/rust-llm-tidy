# TEXT005 - fenced code block without a language tag

**Warning** · Reports on all lines by default

<!-- guidance -->

Name the language on the first line of each code block.

Example (before):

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

Why: The tag tells editors which language to use for syntax highlighting.

Suggestions:
- Use the language name, such as `python`, `rust` or `csharp`.
- Use `sh` for shell commands and `text` for plain output.

<!-- /guidance -->

A missing tag or the exact tag `ignore` triggers a warning.
The check skips closing fences, indented code and C# XML docs.

It accepts other tags, including `rust,ignore`, `ignore,foo` and `Ignore`,
without compiling the example.

In Rust docs, use `rust` so rustdoc can test the example.
If the example can't compile or run, explain why and use `rust,ignore`.
