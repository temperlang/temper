namespace SealedTypes;

public class Str : ILit
{
    private readonly string value;

    public Str(string value)
    {
        this.value = value;
    }

    public string Value
    {
        get
        {
            return this.value;
        }
    }

    public string Text
    {
        get
        {
            return "'" + this.value + "'";
        }
    }
}
