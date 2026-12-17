using System;

namespace AsyncTurns;

public class Scaled
{
    private readonly int factor;
    private readonly Func<int, int> adjust;

    /// <param name="adjust"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    public Scaled(int factor, Func<int, int> adjust)
    {
        this.factor = factor;
        this.adjust = adjust;
    }

    public int Factor
    {
        get
        {
            return this.factor;
        }
    }

    /// <value><c>int Mapper&lt;int, int&gt;(int item)</c></value>
    public Func<int, int> Adjust
    {
        get
        {
            return this.adjust;
        }
    }

    /// <param name="f"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    public int Applied(Func<int, int> f)
    {
        Func<int, int> a = this.adjust;
        return a(f(this.factor));
    }
}
