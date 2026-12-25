using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using BlockBody = System.Action;

namespace Locals;

public static class LocalsGlobal
{
    internal static readonly ILoggingConsole console;

    internal static string Show(IReadOnlyList<int> x)
    {
        IList<string> s = new List<string>();
        s.Add("[");
        string c = "";
        {
            int i = 0;
            while (i < x.Count)
            {
                s.Add(c);
                s.Add(Listed.Get(x, i).ToString(CultureInfo.InvariantCulture));
                c = ", ";
                i = i + 1;
            }
        }
        s.Add("]");
        return Listed.Join(s, "", (string v) => v);
    }

    /// <param name="b"><c>T Supplier&lt;T&gt;()</c></param>
    internal static T NestBlock<T>(Func<T> b)
    {
        return b();
    }

    /// <param name="b"><c>void BlockBody()</c></param>
    internal static void NestBlockVoid(BlockBody b)
    {
        b();
    }

    internal static void ConstantCapture(IReadOnlyList<int> x, int a)
    {
        int b = a * 1;
        IReadOnlyList<int> @out = Listed.Map(x, (int n) => n + b);
        console.Log("constantCapture = " + Show(@out));
    }

    internal static void ConstantCaptureNested(IReadOnlyList<int> x, int a)
    {
        int b = a * 1;
        IReadOnlyList<int> @out = NestBlock(() => Listed.Map(x, (int n) => n + b));
        console.Log("constantCaptureNested = " + Show(@out));
    }

    internal static void MutableCapture(IReadOnlyList<int> x)
    {
        int sum = 0;
        int fn(int n)
        {
            sum = sum + n;
            return sum;
        }
        IReadOnlyList<int> @out = Listed.Map(x, (Func<int, int>)fn);
        console.Log("mutableCapture = " + Show(@out) + "; sum=" + sum.ToString(CultureInfo.InvariantCulture));
    }

    internal static void MutableCaptureNested(IReadOnlyList<int> x)
    {
        int sum = 0;
        IReadOnlyList<int> fn()
        {
            int fn2(int n)
            {
                sum = sum + n;
                return sum;
            }
            return Listed.Map(x, (Func<int, int>)fn2);
        }
        IReadOnlyList<int> @out = NestBlock((Func<IReadOnlyList<int>>)fn);
        console.Log("mutableCaptureNested = " + Show(@out) + "; sum=" + sum.ToString(CultureInfo.InvariantCulture));
    }

    public static void Thresh(IReadOnlyList<int> values, int value)
    {
        value = value + 1;
        IReadOnlyList<int> result = Listed.Filter(values, (int it) => it > value);
        console.Log("thresh length = " + result.Count.ToString(CultureInfo.InvariantCulture));
    }

    public static void Thresh2(IReadOnlyList<int> values, int value)
    {
        int value2 = value;
        value2 = value2 + 1;
        IReadOnlyList<int> result = Listed.Filter(values, (int it) => it > value2);
        console.Log("thresh2 length = " + result.Count.ToString(CultureInfo.InvariantCulture));
    }

    internal static void SelfRecursion(IReadOnlyList<int> x)
    {
        void mapper(int i, IList<int> @out)
        {
            if (i < x.Count)
            {
                @out.Add(Listed.Get(x, i) * 2);
                mapper(i + 1, @out);
            }
        }
        IList<int> @out2 = new List<int>();
        mapper(0, @out2);
        console.Log("selfRecursion = " + Show(Listed.AsReadOnly(@out2)));
    }

    internal static void SelfRecursionNested(IReadOnlyList<int> x)
    {
        void mapper(int i, IList<int> @out)
        {
            void fn2()
            {
                if (i < x.Count)
                {
                    @out.Add(Listed.Get(x, i) * 2);
                    mapper(i + 1, @out);
                }
            }
            NestBlockVoid(fn2);
        }
        IList<int> @out2 = new List<int>();
        mapper(0, @out2);
        console.Log("selfRecursionNested = " + Show(Listed.AsReadOnly(@out2)));
    }

    internal static void MutualRecursion(IReadOnlyList<int> x)
    {
        void walker(int i, IList<int> @out)
        {
            if (i < x.Count)
            {
                putter(i, @out);
            }
        }
        void putter(int i2, IList<int> @out2)
        {
            @out2.Add(Listed.Get(x, i2) * 2);
            walker(i2 + 1, @out2);
        }
        IList<int> @out3 = new List<int>();
        walker(0, @out3);
        console.Log("mutualRecursion = " + Show(Listed.AsReadOnly(@out3)));
    }

