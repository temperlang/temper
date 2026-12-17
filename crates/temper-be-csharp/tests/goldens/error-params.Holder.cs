using System;

namespace ErrorParams;

internal class Holder
{
    private readonly int n;

    /// <param name="f"><c>int Mapper&lt;string, int&gt;(string item)</c></param>
    public Holder(Func<string, int> f, string key)
    {
        this.n = f(key);
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }
}
