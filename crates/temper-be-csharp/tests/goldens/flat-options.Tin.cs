namespace FlatOptions;

public class Tin : ISized, ILabeled
{
    public Tin()
    {
    }

    public int Size()
    {
        return 1;
    }

    public override string ToString()
    {
        return "tin";
    }

    public bool Eq(Tin other)
    {
        return this.Size() == other.Size();
    }
}
