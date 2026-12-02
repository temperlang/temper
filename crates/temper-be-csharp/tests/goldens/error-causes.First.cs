using System;
using System.Globalization;

namespace ErrorCauses;

internal sealed class First : ErrorCausesException
{
    private readonly int n;

    public First(int n)
        : this(n, null)
    {
    }

    internal First(int n, Exception? cause)
        : base(cause)
    {
        this.n = n;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }

    public override string Message
    {
        get
        {
            return "first (n: " + this.n.ToString(CultureInfo.InvariantCulture) + ")";
        }
    }
}
