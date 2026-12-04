using System;
using System.Collections.Generic;

namespace GenericReferences;

internal class Box<T>
{
    private readonly T value;

    public Box(T value)
    {
        this.value = value;
    }

    public T Value
    {
        get
        {
            return this.value;
        }
    }

    public KeyValuePair<T, U> PairWith<U>(U other)
    {
        return new KeyValuePair<T, U>(this.value, other);
    }

    /// <param name="f"><c>Mapper&lt;T, R&gt;</c>: called with item.</param>
    public Box<R> Mapped<R>(Func<T, R> f)
    {
        return new Box<R>(f(this.value));
    }

    public Func<T, T> SelfMapper()
    {
        return (T item) => GenericReferencesGlobal.Identity(item);
    }

    public Func<U, KeyValuePair<T, U>> Pairer<U>()
    {
        return (U item) => this.PairWith(item);
    }
}
