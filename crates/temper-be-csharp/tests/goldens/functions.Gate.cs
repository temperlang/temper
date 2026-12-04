using IntOp = System.Func<int, int>;

namespace Functions;

internal class Gate
{
    private IntOp? check;

    public Gate()
    {
        this.check = null;
    }

    /// <value><c>IntOp</c>: called with x.</value>
    public IntOp? Check
    {
        get
        {
            return this.check;
        }
        set
        {
            this.check = value;
        }
    }

    public bool Allows(int n)
    {
        IntOp? c = this.check;
        if (c == null)
        {
            return true;
        }
        else
        {
            return c(n) > 0;
        }
    }

    public int Passed(int n)
    {
        IntOp? c = this.check;
        if (c != null)
        {
            return c(n);
        }
        else
        {
            return n;
        }
    }
}
