using System;
using System.Globalization;

namespace DeclaredErrors;

internal sealed class Labeled : DeclaredErrorsException
{
    private readonly int code;

    public Labeled(int code, Exception? cause = null)
        : base(cause)
    {
        this.code = code;
    }

    public int Code
    {
        get
        {
            return this.code;
        }
    }

    public override string ToString()
    {
        return "labeled " + this.code.ToString(CultureInfo.InvariantCulture);
    }

    public override string Message
    {
        get
        {
            return "labeled (code: " + this.code.ToString(CultureInfo.InvariantCulture) + ")";
        }
    }
}
