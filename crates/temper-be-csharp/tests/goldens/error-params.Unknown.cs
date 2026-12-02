using System;

namespace ErrorParams;

internal sealed class Unknown : ErrorParamsException
{
    private readonly string word;

    public Unknown(string word, Exception? cause = null)
        : base(cause)
    {
        this.word = word;
    }

    public string Word
    {
        get
        {
            return this.word;
        }
    }

    public override string Message
    {
        get
        {
            return "unknown (word: " + this.word + ")";
        }
    }
}
