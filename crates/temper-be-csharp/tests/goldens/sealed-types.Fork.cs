namespace SealedTypes;

public class Fork<T> : ITree<T>
{
    private readonly ITree<T> left;
    private readonly ITree<T> right;

    public Fork(ITree<T> left, ITree<T> right)
    {
        this.left = left;
        this.right = right;
    }

    public ITree<T> Left
    {
        get
        {
            return this.left;
        }
    }

    public ITree<T> Right
    {
        get
        {
            return this.right;
        }
    }
}
