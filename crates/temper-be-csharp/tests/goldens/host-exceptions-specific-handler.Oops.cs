using System;

namespace HostExceptionsSpecificHandler;

public sealed class Oops : OopsException
{
    public Oops(Exception? cause = null)
        : base(cause)
    {
    }

    public override string Message
    {
        get
        {
            return "oops";
        }
    }
}
