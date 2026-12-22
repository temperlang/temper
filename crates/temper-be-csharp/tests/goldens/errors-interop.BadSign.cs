using System;

namespace ErrorsInterop;

public sealed class BadSign : SignException
{
    private readonly string text;

    public BadSign(string text, Exception? cause = null)
        : base(cause)
    {
        this.text = text;
    }

    public string Text
    {
        get
        {
            return this.text;
        }
    }

    public override string ToString()
    {
        return "BadSign(" + this.text + ")";
    }

    public override string Message
    {
        get
        {
            return "bad sign (text: " + this.text + ")";
        }
    }
}
