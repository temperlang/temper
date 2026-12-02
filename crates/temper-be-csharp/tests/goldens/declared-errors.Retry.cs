using System;
using System.Globalization;

namespace DeclaredErrors;

internal sealed class Retry : DeclaredErrorsException
{
    private readonly int status;
    private readonly bool again;

    public Retry(int status, bool again, Exception? cause = null)
        : base(cause)
    {
        this.status = status;
        this.again = again;
    }

    public int Status
    {
        get
        {
            return this.status;
        }
    }

    public bool Again
    {
        get
        {
            return this.again;
        }
    }

    public override string Message
    {
        get
        {
            return "retry (status: " + this.status.ToString(CultureInfo.InvariantCulture) + ", again: " + (this.again ? "true" : "false") + ")";
        }
    }
}
