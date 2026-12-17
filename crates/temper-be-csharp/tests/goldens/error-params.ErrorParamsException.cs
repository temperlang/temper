using System;

namespace ErrorParams;

internal abstract class ErrorParamsException : Exception
{
    private protected ErrorParamsException(Exception? cause)
        : base(null, cause)
    {
    }
}
