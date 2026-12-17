using System;

namespace Dropped;

internal sealed class Zero : Problem
{
    public Zero(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "zero";
        }
    }
}
