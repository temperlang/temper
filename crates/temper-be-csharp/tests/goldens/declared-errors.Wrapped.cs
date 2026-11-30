using System;
using System.Collections.Generic;

namespace DeclaredErrors;

internal sealed class Wrapped : DeclaredErrorsException
{
    private readonly NotFound inner;
    private readonly IReadOnlyList<int> all;

    public Wrapped(NotFound inner, IReadOnlyList<int> all)
        : this(inner, all, null)
    {
    }

    internal Wrapped(NotFound inner, IReadOnlyList<int> all, Exception? cause)
        : base(cause)
    {
        this.inner = inner;
        this.all = all;
    }

    public NotFound Inner
    {
        get
        {
            return this.inner;
        }
    }

    public IReadOnlyList<int> All
    {
        get
        {
            return this.all;
        }
    }

    public override string Message
    {
        get
        {
            return "wrapped (inner: NotFound, all: List)";
        }
    }
}
