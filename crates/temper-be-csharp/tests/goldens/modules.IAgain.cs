using System;

namespace Modules;

public interface IAgain : IOn<Func<string, string>>
{
    /// <param name="f"><c>string Mapper&lt;string, string&gt;(string item)</c></param>
    new string Apply(Func<string, string> f);
}
