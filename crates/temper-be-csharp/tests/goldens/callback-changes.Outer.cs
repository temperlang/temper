namespace CallbackChanges;

internal class Outer
{
    private readonly Wrapped inner;

    public Outer(Wrapped inner)
    {
        this.inner = inner;
    }

    public Wrapped Inner
    {
        get
        {
            return this.inner;
        }
    }
}
