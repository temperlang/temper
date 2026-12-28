using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Sorting;

public static class SortingGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly IReadOnlyList<string> shapeNames;
    internal static readonly Random random;

    internal static void MungeInts(IReadOnlyList<int> ints)
    {
        IList<int> builder = new List<int>(ints);
        Listed.Sort(builder, (int a, int b) => a - b);
        console.Log(Listed.Join(Listed.Sorted(ints, (int a2, int b2) => a2 - b2), ", ", (int a3) => a3.ToString(CultureInfo.InvariantCulture)));
        console.Log(Listed.Join(builder, ", ", (int a4) => a4.ToString(CultureInfo.InvariantCulture)));
    }

    internal static void MungeFloats(IReadOnlyList<double> floats)
    {
        IList<double> builder = new List<double>(floats);
        Func<double, double, int> compareFloats = (double a, double b) => (int)Float64.Sign(a - b);
        Listed.Sort(builder, new Comparison<double>(compareFloats));
        console.Log(Listed.Join(Listed.Sorted(floats, new Comparison<double>(compareFloats)), ", ", (double a2) => FormatFloat64(a2)));
        console.Log(Listed.Join(builder, ", ", (double a3) => FormatFloat64(a3)));
    }

    internal static int ShapeKey(string name, int n, int i, Random random)
    {
        int key;
        int int32;
        if (name == "descending_big")
        {
            int32 = i == n - 1 ? n : n - 1 - i;
        }
        else
        {
            int value;
            if (name == "descending_rest")
            {
                value = i < Core.DivSafe(2 * n, 3) ? n - 1 - i : random.Next(n + 1);
            }
            else
            {
                int int32_2;
                if (name == "dups")
                {
                    int32_2 = random.Next(4);
                }
                else
                {
                    int int32_3;
                    if (name == "equal")
                    {
                        int32_3 = 7;
                    }
                    else
                    {
                        int int32_4;
                        if (name == "nearly")
                        {
                            int32_4 = n > 1 && i == n - 1 ? 0 : i + 1;
                        }
                        else
                        {
                            int int32_5;
                            if (name == "random")
                            {
                                int32_5 = random.Next(n + 1);
                            }
                            else
                            {
                                int int32_6;
                                if (name == "reversed")
                                {
                                    int32_6 = n - 1 - i;
                                }
                                else
                                {
                                    int int32_7;
                                    if (name == "reversed_dups")
                                    {
                                        int32_7 = Core.DivSafe(n - 1 - i, 3);
                                    }
                                    else
                                    {
                                        int int32_8;
                                        if (name == "sawtooth")
                                        {
                                            int32_8 = Core.ModSafe(i + 1, 5);
                                        }
                                        else
                                        {
                                            int int32_9;
                                            if (name == "sorted")
                                            {
                                                int32_9 = i + 1;
                                            }
                                            else
                                            {
                                                int int32_10;
                                                if (name == "sorted_tail")
                                                {
                                                    int32_10 = i >= n - 3 ? random.Next(n + 1) : i + 1;
                                                }
                                                else
                                                {
                                                    int int32_11;
                                                    if (name == "swapped")
                                                    {
                                                        int32_11 = i == Core.DivSafe(n, 2) - 1 ? i + 2 : i == Core.DivSafe(n, 2) && i > 0 ? i : i + 1;
                                                    }
                                                    else
                                                    {
                                                        Environment.FailFast("panic");
                                                        throw new InvalidOperationException();
                                                    }
                                                    int32_10 = int32_11;
                                                }
                                                int32_9 = int32_10;
                                            }
                                            int32_8 = int32_9;
                                        }
                                        int32_7 = int32_8;
                                    }
                                    int32_6 = int32_7;
                                }
                                int32_5 = int32_6;
                            }
                            int32_4 = int32_5;
                        }
                        int32_3 = int32_4;
                    }
                    int32_2 = int32_3;
                }
                value = int32_2;
            }
            int32 = value;
        }
        key = int32;
        return key;
    }

    internal static IReadOnlyList<Item> ShapeItems(string name, int n, Random random)
    {
        IList<Item> items = new List<Item>();
        {
            int i = 0;
            while (i < n)
            {
                items.Add(new Item(ShapeKey(name, n, i, random), i));
                i = i + 1;
            }
        }
        return Listed.ToReadOnlyList(items);
    }

    internal static IReadOnlyList<Item> Reference(IReadOnlyList<Item> items)
    {
        int most = 0;
        {
            int length = items.Count;
            int i = 0;
            while (i < length)
            {
                Item item = Listed.Get(items, i);
                i = i + 1;
                most = Math.Max(most, item.Key);
            }
        }
        IList<int> starts = new List<int>();
        {
            int k = 0;
            while (k <= most + 1)
            {
                starts.Add(0);
                k = k + 1;
            }
        }
        {
            int length = items.Count;
            int i = 0;
            while (i < length)
            {
                Item item = Listed.Get(items, i);
                i = i + 1;
                Listed.Set(starts, item.Key + 1, Listed.Get(starts, item.Key + 1) + 1);
            }
        }
        {
            int k = 1;
            while (k <= most + 1)
            {
                Listed.Set(starts, k, Listed.Get(starts, k) + Listed.Get(starts, k - 1));
                k = k + 1;
            }
        }
        IList<Item> @out = new List<Item>(items);
        {
            int length = items.Count;
            int i = 0;
            while (i < length)
            {
                Item item = Listed.Get(items, i);
                i = i + 1;
                Listed.Set(@out, Listed.Get(starts, item.Key), item);
                Listed.Set(starts, item.Key, Listed.Get(starts, item.Key) + 1);
            }
        }
        return Listed.ToReadOnlyList(@out);
    }

    internal static bool SameOrder(IReadOnlyList<Item> got, IReadOnlyList<Item> want)
    {
        if (got.Count != want.Count)
        {
            return false;
        }
        {
            int i = 0;
            while (i < want.Count)
            {
                if (Listed.Get(got, i).Index != Listed.Get(want, i).Index)
                {
                    return false;
                }
                i = i + 1;
            }
        }
        return true;
    }

    /// <param name="compare"><c>int Comparator&lt;Item&gt;(Item left, Item right)</c></param>
    internal static bool CheckSorts(string what, IReadOnlyList<Item> items, Comparison<Item> compare)
    {
        IReadOnlyList<Item> want = Reference(items);
        IList<Item> builder = new List<Item>(items);
        bool ok = true;
        if (!SameOrder(Listed.Sorted(items, compare), want))
        {
            console.Log(what + ": List sorted differs");
            ok = false;
        }
        if (!SameOrder(Listed.Sorted(builder, compare), want))
        {
            console.Log(what + ": ListBuilder sorted differs");
            ok = false;
        }
        if (!SameOrder(Listed.AsReadOnly(builder), items))
        {
            console.Log(what + ": sorted changed its input");
            ok = false;
        }
        Listed.Sort(builder, compare);
        if (!SameOrder(Listed.AsReadOnly(builder), want))
        {
            console.Log(what + ": ListBuilder sort differs");
            ok = false;
        }
        return ok;
    }

    /// <param name="compare"><c>int Comparator&lt;Item&gt;(Item left, Item right)</c></param>
    internal static void BySign(string label, Comparison<Item> compare)
    {
        bool ok = true;
        {
            int length = shapeNames.Count;
            int i = 0;
            while (i < length)
            {
                string name = Listed.Get(shapeNames, i);
                i = i + 1;
                {
                    IReadOnlyList<int> list = Listed.CreateReadOnlyList<int>(2, 13, 100, 1000);
                    int length2 = list.Count;
                    int i2 = 0;
                    while (i2 < length2)
                    {
                        int n = Listed.Get(list, i2);
                        i2 = i2 + 1;
                        if (!CheckSorts(name + " " + n.ToString(CultureInfo.InvariantCulture) + " by " + label, ShapeItems(name, n, random), compare))
                        {
                            ok = false;
                        }
                    }
                }
            }
        }
        if (ok)
        {
            console.Log("by " + label + " ok");
        }
    }

    internal static int MillionsApart(Item a, Item b)
    {
        return (a.Key - b.Key) * 1000000;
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

    static SortingGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Sorting");
        IList<Entry> entries = new List<Entry>(Listed.CreateReadOnlyList<Entry>(new Entry(0, 0), new Entry(1, 1), new Entry(2, 2), new Entry(3, 0), new Entry(4, 1), new Entry(5, 2), new Entry(6, 0), new Entry(7, 1), new Entry(8, 2)));
        IReadOnlyList<Entry> sortedEntries = Listed.Sorted(entries, (Entry a, Entry b) => a.Group - b.Group);
        console.Log(Listed.Join(sortedEntries, "\n", (Entry a) => a.ToString()));
        console.Log(Listed.Get(entries, 1).ToString());
        Listed.Sort(entries, (Entry a, Entry b) => a.Group - b.Group);
        console.Log(Listed.Join(entries, "\n", (Entry a) => a.ToString()));
        MungeInts(Listed.CreateReadOnlyList<int>(2, 1));
        MungeFloats(Listed.CreateReadOnlyList<double>(3.4, 1.2));
        Random first = new Random(1172L);
        IList<int> firstValues = new List<int>();
        {
            int i = 0;
            while (i < 5)
            {
                firstValues.Add(first.Next(1000));
                i = i + 1;
            }
        }
        console.Log("prng " + Listed.Join(firstValues, ", ", (int a) => a.ToString(CultureInfo.InvariantCulture)));
        shapeNames = Listed.CreateReadOnlyList<string>("descending_big", "descending_rest", "dups", "equal", "nearly", "random", "reversed", "reversed_dups", "sawtooth", "sorted", "sorted_tail", "swapped");
        IList<int> sizes = new List<int>();
        {
            int n = 0;
            while (n <= 40)
            {
                sizes.Add(n);
                n = n + 1;
            }
        }
        Listed.AddAll(sizes, Listed.CreateReadOnlyList<int>(63, 64, 65, 100, 257, 1000, 3001));
        random = new Random(1172L);
        {
            int length = shapeNames.Count;
            int i2 = 0;
            while (i2 < length)
            {
                string name = Listed.Get(shapeNames, i2);
                i2 = i2 + 1;
                int passed = 0;
                {
                    IReadOnlyList<int> list = Listed.ToReadOnlyList(sizes);
                    int length2 = list.Count;
                    int i3 = 0;
                    while (i3 < length2)
                    {
                        int n2 = Listed.Get(list, i3);
                        i3 = i3 + 1;
                        bool ok = CheckSorts(name + " " + n2.ToString(CultureInfo.InvariantCulture), ShapeItems(name, n2, random), (Item a, Item b) => a.Key - b.Key);
                        if (ok)
                        {
                            passed = passed + 1;
                        }
                    }
                }
                console.Log(name + ": " + passed.ToString(CultureInfo.InvariantCulture) + " sizes ok");
            }
        }
        BySign("Int difference * 1", (Item a, Item b) => a.Key - b.Key);
        BySign("Int difference * 1000000", MillionsApart);
        BySign("Float64 difference * 0.25", (Item a, Item b) => (int)Float64.Sign(((double)a.Key - (double)b.Key) * 0.25));
        console.Log("prng ends at " + random.State.ToString(CultureInfo.InvariantCulture));
    }
}
