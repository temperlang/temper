using System;

namespace Errors;

internal sealed class Missing : Problem
{
    public Missing(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "missing";
        }
    }
}
