using System;
using System.Globalization;

namespace PanicCausesPanicInOrelseWhoseBodyThrowsAndJumps;

internal sealed class NotPositive : Problem
{
    private readonly int n;

    public NotPositive(int n, Exception? cause = null)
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
            return "not positive (n: " + this.n.ToString(CultureInfo.InvariantCulture) + ")";
        }
    }
}
