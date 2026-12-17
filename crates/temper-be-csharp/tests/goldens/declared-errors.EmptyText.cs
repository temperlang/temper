using System;

namespace DeclaredErrors;

internal sealed class EmptyText : SignException
{
    public EmptyText(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "empty text";
        }
    }
}
