namespace DeclaredErrors;

internal class Lookups
{
    private readonly int first;
    private readonly int second;

    public Lookups(string key)
    {
        this.first = DeclaredErrorsGlobal.Lookup("a");
        this.second = DeclaredErrorsGlobal.Lookup(key);
    }

    public int First
    {
        get
        {
            return this.first;
        }
    }

    public int Second
    {
        get
        {
            return this.second;
        }
    }
}
