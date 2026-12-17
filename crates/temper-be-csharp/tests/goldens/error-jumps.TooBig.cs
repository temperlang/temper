using System;
using System.Globalization;

namespace ErrorJumps;

internal sealed class TooBig : ErrorJumpsException
{
    private readonly int n;

    public TooBig(int n, Exception? cause = null)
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
            return "too big (n: " + this.n.ToString(CultureInfo.InvariantCulture) + ")";
        }
    }
}
