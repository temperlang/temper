using Counter = System.Func<int>;

namespace Functions;

internal class Countdown
{
    private int left;

    public Countdown(int left)
    {
        this.left = left;
    }

    public int Left
    {
        get
        {
            return this.left;
        }
        set
        {
            this.left = value;
        }
    }

    /// <returns><c>int Counter()</c></returns>
    public Counter Stepper()
    {
        int down(int n)
        {
            if (n <= 0)
            {
                return this.left;
            }
            else
            {
                this.left = this.left - 1;
                return down(n - 1);
            }
        }
        return () => down(2);
    }
}
