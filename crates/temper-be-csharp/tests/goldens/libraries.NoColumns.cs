using System;

namespace Libraries;

internal sealed class NoColumns : Problem
{
    public NoColumns(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "no columns";
        }
    }
}
