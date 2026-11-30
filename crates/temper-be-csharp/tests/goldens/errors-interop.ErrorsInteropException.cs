using System;

namespace ErrorsInterop;

public abstract class ErrorsInteropException : Exception
{
    private protected ErrorsInteropException(Exception? cause)
        : base(null, cause)
    {
    }
}
