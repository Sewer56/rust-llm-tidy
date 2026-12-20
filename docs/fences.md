# Fences

Use backticks inside a tilde fence, or vice versa, so the inner code block
doesn't end the outer one early.

```bash
rust-llm-tidy --include fences --dry-run docs
```

The outer fence stays as written.  
The inner fences keep their length, indentation and language tag.

## Before

````markdown
~~~markdown
Example:

~~~rust
fn main() {}
~~~
~~~
````

## After

````markdown
~~~markdown
Example:

```rust
fn main() {}
```
~~~
````

## Config

To keep a deliberately broken example like this one, exclude its file:

```yaml
exclude:
  - paths: ["docs/fences.md"]
    rules: [fences]
```

## Library access

`rust_llm_tidy::rules::transform::fix_fences` works on text.  
For source files, use `tidy_source` to limit edits to standalone comments.

[Text transformation safety] · [Change reporting]

[Text transformation safety]: ../README.MD#text-transformation-safety
[Change reporting]: lints.md#change-reporting
