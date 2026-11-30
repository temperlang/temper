using System;

namespace AsyncTurns;

public abstract class HalveException : Exception
{
    private protected HalveException(Exception? cause)
        : base(null, cause)
    {
    }
}
