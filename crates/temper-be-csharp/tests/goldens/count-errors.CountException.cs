using System;

namespace CountErrors;

public abstract class CountException : Exception
{
    private protected CountException(Exception? cause)
        : base(null, cause)
    {
    }
}
