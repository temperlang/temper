using Modules;
using System;

namespace ImportsLibrary;

public class Chained : IAgain, IApplies
{
    private readonly string s;

    public Chained(string s)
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
        return f(this.s) + "c";
    }
}
