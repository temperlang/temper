using System;
using System.Globalization;

namespace DeclaredErrors;

internal sealed class Detailed : DeclaredErrorsException
{
    private readonly int data;
    private readonly string source;
    private readonly string stackTrace;
    private readonly string helpLink;

    public Detailed(int data, string source, string stackTrace, string helpLink, Exception? cause = null)
        : base(cause)
    {
        this.data = data;
        this.source = source;
        this.stackTrace = stackTrace;
        this.helpLink = helpLink;
    }

    public int Data_
    {
        get
        {
            return this.data;
        }
    }

    public string Source_
    {
        get
        {
            return this.source;
        }
    }

    public string StackTrace_
    {
        get
        {
            return this.stackTrace;
        }
    }

    public string HelpLink_
    {
        get
        {
            return this.helpLink;
        }
    }

    public string GetCause()
    {
        return this.source + ":" + this.data.ToString(CultureInfo.InvariantCulture);
    }

    public override string Message
    {
        get
        {
            return "detailed (data: " + this.data.ToString(CultureInfo.InvariantCulture) + ", source: " + this.source + ", stackTrace: " + this.stackTrace + ", helpLink: " + this.helpLink + ")";
        }
    }
}
