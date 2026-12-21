namespace FlatOptions;

public class Keep<TU>
{
    private readonly TU u;

    public Keep(TU u)
    {
        this.u = u;
    }

    public TU U
    {
        get
        {
            return this.u;
        }
    }

    public bool Has()
    {
        return true;
    }

    public TU Or(TU o)
    {
        {
            TU subject = this.u;
            return subject;
        }
    }
}
