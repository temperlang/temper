using System;

namespace Modules;

public interface ISteps
{
    /// <param name="f"><c>string Mapper&lt;string, string&gt;(string item)</c></param>
    string Apply(Func<string, string> f);
}
