using System;

namespace AsValues;

internal class DelayedFunction
{
    private readonly Action<string> f;

    /// <param name="f"><c>StringSink</c>: called with s; returns nothing.</param>
    public DelayedFunction(Action<string> f)
    {
        this.f = f;
    }

    public void CallIt()
    {
        this.f("from a method");
    }
}
