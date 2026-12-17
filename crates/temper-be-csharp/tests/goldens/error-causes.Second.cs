using System;

namespace ErrorCauses;

internal sealed class Second : ErrorCausesException
{
    public Second(Exception? cause = null)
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
