namespace FlatOptions;

public class Box<T>
{
    private readonly T item;

    public Box(T item)
    {
        this.item = item;
    }

    public T Item
    {
        get
        {
            return this.item;
        }
    }

    public T Get()
    {
        return this.item;
    }
}
