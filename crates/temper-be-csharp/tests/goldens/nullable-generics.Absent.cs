using System;

namespace NullableGenerics;

internal sealed class Absent : NullableGenericsException
{
    public Absent(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "absent";
        }
    }
}
