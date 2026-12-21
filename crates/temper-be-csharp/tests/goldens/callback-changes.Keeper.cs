using Hook = System.Action;

namespace CallbackChanges;

internal class Keeper
{
    public Keeper()
    {
    }

    /// <param name="cb"><c>void Hook()</c></param>
    public string Keep(string s, Hook cb)
    {
        cb();
        return s;
    }
}
