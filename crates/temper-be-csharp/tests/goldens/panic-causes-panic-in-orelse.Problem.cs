using System;

namespace PanicCausesPanicInOrelse;

internal abstract class Problem : Exception
{
    private protected Problem(Exception? cause)
        : base(null, cause)
    {
    }
}
