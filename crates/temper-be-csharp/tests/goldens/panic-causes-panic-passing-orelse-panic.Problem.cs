using System;

namespace PanicCausesPanicPassingOrelsePanic;

internal abstract class Problem : Exception
{
    private protected Problem(Exception? cause)
        : base(null, cause)
    {
    }
}
