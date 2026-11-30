using System;

namespace HostExceptionsDivisionByZeroPassesEveryHandler;

public abstract class OopsException : Exception
{
    private protected OopsException(Exception? cause)
        : base(null, cause)
    {
    }
}
