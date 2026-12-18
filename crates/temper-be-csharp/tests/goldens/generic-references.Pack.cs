using System;
using System.Collections.Generic;

namespace GenericReferences;

internal class Pack<T>
{
    private readonly IReadOnlyList<Func<T, T>> fs;
    private Func<T, T>? last;

    /// <param name="last"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    public Pack(IReadOnlyList<Func<T, T>> fs, Func<T, T>? last)
    {
        this.fs = fs;
        this.last = last;
    }

    public IReadOnlyList<Func<T, T>> Fs
    {
        get
        {
            return this.fs;
        }
    }

    /// <value><c>T Mapper&lt;T, T&gt;(T item)</c></value>
    public Func<T, T>? Last
    {
        get
        {
            return this.last;
        }
        set
        {
            this.last = value;
        }
    }
}
