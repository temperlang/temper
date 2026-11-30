using System;
using System.Globalization;

namespace DeclaredErrors;

internal sealed class Range : DeclaredErrorsException
{
    private readonly int low;
    private readonly double high;
    private readonly string secret;
    private readonly string? note;

    public Range(int low, double high, string secret)
        : this(low, high, secret, null)
    {
    }

    internal Range(int low, double high, string secret, Exception? cause)
        : base(cause)
    {
        this.low = low;
        this.high = high;
        this.secret = secret;
        this.note = null;
    }

    public int Low
    {
        get
        {
            return this.low;
        }
    }

    public double High
    {
        get
        {
            return this.high;
        }
    }

    public string? Note
    {
        get
        {
            return this.note;
        }
    }

    public bool HasSecret
    {
        get
        {
            return this.secret.Length != 0;
        }
    }

    public override string Message
    {
        get
        {
            return "range (low: " + this.low.ToString(CultureInfo.InvariantCulture) + ", high: " + DeclaredErrorsGlobal.FormatFloat64(this.high) + ", note: " + (this.note == null ? "null" : this.note!) + ")";
        }
    }
}
