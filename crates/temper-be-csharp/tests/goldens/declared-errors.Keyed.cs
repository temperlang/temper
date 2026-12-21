namespace DeclaredErrors;

internal class Keyed
{
    private readonly string key;

    public Keyed(string key)
    {
        this.key = key;
    }

    public string Key
    {
        get
        {
            return this.key;
        }
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    public int Deep(int n)
    {
        int down(int k)
        {
            if (k <= 0)
            {
                return DeclaredErrorsGlobal.Lookup(this.key);
            }
            else
            {
                return up(k - 1) + 1;
            }
        }
        int up(int k2)
        {
            return down(k2 - 1);
        }
        return down(n);
    }
}
