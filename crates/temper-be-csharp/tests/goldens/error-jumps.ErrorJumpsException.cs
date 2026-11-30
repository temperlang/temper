using System;

namespace ErrorJumps;

public abstract class ErrorJumpsException : Exception
{
    private protected ErrorJumpsException(Exception? cause)
        : base(null, cause)
    {
    }
}
