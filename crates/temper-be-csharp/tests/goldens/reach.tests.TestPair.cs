namespace Reach;

internal class TestPair
{
    private readonly int n;
    private readonly int twice;

    public TestPair(int n, int twice)
    {
        this.n = n;
        this.twice = twice;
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
