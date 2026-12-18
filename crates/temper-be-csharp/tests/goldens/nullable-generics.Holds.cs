using System;
using TemperLang.Core;

namespace NullableGenerics;

internal class Holds<T>
{
    private readonly Func<T, Optional<T>> f;

    /// <param name="f"><c>Optional&lt;T&gt; Mapper&lt;T, Optional&lt;T&gt;&gt;(T item)</c></param>
    public Holds(Func<T, Optional<T>> f)
    {
        this.f = f;
    }

    /// <value><c>Optional&lt;T&gt; Mapper&lt;T, Optional&lt;T&gt;&gt;(T item)</c></value>
    public Func<T, Optional<T>> F
    {
        get
        {
            return this.f;
        }
    }
}
