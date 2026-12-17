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
    internal static readonly IList<string> x;
    internal static readonly IList<string> y;
    internal static readonly IList<string> z;
    internal static readonly IList<string> jw;
    internal static readonly IList<int> nest;
    internal static IEnumerable<string> current;
    internal static readonly IList<int> t;
    internal static readonly IList<int> u;
    internal static readonly IList<int> s;

    internal static string Show(IReadOnlyList<int> ls)
    {
        return Listed.Join(ls, ",", (int n) => n.ToString(CultureInfo.InvariantCulture));
    }

    internal static IList<string> Words(int n)
    {
        IList<string> w = new List<string>();
        {
            int i = 0;
            while (i < n)
            {
                w.Add("w" + i.ToString(CultureInfo.InvariantCulture));
                i = i + 1;
            }
        }
        return w;
    }

    internal static string ShowWords(IReadOnlyList<string> ls)
    {
        return Listed.Join(ls, ",", (string s) => s);
    }

    internal static int Total<L>(L ls)
        where L : IReadOnlyList<int>
    {
        return Listed.ReduceFrom(ls, 0, (int sum, int n) => sum + n);
    }

    internal static int TotalValues<M>(M m)
        where M : IReadOnlyDictionary<string, int>
    {
        return Listed.ReduceFrom(Mapped.ToList(m), 0, (int sum, KeyValuePair<string, int> e) => sum + e.Value);
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Supplier&lt;IEnumerable&lt;T&gt;&gt;()</c></param>
    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    internal static IEnumerable<string> Fresh()
    {
        IEnumerable<string> fn()
        {
            int caseIndex = 0;
            int i = 0;
            IGeneratorResult<string> convertedCoroutine(IEnumerable<string> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 0;
                            caseIndex = 1;
                            break;
                        case 1:
                            if (i < 1)
                            {
                                caseIndex = 2;
                            }
                            else
                            {
                                caseIndex = -1;
                            }
                            break;
                        case 2:
                            caseIndex = 3;
                            return new ValueResult<string>(ShowWords(Listed.AsReadOnly(Words(1))));
                        case 3:
                            i = i + 1;
                            caseIndex = 1;
                            break;
                        default:
                            return Core.Done<string>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<string>((Func<IEnumerable<string>, IGeneratorResult<string>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<string>>)fn);
    }

    internal static string Stepped(IEnumerable<string> g)
    {
        IList<string> got = new List<string>();
        IGeneratorResult<string> r = Core.GeneratorNext(g);
        if (r is ValueResult<string>)
        {
            got.Add(((ValueResult<string>)r).Value);
        }
        if (got.Count == 0)
        {
            return "done";
        }
        else
        {
            return Listed.Get(got, 0);
        }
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
        IReadOnlyList<int> kept = Listed.Filter(Listed.AsReadOnly(e), (int n) => n > 0);
        e.Add(3);
        console.Log("filter " + Show(kept) + " " + Show(Listed.AsReadOnly(e)));
        f = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        peeks = 0;
        int fn2(int a, int z)
        {
            peeks = peeks + f.Count;
            return a - z;
        }
        Listed.Sort(f, (Comparison<int>)fn2);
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
        w = Words(3);
        string fn4(string s)
        {
            if (w.Count > 1)
            {
                Listed.RemoveLast(w);
            }
            return s;
        }
        IReadOnlyList<string> shrunk = Listed.Map(Listed.AsReadOnly(w), (Func<string, string>)fn4);
        console.Log("map shrinking " + ShowWords(shrunk));
        v = Words(3);
        string fn5(string acc, string s)
        {
            if (v.Count > 1)
            {
                Listed.RemoveLast(v);
            }
            return acc + s;
        }
        string all = Listed.Reduce(Listed.AsReadOnly(v), (Func<string, string, string>)fn5);
        console.Log("reduce shrinking " + all);
        h = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        bool fn6(int n)
        {
            if (h.Count < 4)
            {
                h.Add(9);
            }
            return true;
        }
        IReadOnlyList<int> filtered = Listed.Filter(Listed.AsReadOnly(h), (Func<int, bool>)fn6);
        console.Log("filter growing " + Show(filtered));
        j = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        string fn7(int n)
        {
            if (j.Count < 4)
            {
                j.Add(9);
            }
            return n.ToString(CultureInfo.InvariantCulture);
        }
        string joined = Listed.Join(Listed.AsReadOnly(j), ",", (Func<int, string>)fn7);
        console.Log("join growing " + joined);
        k = new List<int>(Listed.CreateReadOnlyList<int>(1, 2, 3));
        int fn8(int n)
        {
            if (n == 1)
            {
                Listed.Set(k, 1, 7);
            }
            return n;
        }
        IReadOnlyList<int> seen = Listed.Map(Listed.AsReadOnly(k), (Func<int, int>)fn8);
        console.Log("map setting " + Show(seen));
        r = new List<int>(Listed.CreateReadOnlyList<int>(1, 2, 3, 4));
        int fn9(int sum, int n)
        {
            Listed.RemoveLast(r);
            return sum * 10 + n;
        }
        int fromIndex = Listed.ReduceFromIndex(Listed.AsReadOnly(r), 0, 1, (Func<int, int, int>)fn9);
        console.Log("reduceFromIndex shrinking " + fromIndex.ToString(CultureInfo.InvariantCulture));
        x = Words(4);
        string fn10(string s)
        {
            if (s == "w1")
            {
                Listed.Splice(x, 0, 1);
            }
            return s;
        }
        IReadOnlyList<string> skipping = Listed.Map(Listed.AsReadOnly(x), (Func<string, string>)fn10);
        console.Log("map removing before " + ShowWords(skipping) + " " + ShowWords(Listed.AsReadOnly(x)));
        y = Words(3);
        string fn11(string s)
        {
            y.Clear();
            return s;
        }
        IReadOnlyList<string> cleared = Listed.Map(Listed.AsReadOnly(y), (Func<string, string>)fn11);
        console.Log("map clearing " + ShowWords(cleared) + " " + y.Count.ToString(CultureInfo.InvariantCulture));
        z = Words(3);
        bool fn12(string s)
        {
            if (z.Count > 1)
            {
                Listed.RemoveLast(z);
            }
            return true;
        }
        IReadOnlyList<string> fewer = Listed.Filter(Listed.AsReadOnly(z), (Func<string, bool>)fn12);
        console.Log("filter shrinking " + ShowWords(fewer));
        jw = Words(2);
        string fn13(string s)
        {
            if (jw.Count < 4)
            {
                jw.Add("x" + jw.Count.ToString(CultureInfo.InvariantCulture));
            }
            return s;
        }
        string joinedWords = Listed.Join(Listed.AsReadOnly(jw), ",", (Func<string, string>)fn13);
        console.Log("join growing words " + joinedWords);
        nest = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        string fn14(int n)
        {
            string fn15(int m)
            {
                if (nest.Count < 5)
                {
                    nest.Add(m * 10);
                }
                return m.ToString(CultureInfo.InvariantCulture);
            }
            return Listed.Join(Listed.AsReadOnly(nest), "", (Func<int, string>)fn15);
        }
        IReadOnlyList<string> outer = Listed.Map(Listed.AsReadOnly(nest), (Func<int, string>)fn14);
        console.Log("nested " + ShowWords(outer) + " " + Show(Listed.AsReadOnly(nest)));
        IReadOnlyDictionary<string, int> counts = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, int>>(new KeyValuePair<string, int>("a", 1), new KeyValuePair<string, int>("b", 2)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"type parameters {Total(Listed.CreateReadOnlyList<int>(1, 2, 3))} {TotalValues(counts)}"));
        current = Fresh();
        IEnumerable<string> fn15()
        {
            int caseIndex = 0;
            int i = 0;
            IGeneratorResult<string> convertedCoroutine(IEnumerable<string> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 0;
                            caseIndex = 1;
                            break;
                        case 1:
                            if (i < 2)
                            {
                                caseIndex = 2;
                            }
                            else
                            {
                                caseIndex = -1;
                            }
                            break;
                        case 2:
                            if (i == 1)
                            {
                                caseIndex = 3;
                            }
                            else
                            {
                                caseIndex = 5;
                            }
                            break;
                        case 3:
                            {
                                current = Fresh();
                            }
                            caseIndex = 4;
                            break;
                        case 4:
                            i = i + 1;
                            caseIndex = 1;
                            break;
                        case 5:
                            caseIndex = 4;
                            return new ValueResult<string>("first");
                        default:
                            return Core.Done<string>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<string>((Func<IEnumerable<string>, IGeneratorResult<string>>)convertedCoroutine);
        }
        current = Generated((Func<IEnumerable<string>>)fn15);
        string firstStep = Stepped(current);
        string lastStep = Stepped(current);
        console.Log("generator reassigning " + firstStep + " " + lastStep + " " + Stepped(current));
        t = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn16(int a, int z)
        {
            Listed.Set(t, 0, 99);
            return a - z;
        }
        Listed.Sort(t, (Comparison<int>)fn16);
        u = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn17(int a, int z)
        {
            int last = Listed.RemoveLast(u);
            u.Add(last + 10);
            return a - z;
        }
        Listed.Sort(u, (Comparison<int>)fn17);
        console.Log("same length " + Show(Listed.AsReadOnly(t)) + " " + Show(Listed.AsReadOnly(u)));
        s = new List<int>(Listed.CreateReadOnlyList<int>(3, 1, 2));
        int fn18(int a, int z)
        {
            if (s.Count < 40)
            {
                s.Add(0);
            }
            return a - z;
        }
        Listed.Sort(s, (Comparison<int>)fn18);
        console.Log("sorted " + s.Count.ToString(CultureInfo.InvariantCulture));
    }
}
