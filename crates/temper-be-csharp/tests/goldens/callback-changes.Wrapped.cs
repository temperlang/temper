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
}
