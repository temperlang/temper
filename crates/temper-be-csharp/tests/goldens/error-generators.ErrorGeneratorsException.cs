using System;

namespace ErrorGenerators;

internal abstract class ErrorGeneratorsException : Exception
{
    private protected ErrorGeneratorsException(Exception? cause)
        : base(null, cause)
    {
    }
}
