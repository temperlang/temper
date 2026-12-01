using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;

namespace CallbackChanges;

public static class CallbackChangesGlobal
{
    internal static readonly IList<int> f;
    internal static int peeks;
    internal static readonly IList<int> t;
    internal static readonly IList<int> u;
    internal static readonly IList<int> s;

    internal static string Show(IReadOnlyList<int> ls)
    {
        return Listed.Join(ls, ",", (int n) => n.ToString(CultureInfo.InvariantCulture));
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
        IReadOnlyList<int> kept = Listed.ToReadOnlyList(Enumerable.Where(Listed.AsReadOnly(e), (int n) => n > 0));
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
        t = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn3(int a, int z)
        {
            Listed.Set(t, 0, 99);
            return a - z;
        }
        Listed.Sort(t, (Func<int, int, int>)fn3);
        u = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn4(int a, int z)
        {
            int last = Listed.RemoveLast(u);
            u.Add(last + 10);
            return a - z;
        }
        Listed.Sort(u, (Func<int, int, int>)fn4);
        console.Log("same length " + Show(Listed.AsReadOnly(t)) + " " + Show(Listed.AsReadOnly(u)));
        s = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn5(int a, int z)
        {
            if (s.Count < 40)
            {
                s.Add(0);
            }
            return a - z;
        }
        Listed.Sort(s, (Func<int, int, int>)fn5);
        console.Log("sorted " + s.Count.ToString(CultureInfo.InvariantCulture));
    }
}
