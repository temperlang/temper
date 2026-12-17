using Modules;
using System;

namespace ImportsLibrary;

public class Plain : IPlainly
{
    private readonly string s;

    public Plain(string s)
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
        return f(this.s) + "p";
    }
}
