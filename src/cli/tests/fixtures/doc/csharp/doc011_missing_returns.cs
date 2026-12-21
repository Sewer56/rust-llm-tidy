// DOC011 for C#: a documented non-private method with a non-void return
// value needs a <returns> tag; bool returns only remind; tagged, void,
// and private members pass.
namespace Fixtures;

/// <summary>Counts things.</summary>
public class Counter
{
    /// <summary>Returns the current count.</summary>
    public int GetCount()
    {
        int n = 0;
        return n;
    }

    /// <summary>Reports whether the counter holds a value.</summary>
    public bool IsReady()
    {
        int n = GetCount();
        return n > 0;
    }

    /// <summary>Returns the current count.</summary>
    /// <returns>The current count, always zero.</returns>
    public int Tagged()
    {
        int n = 0;
        return n;
    }

    /// <summary>Resets the count to zero.</summary>
    public void Reset() { }

    private int Hidden()
    {
        int n = 0;
        return n;
    }
}
