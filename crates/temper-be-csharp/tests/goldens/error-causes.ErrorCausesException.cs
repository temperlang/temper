using System;

namespace ErrorCauses;

public abstract class ErrorCausesException : Exception
{
    private protected ErrorCausesException(Exception? cause)
        : base(null, cause)
    {
    }
}
