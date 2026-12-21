namespace FlatOptions;

public class Fixed : ISource<Named>
{
    private readonly Named? held;

    public Fixed(Named? held)
    {
        this.held = held;
    }

    public Named? Get()
    {
        return this.held;
    }

    public string Put(Named? v)
    {
        return ISource<Named>.PutDefault(this, v);
    }
}
