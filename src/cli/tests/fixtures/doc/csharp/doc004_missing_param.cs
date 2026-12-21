// DOC004 for C#: a documented non-private member with parameters needs
// <param> tags unless its body is simple.
namespace Fixtures;

/// <summary>Greets people.</summary>
public class Greeter
{
    private readonly string[] names;

    /// <summary>Sets the names to greet.</summary>
    public Greeter(string[] names) => this.names = names;

    /// <summary>Gets or replaces the name at a zero-based index.</summary>
    public string this[int i]
    {
        get { return names[i]; }
        set => names[i] = value;
    }

    /// <summary>Checks whether the index is in range.</summary>
    public bool HasIndex(int i) =>
        i >= 0 && i < names.Length;

    /// <summary>Greets without parameter tags.</summary>
    public void Greet(string name) { }

    /// <summary>Greets with parameter tags.</summary>
    /// <param name="name">The name to greet.</param>
    public void Greeted(string name) { }

    /// <summary>No parameters, no tags needed.</summary>
    public void NoArgs() { }
}
