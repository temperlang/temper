using TemperLang.Core;

namespace NullableGenerics;

internal class Held<U> : IHolder<Optional<U>>
{
    private readonly U item;

    public Held(U item)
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

    public Optional<U> Get()
    {
        return this.item;
    }

    public string Name()
    {
        return IHolder<Optional<U>>.NameDefault(this);
    }
}
