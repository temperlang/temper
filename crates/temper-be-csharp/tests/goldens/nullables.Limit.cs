namespace Nullables;

internal class Limit
{
    private readonly string label;
    private int? most;

    public Limit(string label)
    {
        this.label = label;
        this.most = 50;
    }

    public int? Most
    {
        get
        {
            return this.most;
        }
        set
        {
            this.most = value;
        }
    }

    public bool Differs(int n)
    {
        int? subject1 = this.most;
        return (subject1 == null ? 0 : subject1.Value) != n;
    }

    public bool IsAt(int n)
    {
        int? subject3 = this.most;
        return (subject3 == null ? 0 : subject3.Value) == n;
    }
}
