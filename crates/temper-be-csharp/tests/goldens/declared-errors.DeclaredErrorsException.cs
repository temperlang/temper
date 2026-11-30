using System;

namespace DeclaredErrors;

internal abstract class DeclaredErrorsException : Exception
{
    private protected DeclaredErrorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
