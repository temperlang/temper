using System;

namespace GenericReferences;

internal class Twin<T>
{
    private readonly Func<T, T> f;

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    public Twin(Func<T, T> f)
    {
        this.f = f;
    }

    /// <value><c>T Mapper&lt;T, T&gt;(T item)</c></value>
    public Func<T, T> F
    {
        get
        {
            return this.f;
        }
    }
}
