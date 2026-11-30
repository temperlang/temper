using System;

namespace HostExceptionsSeveralLibrariesHandler;

public abstract class OopsException : Exception
{
    private protected OopsException(Exception? cause)
        : base(null, cause)
    {
    }
}
