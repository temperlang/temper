using System;

namespace Modules;

public class Both : ISteps, IOn<Func<string, string>>
{
    private readonly string s;

    public Both(string s)
    {
        this.s = s;
    }

    public string S
    {
        get
        {
            return this.s;
        }
    }

    /// <param name="f"><c>string Mapper&lt;string, string&gt;(string item)</c></param>
    public string Apply(Func<string, string> f)
    {
        return f(this.s);
    }
}
