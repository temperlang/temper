using Hook = System.Action;

namespace CallbackChanges;

internal class Kept
{
    private readonly string s;

    /// <param name="cb"><c>void Hook()</c></param>
    public Kept(string s, Hook cb)
    {
        cb();
        this.s = s;
    }

    public string S
    {
        get
        {
            return this.s;
        }
    }
}
