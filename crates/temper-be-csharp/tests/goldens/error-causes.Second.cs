using System;

namespace ErrorCauses;

internal sealed class Second : ErrorCausesException
{
    public Second()
        : this(null)
    {
    }

    internal Second(Exception? cause)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "second";
        }
    }
}
