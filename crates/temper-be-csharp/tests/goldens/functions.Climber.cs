using System.Globalization;
using System.Linq;
using TemperLang.Core;

namespace Functions;

internal class Climber
{
    private readonly int limit;

    public Climber(int limit)
    {
        this.limit = limit;
    }

    public int Limit
    {
        get
        {
            return this.limit;
        }
    }

    public int Scaled(int x)
    {
        return x * this.limit;
    }

    public string Evens()
    {
        int descend(int n)
        {
            if (n <= this.limit)
            {
                return 0;
            }
            else
            {
                return descend(n - 2) + 1;
            }
        }
        return descend(10).ToString(CultureInfo.InvariantCulture) + " " + Listed.Join(Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<int>(5, 7), descend)), ",", (int n2) => n2.ToString(CultureInfo.InvariantCulture));
    }

    public int Odds(int from)
    {
        int ascend(int n)
        {
            if (n >= this.limit)
            {
                return n;
            }
            else
            {
                return ascend(n + 2);
            }
        }
        return ascend(from);
    }

    public int Ping(int k)
    {
        int pinged(int j)
        {
            if (j <= 0)
            {
                return this.limit;
            }
            else
            {
                return ponged(j - 1);
            }
        }
        int ponged(int j2)
        {
            return pinged(j2 - 1) + Listed.Get(Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<int>(1), (int x) => this.Scaled(x))), 0);
        }
        return pinged(k);
    }
}
