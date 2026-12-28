using System;

namespace Functions;

internal class TagBox
{
    public TagBox()
    {
    }

    /// <param name="t"><c>int Tagged&lt;T&gt;(int x)</c></param>
    public int Run<T>(Func<int, int> t)
    {
        return t(2);
    }
}
