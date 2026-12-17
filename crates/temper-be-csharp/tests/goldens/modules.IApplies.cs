using System;

namespace Modules;

public interface IApplies
{
    /// <param name="f"><c>string Mapper&lt;string, string&gt;(string item)</c></param>
    string Apply(Func<string, string> f);
}
