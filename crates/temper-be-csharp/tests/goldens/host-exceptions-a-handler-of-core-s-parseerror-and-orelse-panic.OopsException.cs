using System;

namespace HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanic;

public abstract class OopsException : Exception
{
    private protected OopsException(Exception? cause)
        : base(null, cause)
    {
    }
}
