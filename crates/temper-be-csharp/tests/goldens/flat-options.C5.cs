using TemperLang.Core;

namespace FlatOptions;

internal class C5<TW> : IHolder<Optional<TW>>
    where TW : Named
{
    private readonly TW? w;

    public C5(TW? w)
    {
        this.w = w;
    }

    public TW? W
    {
        get
        {
            return this.w;
        }
    }

    public TW? Get()
    {
        return this.w;
    }

    Optional<TW> IHolder<Optional<TW>>.Get()
    {
        return Optional.Of<TW>(this.Get());
    }
}
