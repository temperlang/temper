using System;

namespace HostDeclaredErrorsHostErrorPassesSeveralLibrariesHandler;

public abstract class HostDeclaredErrorsException : Exception
{
    private protected HostDeclaredErrorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
