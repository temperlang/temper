using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace CallbackChanges;

public static class CallbackChangesGlobal
{
    internal static readonly IList<int> f;
    internal static int peeks;
    internal static readonly IList<int> g;
    internal static readonly IList<string> w;
    internal static readonly IList<string> v;
    internal static readonly IList<int> h;
    internal static readonly IList<int> j;
    internal static readonly IList<int> k;
    internal static readonly IList<int> r;
    internal static readonly IList<int> t;
    internal static readonly IList<int> u;
    internal static readonly IList<int> s;

    internal static string Show(IReadOnlyList<int> ls)
    {
        return Listed.Join(ls, ",", (int n) => n.ToString(CultureInfo.InvariantCulture));
    }

    internal static IList<string> Words()
    {
        IList<string> w = new List<string>();
        {
            int i = 0;
            while (i < 3)
            {
                w.Add("w" + i.ToString(CultureInfo.InvariantCulture));
                i = i + 1;
            }
        }
        return w;
    }

    static CallbackChangesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("CallbackChanges");
        IList<int> b = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        Listed.AddAll(b, Listed.AsReadOnly(b));
        IList<int> c = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        Listed.AddAll(c, Listed.AsReadOnly(c), 1);
        IList<int> d = new List<int>(Listed.CreateReadOnlyList<int>(1, 2, 3));
        IReadOnlyList<int> removed = Listed.Splice(d, 1, 1, Listed.AsReadOnly(d));
        console.Log("self " + Show(Listed.AsReadOnly(b)) + " " + Show(Listed.AsReadOnly(c)) + " " + Show(Listed.AsReadOnly(d)) + " " + Show(removed));
        IList<int> e = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        IReadOnlyList<int> kept = Listed.Filter(e, (int n) => n > 0);
        e.Add(3);
        console.Log("filter " + Show(kept) + " " + Show(Listed.AsReadOnly(e)));
        f = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        peeks = 0;
        int fn2(int a, int z)
        {
            peeks = peeks + f.Count;
            return a - z;
        }
        Listed.Sort(f, (Func<int, int, int>)fn2);
        console.Log("peeking " + Show(Listed.AsReadOnly(f)));
        g = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        int fn3(int sum, int n)
        {
            if (g.Count < 4)
            {
                g.Add(9);
            }
            return sum * 10 + n;
        }
        int grown = Listed.ReduceFrom(Listed.AsReadOnly(g), 0, (Func<int, int, int>)fn3);
        console.Log("reduceFrom growing " + grown.ToString(CultureInfo.InvariantCulture));
        w = Words();
        string fn4(string s)
        {
            if (w.Count > 1)
            {
                Listed.RemoveLast(w);
            }
            return s;
        }
        IReadOnlyList<string> shrunk = Listed.Map(Listed.AsReadOnly(w), (Func<string, string>)fn4);
        console.Log("map shrinking " + Listed.Join(shrunk, ",", (string s) => s));
        v = Words();
        string fn6(string acc, string s)
        {
            if (v.Count > 1)
            {
                Listed.RemoveLast(v);
            }
            return acc + s;
        }
        string all = Listed.Reduce(v, (Func<string, string, string>)fn6);
        console.Log("reduce shrinking " + all);
        h = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        bool fn7(int n)
        {
            if (h.Count < 4)
            {
                h.Add(9);
            }
            return true;
        }
        IReadOnlyList<int> filtered = Listed.Filter(h, (Func<int, bool>)fn7);
        console.Log("filter growing " + Show(filtered));
        j = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        string fn8(int n)
        {
            if (j.Count < 4)
            {
                j.Add(9);
            }
            return n.ToString(CultureInfo.InvariantCulture);
        }
        string joined = Listed.Join(j, ",", (Func<int, string>)fn8);
        console.Log("join growing " + joined);
        k = new List<int>(Listed.CreateReadOnlyList<int>(1, 2, 3));
        int fn9(int n)
        {
            if (n == 1)
            {
                Listed.Set(k, 1, 7);
            }
            return n;
        }
        IReadOnlyList<int> seen = Listed.Map(Listed.AsReadOnly(k), (Func<int, int>)fn9);
        console.Log("map setting " + Show(seen));
        r = new List<int>(Listed.CreateReadOnlyList<int>(1, 2, 3, 4));
        int fn10(int sum, int n)
        {
            Listed.RemoveLast(r);
            return sum * 10 + n;
        }
        int fromIndex = Listed.ReduceFromIndex(Listed.AsReadOnly(r), 0, 1, (Func<int, int, int>)fn10);
        console.Log("reduceFromIndex shrinking " + fromIndex.ToString(CultureInfo.InvariantCulture));
        t = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn11(int a, int z)
        {
            Listed.Set(t, 0, 99);
            return a - z;
        }
        Listed.Sort(t, (Func<int, int, int>)fn11);
        u = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn12(int a, int z)
        {
            int last = Listed.RemoveLast(u);
            u.Add(last + 10);
            return a - z;
        }
        Listed.Sort(u, (Func<int, int, int>)fn12);
        console.Log("same length " + Show(Listed.AsReadOnly(t)) + " " + Show(Listed.AsReadOnly(u)));
        s = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn13(int a, int z)
        {
            if (s.Count < 40)
            {
                s.Add(0);
            }
            return a - z;
        }
        Listed.Sort(s, (Func<int, int, int>)fn13);
        console.Log("sorted " + s.Count.ToString(CultureInfo.InvariantCulture));
    }
}
