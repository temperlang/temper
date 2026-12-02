using System;

namespace ErrorParams;

internal sealed class Missing : ErrorParamsException
{
    private readonly string key;

    public Missing(string key, Exception? cause = null)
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
            return "missing (key: " + this.key + ")";
        }
    }
}