    internal static int SumTallies(int n)
    {
        Func<Tally, Tally, Tally, Tally> add = (Tally a, Tally b, Tally c) => new Tally(a.N + b.N + c.N);
        Func<Tally, int, Tally, Tally> scale = (Tally a2, int k, Tally b2) => new Tally((a2.N + b2.N) * k);
        return add(new Tally(n), scale(new Tally(n), 2, new Tally(n)), new Tally(n)).N;
    }

    internal static T PickOf<T>(T a, T b, T c, int i)
    {
        T pick(T x, T y, T z)
        {
            if (i == 0)
            {
                return x;
            }
            else if (i == 1)
            {
                return y;
            }
            else
            {
                return z;
            }
        }
        return pick(a, b, c);
    }

    internal static string Kinds(int n)
    {
        IList<string> @out = new List<string>();
        Func<long, bool, int?, string> describe = (long a, bool b, int? c) => string.Create(CultureInfo.InvariantCulture, $"{a} {(b ? "true" : "false")} {(c == null ? -1 : c.Value)}");
        Func<string, int, double, double> weigh = (string s, int i, double d) => (double)i * d + (double)StringUtil.CountBetween(s, 0, s.Length);
        Func<string, string, string, bool> joinsTo = (string a2, string b2, string c2) => a2 + b2 == c2;
        void note(string a3, int b3, double c3)
        {
            @out.Add(a3 + b3.ToString(CultureInfo.InvariantCulture) + ":" + FormatFloat64(c3));
        }
        void noteTwo(string a4, int k)
        {
            @out.Add(a4 + k.ToString(CultureInfo.InvariantCulture));
        }
        note("w", n, weigh("ab", n, 0.5));
        noteTwo("k", n);
        return describe(1234567890123L, n > 1, null) + " " + (joinsTo("a", "b", "ab") ? "true" : "false") + " " + Listed.Join(@out, " ", (string x) => x);
    }

    internal static IList<int> GatherHandlers(Hub<int> hub)
    {
        IList<int> items = new List<int>();
        {
            int i = 0;
            while (i < 3)
            {
                int i2 = i;
                hub.OnAction((int item) => items.Add(item + i2));
                i = i + 1;
            }
        }
        return items;
    }

    internal static string FormatFloat64(double d)
    {
        if (double.IsInfinity(d))
        {
            return d < 0 ? "-Infinity" : "Infinity";
        }
        if (double.IsNaN(d))
        {
            return "NaN";
        }
        string s = d.ToString(global::System.Globalization.CultureInfo.InvariantCulture);
        int e = s.IndexOf('E', global::System.StringComparison.Ordinal);
        string main = e == -1 ? s : s[..e];
        string frac = main.Contains('.', global::System.StringComparison.Ordinal) ? "" : ".0";
        string exp = e == -1 ? "" : string.Concat("e", global::System.MemoryExtensions.AsSpan(s, e + 1));
        return main + frac + exp;
    }

    static LocalsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Locals");
        ConstantCapture(Listed.CreateReadOnlyList<int>(1, 2, 3), 1);
        ConstantCaptureNested(Listed.CreateReadOnlyList<int>(1, 2, 3), 1);
        MutableCapture(Listed.CreateReadOnlyList<int>(1, 2, 3));
        MutableCaptureNested(Listed.CreateReadOnlyList<int>(1, 2, 3));
        Thresh(Listed.CreateReadOnlyList<int>(4, 5, 6), 4);
        Thresh2(Listed.CreateReadOnlyList<int>(4, 5, 6), 4);
        SelfRecursion(Listed.CreateReadOnlyList<int>(1, 2, 3));
        SelfRecursionNested(Listed.CreateReadOnlyList<int>(1, 2, 3));
        MutualRecursion(Listed.CreateReadOnlyList<int>(1, 2, 3));
        console.Log("sumTallies = " + SumTallies(1).ToString(CultureInfo.InvariantCulture));
        console.Log("pickOf = " + PickOf("a", "b", "c", 1));
        console.Log("kinds = " + Kinds(2));
        console.Log("last = " + new Trio<string>("x", "y", "z").Last());
        Hub<int> hub = new Hub<int>();
        IList<int> items = GatherHandlers(hub);
        hub.ActionPerformed(1);
    }
}
