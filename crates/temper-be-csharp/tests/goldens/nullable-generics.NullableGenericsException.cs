using System;

namespace NullableGenerics;

internal abstract class NullableGenericsException : Exception
{
    private protected NullableGenericsException(Exception? cause)
        : base(null, cause)
    {
    }
}
