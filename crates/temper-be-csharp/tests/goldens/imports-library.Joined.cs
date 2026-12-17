using Modules;
using System;

namespace ImportsLibrary;

public class Joined : IApplies, IOn<Func<string, string>>
{
    private readonly string s;

    public Joined(string s)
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
        return f(this.s) + "j";
    }
}
