using Modules;
using System;

namespace ImportsLibrary;

public class OnlySteps : ISteps
{
    private readonly string s;

    public OnlySteps(string s)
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
        return f(this.s) + "o";
    }
}
