using System;

namespace HostExceptionsAGenericCallSHandlerOfSeveralLibraries;

public abstract class OopsException : Exception
{
    private protected OopsException(Exception? cause)
        : base(null, cause)
    {
    }
}
