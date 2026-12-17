using System;

namespace ErrorGenerators;

internal sealed class Late : ErrorGeneratorsException
{
    public Late(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "late";
        }
    }
}
