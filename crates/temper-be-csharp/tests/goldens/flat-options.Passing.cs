namespace FlatOptions;

public class Passing<W> : ISource<W>
    where W : Named
{
    private readonly W? held;

    public Passing(W? held)
    {
        this.held = held;
    }

    public W? Get()
    {
        return this.held;
    }

    public string Put(W? v)
    {
        return ISource<W>.PutDefault(this, v);
    }
}
