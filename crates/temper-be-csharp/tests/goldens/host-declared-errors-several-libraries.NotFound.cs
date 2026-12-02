using System;

namespace HostDeclaredErrorsSeveralLibraries;

public sealed class NotFound : HostDeclaredErrorsException
{
    private readonly string key;

    public NotFound(string key, Exception? cause = null)
        : base(cause)
    {
        this.key = key;
    }

    public string Key
    {
        get
        {
            return this.key;
        }
    }

    public override string Message
    {
        get
        {
            return "not found (key: " + this.key + ")";
        }
    }
}
