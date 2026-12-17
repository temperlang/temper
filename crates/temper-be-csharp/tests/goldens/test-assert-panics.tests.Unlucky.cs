using System;

namespace TestAssertPanics;

internal sealed class Unlucky : AtException
{
    public Unlucky(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "unlucky";
        }
    }
}
