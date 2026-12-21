namespace SealedTypes;

public class Leaf<T> : ITree<T>
{
    private readonly T value;

    public Leaf(T value)
    {
        this.value = value;
    }

    public T Value
    {
        get
        {
            return this.value;
        }
    }
}
