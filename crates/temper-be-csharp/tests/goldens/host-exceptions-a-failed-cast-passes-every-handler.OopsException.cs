using System;

namespace HostExceptionsAFailedCastPassesEveryHandler;

public abstract class OopsException : Exception
{
    private protected OopsException(Exception? cause)
        : base(null, cause)
    {
    }
}
