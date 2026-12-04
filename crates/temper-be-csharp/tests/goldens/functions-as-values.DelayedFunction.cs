using StringSink = System.Action<string>;

namespace AsValues;

internal class DelayedFunction
{
    private readonly StringSink f;

    /// <param name="f"><c>StringSink</c>: called with s.</param>
    public DelayedFunction(StringSink f)
    {
        this.f = f;
    }

    public void CallIt()
    {
        this.f("from a method");
    }
}
