using System;

namespace TestAssertPanics;

internal abstract class AtException : Exception
{
    private protected AtException(Exception? cause)
        : base(null, cause)
    {
    }
}
