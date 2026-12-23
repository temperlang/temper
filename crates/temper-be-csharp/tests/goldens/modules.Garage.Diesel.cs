namespace Modules.Garage;

internal class Diesel : IEngine
{
    private readonly int n;

    public Diesel(int n)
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
