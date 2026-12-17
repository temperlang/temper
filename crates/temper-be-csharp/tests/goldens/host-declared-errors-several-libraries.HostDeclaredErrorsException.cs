using System;

namespace HostDeclaredErrorsSeveralLibraries;

public abstract class HostDeclaredErrorsException : Exception
{
    private protected HostDeclaredErrorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
