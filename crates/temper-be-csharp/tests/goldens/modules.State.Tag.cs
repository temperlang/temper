namespace Modules.State;

public class Tag
{
    private readonly string? name;
    private readonly int size;

    public Tag(string? name, int? size = null)
    {
        int size2 = size ?? 1;
        this.name = name;
        this.size = size2;
    }

    public string? Name
    {
        get
        {
            return this.name;
        }
    }

    public int Size
    {
        get
        {
            return this.size;
        }
    }

    public int With(int n)
    {
        return this.size + n;
    }
}
