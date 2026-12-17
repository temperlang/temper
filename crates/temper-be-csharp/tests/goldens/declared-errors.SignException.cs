using System;

namespace DeclaredErrors;

internal abstract class SignException : Exception
{
    private protected SignException(Exception? cause)
        : base(null, cause)
    {
    }
}
