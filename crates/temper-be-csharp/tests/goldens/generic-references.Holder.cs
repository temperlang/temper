using System;
using IntOp = System.Func<int, int>;

namespace GenericReferences;

internal class Holder
{
    private readonly IntOp op;
    private readonly Func<string, string> same;

    /// <param name="op"><c>IntOp</c>: called with x.</param>
    /// <param name="same"><c>Same&lt;String&gt;</c>: called with x.</param>
    public Holder(IntOp op, Func<string, string> same)
    {
        this.op = op;
        this.same = same;
    }

    /// <value><c>IntOp</c>: called with x.</value>
    public IntOp Op
    {
        get
        {
            return this.op;
        }
    }

    /// <value><c>Same&lt;String&gt;</c>: called with x.</value>
    public Func<string, string> Same
    {
        get
        {
            return this.same;
        }
    }
}
