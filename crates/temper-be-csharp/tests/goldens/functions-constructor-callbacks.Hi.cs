using System;

namespace ConstructorCallbacks;

public class Hi<T>
{
    private readonly Func<T, T> ha;

    /// <param name="ha"><c>Mapper&lt;T, T&gt;</c>: called with item.</param>
    public Hi(Func<T, T> ha)
    {
        this.ha = ha;
    }

    /// <value><c>Mapper&lt;T, T&gt;</c>: called with item.</value>
    public Func<T, T> Ha
    {
        get
        {
            return this.ha;
        }
    }
}
