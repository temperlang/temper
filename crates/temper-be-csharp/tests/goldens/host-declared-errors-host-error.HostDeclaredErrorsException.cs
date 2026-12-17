using System;

namespace HostDeclaredErrorsHostError;

public abstract class HostDeclaredErrorsException : Exception
{
    private protected HostDeclaredErrorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
