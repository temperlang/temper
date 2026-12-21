using Hook = System.Action;

namespace CallbackChanges;

internal class Wrapped
{
    private readonly string s;

    public Wrapped(string s)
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

    /// <param name="cb"><c>void Hook()</c></param>
    public string Read(Hook cb)
    {
        cb();
        return this.s;
    }
}
