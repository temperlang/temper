using System.Globalization;

namespace SealedTypes;

public class Num : ILit
{
    private readonly int value;

    public Num(int value)
    {
        this.value = value;
    }

    public int Value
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
            return this.value.ToString(CultureInfo.InvariantCulture);
        }
    }
}
