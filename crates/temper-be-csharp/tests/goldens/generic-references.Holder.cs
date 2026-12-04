using System;
using IntOp = System.Func<int, int>;

namespace GenericReferences;

internal class Holder
{
    private readonly IntOp op;
    private readonly Func<string, string> same;

    /// <param name="op"><c>int IntOp(int x)</c></param>
    /// <param name="same"><c>string Same&lt;string&gt;(string x)</c></param>
    public Holder(IntOp op, Func<string, string> same)
    {
        this.op = op;
        this.same = same;
    }

    /// <value><c>int IntOp(int x)</c></value>
    public IntOp Op
    {
        get
        {
            return this.op;
        }
    }

    /// <value><c>string Same&lt;string&gt;(string x)</c></value>
    public Func<string, string> Same
    {
        get
        {
            return this.same;
        }
    }
}
