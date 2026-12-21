namespace SealedTypes;

public class Pin : ITree<int>
{
    private readonly int at;

    public Pin(int at)
    {
        this.at = at;
    }

    public int At
    {
        get
        {
            return this.at;
        }
    }
}
