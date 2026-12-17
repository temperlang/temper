using TemperLang.Core;

namespace NullableGenerics;

internal class Deep<U> : IMid<Optional<U>>
{
    private readonly U item;

    public Deep(U item)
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
