using TemperLang.Core;

namespace NullableGenerics;

internal class IntBox : IHolder<Optional<int>>
{
    private readonly int item;

    public IntBox(int item)
    {
        this.item = item;
    }

    public int Item
    {
        get
        {
            return this.item;
        }
    }

    public int? Get()
    {
        return this.item;
    }

    public string Name()
    {
        return IHolder<Optional<int>>.NameDefault(this);
    }

    Optional<int> IHolder<Optional<int>>.Get()
    {
        return Optional.Of<int>(this.Get());
    }
}
