using System;

namespace Panics;

internal sealed class NotSquare : Problem
{
    public NotSquare(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "not square";
        }
    }
}
