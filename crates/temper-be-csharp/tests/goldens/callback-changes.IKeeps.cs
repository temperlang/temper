using Hook = System.Action;

namespace CallbackChanges;

internal interface IKeeps
{
    /// <param name="cb"><c>void Hook()</c></param>
    string Keep(string s, Hook cb);
}
