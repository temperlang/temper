namespace Locals;

internal class Tally
{
    private readonly int n;

    public Tally(int n)
    {
        this.n = n;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }
}
