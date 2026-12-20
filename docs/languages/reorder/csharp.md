# Reorder for C#

Group members by kind and put methods before the helpers they call.

```bash
rust-llm-tidy --include reorder --dry-run OrderService.cs
```

## Before

```csharp
class OrderService
{
    public void Run() { Prepare(); Apply(); }
    void Apply() { }
    void Prepare() { }
    public int Total { get; set; }
}
```

## After

```csharp
class OrderService
{
    public int Total { get; set; }
    public void Run() { Prepare(); Apply(); }
    void Prepare() { }
    void Apply() { }
}
```

## Top-level order

`using` directives come first, in their original order, including inside
namespaces.  
Namespaces, top-level types and statements keep their relative order.

## Member order inside a type

Members keep their order within each group except methods.

```csharp
using System;
using System.IO;

public class Service
{
    // 1. Fields (const, static, and instance).
    private readonly int _id;

    // 2. Constructors.
    public Service(int id) { _id = id; }

    // 3. Finalizers.
    ~Service() { }

    // 4. Delegates and events.
    public delegate void Notify(object sender);
    public event Notify Changed;

    // 5. Enums and nested types.
    public enum Kind { Open, Closed }

    // 6. Properties and indexers.
    public int Count { get; set; }

    // 7. Operators.
    public static Service operator +(Service a, Service b) => a;

    // 8. Methods, callers before callees.
    public void Run() { Apply(); }
    void Apply() { }
}
```

## What stays in place

- Leading blank lines, comments and attributes move with the member.
- Nested types move as a unit, keeping their own member order.
- A type keeps its member order if it contains directives like `#if` or if
  two members share a line.
- The tool skips files it can't parse or where it can't tell which code
  belongs to a `#if` block.

## Library access

Call `tidy_source` with the `cs` extension and `reorder` in `include`.

[Reorder for Rust] · [Change reporting]

[Reorder for Rust]: ../../reorder.md
[Change reporting]: ../../lints.md#change-reporting
