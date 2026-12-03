using System;

namespace ConstructorCallbacks;

public static class ConstructorCallbacksGlobal
{
    /// <param name="ha"><c>Mapper&lt;T, T&gt;</c>: called with item; returns T.</param>
    public static Hi<T> MakeHi<T>(Func<T, T> ha)
    {
        return new Hi<T>(ha);
    }

    public static Hi<int> NewIntHi(int j)
    {
        return new Hi<int>((int i) => i + j);
    }

    public static Hi<int> MakeIntHi(int j)
    {
        return MakeHi((int i) => i + j);
    }
}
