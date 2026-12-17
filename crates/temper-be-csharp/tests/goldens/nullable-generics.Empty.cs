using TemperLang.Core;

namespace NullableGenerics;

internal class Empty<U> : IHolder<Optional<U>>
{
    public Empty()
    {
    }

    public Optional<U> Get()
    {
        return Optional<U>.None;
    }

    public string Name()
    {
        return IHolder<Optional<U>>.NameDefault(this);
    }
}
