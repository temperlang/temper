namespace Reach;

internal class TestPair
{
    private readonly int n;
    private readonly int twice;

    public TestPair(int n, int? twice = null)
    {
        int twice2 = twice ?? n * 2;
        this.n = n;
        this.twice = twice2;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }

    public int Twice
    {
        get
        {
            return this.twice;
        }
    }
}
