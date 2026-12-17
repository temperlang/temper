using System.Collections.Generic;
using TemperLang.Core;

namespace NullableGenerics;

public class Box<T>
{
    private readonly T item;

    public Box(T item)
    {
        this.item = item;
    }

    public T Item
    {
        get
        {
            return this.item;
        }
    }

    public IReadOnlyList<Optional<T>> All()
    {
        return Listed.CreateReadOnlyList<Optional<T>>(this.item, Optional<T>.None);
    }
}
