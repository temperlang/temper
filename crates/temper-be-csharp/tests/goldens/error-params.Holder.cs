using System;

namespace ErrorParams;

internal class Holder
{
    private readonly int n;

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
