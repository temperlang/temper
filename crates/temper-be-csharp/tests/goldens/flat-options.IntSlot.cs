using TemperLang.Core;

namespace FlatOptions;

internal class IntSlot : ISlot<Optional<int>>
{
    private int? v;

    public IntSlot(int? v)
    {
        this.v = v;
    }

    public int? Value
    {
        get
        {
            return this.v;
        }
        set
        {
            this.v = value;
        }
    }

    Optional<int> ISlot<Optional<int>>.Value
    {
        get
        {
            return Optional.Of<int>(this.Value);
        }
        set
        {
            this.Value = Optional.ToNullable<int>(value);
        }
    }
}
