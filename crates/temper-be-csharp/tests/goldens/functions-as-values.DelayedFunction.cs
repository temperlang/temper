namespace AsValues;

using StringSink = System.Action<string>;

internal class DelayedFunction
{
    private readonly StringSink f;

    /// <param name="f"><c>void StringSink(string s)</c></param>
    public DelayedFunction(StringSink f)
    {
        this.f = f;
    }

    public void CallIt()
    {
        this.f("from a method");
    }
}
