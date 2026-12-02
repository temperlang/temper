using System;

namespace PanicCausesUncaughtErrorRethrown;

internal abstract class Problem : Exception
{
    private protected Problem(Exception? cause)
        : base(null, cause)
    {
    }
}
