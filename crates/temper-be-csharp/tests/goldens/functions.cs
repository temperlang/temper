using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;
using Counter = System.Func<int>;
using IntOp = System.Func<int, int>;
using IntOrder = System.Func<int, int, int>;
using MaybeInt = System.Func<int, int?>;
using Step = System.Func<int, int>;

namespace Functions;

public static class FunctionsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static string seen;
    private static readonly object moduleLock = new();

    internal static Counter MakeCounter(int start)
    {
        int count = start;
        int fn()
        {
            count = count + 1;
            return count;
        }
        return fn;
    }

    /// <param name="f"><c>IntOp</c>: called with x.</param>
    internal static IntOp Twice(IntOp f)
    {
        return (int x) => f(f(x));
    }

    /// <param name="f"><c>IntOp</c>: called with x.</param>
    internal static int ApplyTo(IntOp f, int x)
    {
        return f(x);
    }

    internal static int AddOne(int x)
    {
        return x + 1;
    }

    /// <param name="body"><c>Supplier&lt;SafeGenerator&lt;Empty&gt;&gt;</c>: called with nothing.</param>
    internal static void Drive(int steps, Func<IEnumerable<Tuple<object?>>> body)
    {
        IEnumerable<Tuple<object?>> g = body();
        {
            int s = 0;
            while (s < steps)
            {
                Core.GeneratorNext(g);
                s = s + 1;
            }
        }
    }

    internal static int SumFrom(IReadOnlyList<int> xs, int least)
    {
        int sum = 0;
        {
            int length = xs.Count;
            int i = 0;
            while (i < length)
            {
                int x = Listed.Get(xs, i);
                i = i + 1;
                if (x < least)
                {
                    continue;
                }
                sum = sum + x;
            }
        }
        return sum;
    }

    internal static int Doubles(string s)
    {
        int n = 0;
        int end = s.Length;
        {
            int i = 0;
            int prev = i;
            while (i.CompareTo(end) < 0)
            {
                if (prev.CompareTo(i) < 0 && StringUtil.Get(s, prev) == StringUtil.Get(s, i))
                {
                    n = n + 1;
                }
                prev = i;
                i = StringUtil.Next(s, i);
            }
        }
        return n;
    }

    internal static int Climb(int x)
    {
        int d;
        if (x == 0)
        {
            int down(int n)
            {
                if (n <= x)
                {
                    return 0;
                }
                else
                {
                    return down(n - 1) + 1;
                }
            }
            d = down(3);
        }
        else
        {
            return -1;
        }
        d = d + 1;
        {
            if (d == 4)
            {
                int top = d + 1;
                int up(int n)
                {
                    if (n >= top)
                    {
                        return n;
                    }
                    else
                    {
                        return up(n + 1);
                    }
                }
                return up(d);
            }
            else
            {
                return d;
            }
        }
    }

    internal static bool StringIsPalindrome(string s)
    {
        int i = 0;
        int j = s.Length;
        while (i.CompareTo(j) < 0)
        {
            j = StringUtil.Prev(s, j);
            if (StringUtil.Get(s, i) != StringUtil.Get(s, j))
            {
                return false;
            }
            i = StringUtil.Next(s, i);
        }
        return true;
    }

    internal static int IntOrZero(int? n)
    {
        {
            if (n == null)
            {
                return 0;
            }
            else
            {
                return n.Value;
            }
        }
    }

    internal static T ListFirstOr<T>(IReadOnlyList<T> ls, T d)
    {
        if (ls.Count == 0)
        {
            return d;
        }
        else
        {
            return Listed.Get(ls, 0);
        }
    }

    internal static string StringPadded(string s, int n, string? fill = null)
    {
        string fill2 = fill ?? ".";
        string @out = s;
        {
            int i = 0;
            while (i < n)
            {
                @out = @out + fill2;
                i = i + 1;
            }
        }
        return @out;
    }

    internal static string GatePassed(Gate g, string s)
    {
        return s + " " + (g.Allows(1) ? "true" : "false");
    }

    /// <param name="f"><c>Mapper&lt;T, O&gt;</c>: called with item.</param>
    internal static O ListFirstThrough<T, O>(IReadOnlyList<T> ls, Func<T, O> f)
    {
        return f(Listed.Get(ls, 0));
    }

    /// <param name="keep"><c>Predicate&lt;Int&gt;</c>: called with item.</param>
    internal static IReadOnlyList<int> Kept(IReadOnlyList<int> xs, Func<int, bool> keep)
    {
        return Listed.ToReadOnlyList(Enumerable.Where(xs, keep));
    }

    /// <param name="order"><c>Comparator&lt;Int&gt;</c>: called with left and right.</param>
    internal static IReadOnlyList<int> Ordered(IReadOnlyList<int> xs, Comparison<int> order)
    {
        return Listed.Sorted(xs, order);
    }

    /// <param name="add"><c>Accumulator&lt;Int, Int&gt;</c>: called with accumulated and item.</param>
    internal static int Summed(IReadOnlyList<int> xs, Func<int, int, int> add)
    {
        return Enumerable.Aggregate(xs, 0, add);
    }

    /// <param name="show"><c>EntryMapper&lt;String, Int, String&gt;</c>: called with key and value.</param>
    internal static IReadOnlyList<string> Shown(IReadOnlyDictionary<string, int> m, Func<string, int, string> show)
    {
        return Mapped.ToListWith(m, show);
    }

    /// <param name="see"><c>EntryConsumer&lt;String, Int&gt;</c>: called with key and value.</param>
    internal static void Visited(IReadOnlyDictionary<string, int> m, Action<string, int> see)
    {
        Mapped.ForEach(m, see);
    }

    internal static int Backwards(int a, int b)
    {
        return b - a;
    }

    internal static int OrZero(int? n)
    {
        {
            if (n == null)
            {
                return 0;
            }
            else
            {
                return n.Value;
            }
        }
    }

    /// <param name="m"><c>MaybeInt</c>: called with n.</param>
    internal static int OrLess(MaybeInt m, int n)
    {
        {
            int? subject = m(n);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    static FunctionsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Functions");
        Counter counter = MakeCounter(10);
        counter();
        console.Log("count " + counter().ToString(CultureInfo.InvariantCulture));
        Counter other = MakeCounter(0);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"other {other()} count {counter()}"));
        IntOp addTwo = Twice(AddOne);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"twice {addTwo(5)} {ApplyTo(AddOne, 1)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"triple {ApplyTo(Scaler.Triple, 4)} {Twice(Scaler.Triple)(2)}"));
        IReadOnlyList<int> ns = Listed.CreateReadOnlyList<int>(5, 2, 8, 1, 4);
        IReadOnlyList<int> doubled = Listed.ToReadOnlyList(Enumerable.Select(ns, (int n) => n * 2));
        IReadOnlyList<int> big = Listed.ToReadOnlyList(Enumerable.Where(doubled, (int n) => n > 4));
        console.Log(Listed.Join(big, ", ", (int n) => n.ToString(CultureInfo.InvariantCulture)));
        IReadOnlyList<int> order = Listed.Sorted(ns, (int a, int b) => a - b);
        console.Log(Listed.Join(order, " ", (int n) => n.ToString(CultureInfo.InvariantCulture)));
        int total = 0;
        {
            int length = ns.Count;
            int i2 = 0;
            while (i2 < length)
            {
                int n = Listed.Get(ns, i2);
                i2 = i2 + 1;
                total = total + n;
            }
        }
        console.Log("total " + total.ToString(CultureInfo.InvariantCulture));
        Button button = new Button("hits", MakeCounter(0));
        button.Press();
        console.Log(button.Press());
        IList<Counter> makers = new List<Counter>();
        {
            int i = 0;
            while (i < 3)
            {
                int k = i * 10;
                makers.Add(() => k);
                i = i + 1;
            }
        }
        console.Log(Listed.Join(makers, " ", (Counter c) => c().ToString(CultureInfo.InvariantCulture)));
        IEnumerable<Tuple<object?>> fn8Steps1()
        {
            IList<Counter> fs = new List<Counter>();
            {
                int i = 0;
                while (i < 3)
                {
                    int j = i * 10;
                    fs.Add(() => j);
                    yield return default!;
                    fs.Add(() => j + 1);
                    i = i + 1;
                }
            }
            console.Log(Listed.Join(fs, " ", (Counter c) => c().ToString(CultureInfo.InvariantCulture)));
            yield return default!;
        }
        IGenerator<Tuple<object?>> fn8()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn8Steps1);
        }
        Drive(5, fn8);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"sum {SumFrom(ns, 4)} doubles {Doubles("bookkeeper")}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"climb {Climb(0)} {Climb(1)}"));
        Gate gate = new Gate();
        console.Log("gate " + (gate.Allows(0) ? "true" : "false") + " " + gate.Passed(4).ToString(CultureInfo.InvariantCulture));
        gate.Check = (int x) => x - 1;
        console.Log("gate " + (gate.Allows(1) ? "true" : "false") + " " + (gate.Allows(2) ? "true" : "false") + " " + gate.Passed(4).ToString(CultureInfo.InvariantCulture));
        int? none = gate.Allows(0) ? (int?)3 : null;
        console.Log((StringIsPalindrome("step on no pets") ? "true" : "false") + " " + (StringIsPalindrome("steps") ? "true" : "false"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{IntOrZero(none)} {ListFirstOr(Listed.CreateReadOnlyList<int>(4, 5), 0)} {ListFirstOr(Listed.CreateReadOnlyList<string>("x"), "-")}"));
        console.Log(StringPadded("ab", 2) + " " + StringPadded("ab", 1, "*"));
        console.Log(gate.Passed(4).ToString(CultureInfo.InvariantCulture) + " " + GatePassed(gate, "gate"));
        IReadOnlyList<string> tags = Listed.ToReadOnlyList(Enumerable.Select(ns, (int n) => "<" + n.ToString(CultureInfo.InvariantCulture) + ">"));
        string digits = Enumerable.Aggregate(ns, "", (string s, int n) => s + n.ToString(CultureInfo.InvariantCulture));
        IReadOnlyDictionary<string, int> named = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, int>>(new KeyValuePair<string, int>("a", 1), new KeyValuePair<string, int>("b", 2)));
        IReadOnlyList<string> entries = Mapped.ToListWith(named, (string k, int v) => k + "=" + v.ToString(CultureInfo.InvariantCulture));
        console.Log(Listed.Get(tags, 0) + Listed.Get(tags, 4) + " " + digits + " " + Listed.Join(entries, ",", (string e) => e));
        string hashed = ListFirstThrough(Listed.CreateReadOnlyList<int>(3), (int n) => "#" + n.ToString(CultureInfo.InvariantCulture));
        int bumped = ListFirstThrough(Listed.CreateReadOnlyList<int>(3), (int n) => n + 1);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{hashed} {bumped} {ListFirstOr(Listed.CreateReadOnlyList<int>(4, 5), 0)}"));
        Step viaStep = addTwo;
        IntOp backToOp = viaStep;
        Step stepRef = AddOne;
        Func<int, int> mapping = stepRef;
        Func<int, int> @explicit = viaStep;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"converted {viaStep(1)} {backToOp(2)} {ApplyTo(stepRef, 4)} {mapping(5)} {@explicit(6)}"));
        IReadOnlyList<int> odd = Kept(ns, (int n) => Core.ModSafe(n, 2) == 1);
        IReadOnlyList<int> down = Ordered(ns, (int a, int b) => b - a);
        int sum = Summed(ns, (int a, int n) => a + n);
        IReadOnlyList<string> pairs = Shown(named, (string k, int v) => k + v.ToString(CultureInfo.InvariantCulture));
        Comparison<int> reversed = Backwards;
        IntOrder viaOrder = new IntOrder(reversed);
        IReadOnlyList<int> back = Ordered(ns, new Comparison<int>(viaOrder));
        IntOp widened = (int x) => OrZero(x);
        MaybeInt maybeRef = (int n) => AddOne(n);
        MaybeInt maybeVal;
        IntOp f = widened;
        maybeVal = (int n) => f(n);
        seen = "";
        void fn23(string k, int v)
        {
            lock (moduleLock)
            {
                seen = seen + k;
            }
        }
        Visited(named, fn23);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"roles {Listed.Join(odd, ",", (int n) => n.ToString(CultureInfo.InvariantCulture))} {Listed.Get(down, 0)} {sum} {Listed.Join(pairs, ",", (string e) => e)} {seen} {viaOrder(1, 2)} {Listed.Get(back, 0)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"adapted {OrZero(4)} {OrLess(maybeRef, 1)} {OrLess(maybeVal, 2)}"));
    }
}
