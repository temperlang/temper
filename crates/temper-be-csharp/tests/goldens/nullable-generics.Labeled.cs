using System.Collections.Generic;
using TemperLang.Core;

namespace NullableGenerics;

public class Labeled<T> : IPile<T>
{
    private readonly T top;
    private readonly T label;

    public Labeled(T top, T label)
    {
        this.top = top;
        this.label = label;
    }

    public T Top
    {
        get
        {
            return this.top;
        }
    }

    public T Label
    {
        get
        {
            return this.label;
        }
    }

    public IReadOnlyList<Optional<T>> All()
    {
        return Listed.CreateReadOnlyList<Optional<T>>(this.top, Optional<T>.None);
    }
}
