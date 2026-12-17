namespace DeclaredErrors;

internal class Unready
{
    private readonly int value;

    public Unready()
    {
        this.value = DeclaredErrorsGlobal.Lookup("u");
    }

    public int Value
    {
        get
        {
            return this.value;
        }
    }
}
