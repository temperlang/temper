using System;

namespace TestFails;

internal sealed class Oops : Problem
{
    public Oops(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "oops";
        }
    }
}
