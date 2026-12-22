using System;
using System.Collections.Generic;

namespace DeclaredErrors;

internal sealed class Wrapped : DeclaredErrorsException
{
    private readonly NotFound inner;
    private readonly DeclaredErrorsException any;
    private readonly DeclaredErrorsException? maybe;
    private readonly IReadOnlyList<int> all;

    public Wrapped(NotFound inner, DeclaredErrorsException any, DeclaredErrorsException? maybe, IReadOnlyList<int> all, Exception? cause = null)
        : base(cause)
    {
        this.inner = inner;
        this.any = any;
        this.maybe = maybe;
        this.all = all;
    }

    public NotFound Inner
    {
        get
        {
            return this.inner;
        }
    }

    public DeclaredErrorsException Any
    {
        get
        {
            return this.any;
        }
    }

    public DeclaredErrorsException? Maybe
    {
        get
        {
            return this.maybe;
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
            return "wrapped (inner: NotFound, any: " + (this.any is NotFound ? "NotFound" : this.any is ConfigException ? "ConfigError" : this.any is Retry ? "Retry" : this.any is Range ? "Range" : this.any is Wrapped ? "Wrapped" : this.any is Unexpected ? "Unexpected" : this.any is Labeled ? "Labeled" : this.any is Detailed ? "Detailed" : "DeclaredErrorsError") + ", maybe: " + (this.maybe == null ? "null" : this.maybe! is NotFound ? "NotFound" : this.maybe! is ConfigException ? "ConfigError" : this.maybe! is Retry ? "Retry" : this.maybe! is Range ? "Range" : this.maybe! is Wrapped ? "Wrapped" : this.maybe! is Unexpected ? "Unexpected" : this.maybe! is Labeled ? "Labeled" : this.maybe! is Detailed ? "Detailed" : "DeclaredErrorsError") + ", all: List)";
        }
    }
}
