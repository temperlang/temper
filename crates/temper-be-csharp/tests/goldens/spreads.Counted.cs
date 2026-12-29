namespace Spreads;

internal class Counted
{
    private readonly int n;
    private readonly string tag;

    public Counted(int n, string tag)
    {
        this.n = n;
        this.tag = tag;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }

    public string Tag
    {
        get
        {
            return this.tag;
        }
    }

    public static int Zero
    {
        get
        {
            return SpreadsGlobal.countedZero;
        }
    }

    public static string Label
    {
        get
        {
            return SpreadsGlobal.countedLabel;
        }
    }

    public static Counted One()
    {
        return new Counted(1, Counted.Label);
    }
}
