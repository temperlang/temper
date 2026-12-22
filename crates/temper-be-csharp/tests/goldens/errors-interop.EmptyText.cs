using System;

namespace ErrorsInterop;

public sealed class EmptyText : SignException
{
    public EmptyText(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "no text";
        }
    }

    public override string ToString()
    {
        return "EmptyText()";
    }
}
