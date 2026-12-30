using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Blocks;

public static class BlocksGlobal
{
    internal static readonly ILoggingConsole console;

    internal static int Helper()
    {
        return 1;
    }

    internal static int Shadowed()
    {
        int t = 0;
        {
            int helper = 5;
            t = t + helper;
        }
        return t + Helper();
    }

    internal static string Redeclared()
    {
        string s = "";
        {
            int x = 1;
            s = s + (x + 1).ToString(CultureInfo.InvariantCulture);
        }
        {
            string x = "a";
            s = s + x + "b";
        }
        return s;
    }

    internal static int Scoped(int n)
    {
        int t = 0;
        {
            int doubled = n * 2;
            t = t + doubled;
        }
        int i = 0;
        while (i < n)
        {
            t = t + i;
            i = i + 1;
        }
        t = t + 1;
        return t;
    }

    internal static IReadOnlyList<int> Counts()
    {
        return Listed.CreateReadOnlyList<int>(1, 2, 3);
    }

    internal static int Held()
    {
        int t = 0;
        {
            IReadOnlyList<int> list = Counts();
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                int c = Listed.Get(list, i);
                i = i + 1;
                t = t + c;
            }
        }
        IList<int> b = new List<int>();
        while (b.Count < 3)
        {
            t = t + 1;
            b.Add(t);
        }
        {
            IReadOnlyList<int> list = Counts();
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                int c = Listed.Get(list, i);
                i = i + 1;
                IReadOnlyList<int> list2 = Counts();
                int length2 = list2.Count;
                int i2 = 0;
                while (i2 < length2)
                {
                    int d = Listed.Get(list2, i2);
                    i2 = i2 + 1;
                    if (d > c)
                    {
                        goto outerNext;
                    }
                    if (c == 3)
                    {
                        goto outerEnd;
                    }
                    t = t + d;
                }
                outerNext: ;
            }
            outerEnd: ;
        }
        return t;
    }

    internal static int Chain(int n)
    {
        int d;
        if (n == 0)
        {
            d = 10;
        }
        else if (n == 1)
        {
            d = 11;
        }
        else
        {
            d = 12;
        }
        return d + n;
    }

    internal static int Again(int n)
    {
        int d;
        if (n > 0)
        {
            d = n;
        }
        else
        {
            d = -n;
        }
        d = d + 1;
        return d;
    }

    internal static int Partial(int n)
    {
        int total = 0;
        int d;
        if (n > 0)
        {
            d = n;
            total = total + d;
        }
        else
        {
            console.Log("none");
        }
        return total;
    }

    internal static int Unset(int n)
    {
        int d;
        if (n > 0)
        {
            d = n * 2;
        }
        else
        {
            console.Log("unset");
        }
        return n;
    }

    static BlocksGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Blocks");
        console.Log("shadowed " + Shadowed().ToString(CultureInfo.InvariantCulture));
        console.Log("redeclared " + Redeclared());
        console.Log("scoped " + Scoped(3).ToString(CultureInfo.InvariantCulture));
        console.Log("held " + Held().ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"chain {Chain(0)} {Chain(1)} {Chain(2)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"again {Again(2)} {Again(-3)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"partial {Partial(2)} {Partial(0)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"unset {Unset(3)} {Unset(0)}"));
    }
}
