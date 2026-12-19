//! Item kinds shared by the language backends and diagnostic reports.

use std::fmt;

/// Classifies a top-level item or a member inside a type.
///
/// Rust and C# share kinds where the declarations play the same role.
/// For example, a Rust function and a C# method both use [`ItemKind::Fn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// A free function or method.
    ///
    /// ```rust,ignore
    /// fn main() {}
    /// ```
    Fn,

    /// A struct definition.
    ///
    /// ```rust,ignore
    /// struct Foo { x: i32 }
    /// ```
    Struct,

    /// An enum definition.
    ///
    /// ```rust,ignore
    /// enum Color { Red, Green, Blue }
    /// ```
    Enum,

    /// A type alias.
    ///
    /// ```rust,ignore
    /// type Point = (i32, i32);
    /// ```
    Type,

    /// A union definition.
    ///
    /// ```rust,ignore
    /// union Bytes { as_u32: u32, as_bytes: [u8; 4] }
    /// ```
    Union,

    /// An inherent or trait `impl` block.
    ///
    /// ```rust,ignore
    /// impl Foo {}
    /// impl Default for Foo { fn default() -> Self { Self {} } }
    /// ```
    Impl,

    /// A `use` import.
    ///
    /// ```rust,ignore
    /// use std::io;
    /// ```
    Use,

    /// A Rust constant or a C# field, including mutable fields such as `int count;`.
    ///
    /// ```rust,ignore
    /// const MAX: u32 = 100;
    /// ```
    Const,

    /// A `static` item.
    ///
    /// ```rust,ignore
    /// static COUNTER: AtomicUsize = AtomicUsize::new(0);
    /// ```
    Static,

    /// A file-backed or inline module.
    ///
    /// ```rust,ignore
    /// mod foo;
    /// mod bar {}
    /// ```
    Mod,

    /// An `extern crate` declaration.
    ///
    /// ```rust,ignore
    /// extern crate serde;
    /// ```
    Extern,

    /// A trait definition.
    ///
    /// ```rust,ignore
    /// trait Draw { fn render(&self); }
    /// ```
    Trait,

    /// A `macro_rules!` definition.
    ///
    /// ```rust,ignore
    /// macro_rules! say_hello { () => { println!("hi"); }; }
    /// ```
    Macro,

    /// A top-level invocation, named by its final path segment so reordering
    /// can pair it with a local `macro_rules!` definition.
    ///
    /// ```rust,ignore
    /// println!("x");
    /// ```
    MacroInvocation,

    /// A block or file-scoped C# namespace.
    ///
    /// ```csharp
    /// namespace App.Models;
    /// ```
    Namespace,

    /// A class declaration.
    ///
    /// ```csharp
    /// class Service { }
    /// ```
    Class,

    /// An interface declaration.
    ///
    /// ```csharp
    /// interface IRepository { }
    /// ```
    Interface,

    /// A `using` directive.
    ///
    /// ```csharp
    /// using System.IO;
    /// ```
    Using,

    /// A property or indexer.
    ///
    /// ```csharp
    /// int Count { get; set; }
    /// string this[int index] => names[index];
    /// ```
    Property,

    /// An event declaration.
    ///
    /// ```csharp
    /// event EventHandler Changed;
    /// ```
    Event,

    /// A constructor.
    ///
    /// ```csharp
    /// Service(int count) { }
    /// ```
    Constructor,

    /// A finalizer.
    ///
    /// ```csharp
    /// ~Service() { }
    /// ```
    Destructor,

    /// A delegate type.
    ///
    /// ```csharp
    /// public delegate void Handler(object sender);
    /// ```
    Delegate,

    /// An operator or conversion operator.
    ///
    /// ```csharp
    /// public static Service operator +(Service a, Service b) => a;
    /// ```
    Operator,

    /// A record declaration.
    ///
    /// ```csharp
    /// public record Point(int X, int Y);
    /// ```
    Record,

    /// Items without a more specific kind, such as a foreign function block.
    /// Unlike [`ItemKind::Extern`], this does not import a crate.
    ///
    /// ```rust,ignore
    /// extern "C" { fn f(); }
    /// ```
    Other,
}

impl ItemKind {
    /// Gets the kind name used in reports.
    ///
    /// # Returns
    ///
    /// The same stable label as [`fmt::Display`], such as `"fn"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemKind::Fn => "fn",
            ItemKind::Struct => "struct",
            ItemKind::Enum => "enum",
            ItemKind::Type => "type",
            ItemKind::Union => "union",
            ItemKind::Impl => "impl",
            ItemKind::Use => "use",
            ItemKind::Const => "const",
            ItemKind::Static => "static",
            ItemKind::Mod => "mod",
            ItemKind::Extern => "extern",
            ItemKind::Trait => "trait",
            ItemKind::Macro => "macro",
            ItemKind::MacroInvocation => "macro-invocation",
            ItemKind::Namespace => "namespace",
            ItemKind::Class => "class",
            ItemKind::Interface => "interface",
            ItemKind::Using => "using",
            ItemKind::Property => "property",
            ItemKind::Event => "event",
            ItemKind::Constructor => "constructor",
            ItemKind::Destructor => "destructor",
            ItemKind::Delegate => "delegate",
            ItemKind::Operator => "operator",
            ItemKind::Record => "record",
            ItemKind::Other => "other",
        }
    }
}

impl fmt::Display for ItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
