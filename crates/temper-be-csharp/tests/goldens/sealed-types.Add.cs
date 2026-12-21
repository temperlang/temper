namespace SealedTypes;

public class Add : IExpr
{
    private readonly IExpr left;
    private readonly IExpr right;

    public Add(IExpr left, IExpr right)
    {
        this.left = left;
        this.right = right;
    }

    public IExpr Left
    {
        get
        {
            return this.left;
        }
    }

    public IExpr Right
    {
        get
        {
            return this.right;
        }
    }
}
