using System;

namespace HostDeclaredErrorsPanicPassesSeveralLibrariesHandler;

public abstract class HostDeclaredErrorsException : Exception
{
    private protected HostDeclaredErrorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
