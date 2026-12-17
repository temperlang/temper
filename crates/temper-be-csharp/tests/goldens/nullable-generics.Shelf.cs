using TemperLang.Core;

namespace NullableGenerics;

internal class Shelf<U> : IHolder<Optional<U>>
    where U : Named
{
    private readonly U item;

    public Shelf(U item)
    {
        this.item = item;
    }

    public U Item
    {
        get
        {
            return this.item;
        }
    }

    public U? Get()
    {
        return this.item;
    }

    public string Name()
    {
        return IHolder<Optional<U>>.NameDefault(this);
    }

    Optional<U> IHolder<Optional<U>>.Get()
    {
        return Optional.Of<U>(this.Get());
    }
}
