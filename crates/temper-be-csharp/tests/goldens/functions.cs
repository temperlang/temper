using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using Counter = System.Func<int>;
using IntCheck = System.Func<int, bool>;
using IntOp = System.Func<int, int>;
using IntOrder = System.Func<int, int, int>;
using MaybeInt = System.Func<int, int?>;
using Pred = System.Func<int, bool>;
using Step = System.Func<int, int>;

namespace Functions;

public static class FunctionsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly IReadOnlyList<int> ns;
    internal static readonly IReadOnlyDictionary<string, int> named;
    internal static string seen;
    internal static int consumed;
    internal static volatile Tally tallyNow;
    internal static volatile int tallies;
    internal static readonly Func<int, bool> selfCalled;
    internal static readonly Func<int, bool> oddAtTop;
    internal static readonly Func<int, bool> evenAtTop;
    internal static volatile int voided;
    private static readonly object moduleLock = new();

    /// <returns><c>int Counter()</c></returns>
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

    /// <param name="f"><c>int IntOp(int x)</c></param>
    /// <returns><c>int IntOp(int x)</c></returns>
    internal static IntOp Twice(IntOp f)
    {
        return (int x) => f(f(x));
    }

    /// <param name="f"><c>int IntOp(int x)</c></param>
    internal static int ApplyTo(IntOp f, int x)
    {
        return f(x);
    }

    internal static int AddOne(int x)
    {
        return x + 1;
    }

    /// <param name="body"><c>IEnumerable&lt;Tuple&lt;object?&gt;&gt; Supplier&lt;IEnumerable&lt;Tuple&lt;object?&gt;&gt;&gt;()</c></param>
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

    /// <returns><c>int IntOp(int x)</c></returns>
    internal static IntOp Parity(int limit)
    {
        int calls = 0;
        bool isEven(int n)
        {
            calls = calls + 1;
            if (n == 0)
            {
                return true;
            }
            else
            {
                return isOdd(n - 1);
            }
        }
        bool isOdd(int n2)
        {
            if (n2 != 0)
            {
                return isEven(n2 - 1);
            }
            else
            {
                return false;
            }
        }
        int fn3(int n3)
        {
            if (n3 <= limit && isEven(n3))
            {
                return calls;
            }
            else
            {
                return -calls;
            }
        }
        return fn3;
    }

    /// <returns><c>int Counter()</c></returns>
    internal static Counter Escaping(int seed)
    {
        int v = seed;
        Counter ping(int n)
        {
            if (n <= 0)
            {
                int fn2()
                {
                    v = v + 1;
                    return pong(v);
                }
                return fn2;
            }
            else
            {
                return ping(n - 1);
            }
        }
        int pong(int k)
        {
            v = v + 1;
            return k * 2;
        }
        return ping(3);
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

    /// <param name="f"><c>O Mapper&lt;T, O&gt;(T item)</c></param>
    internal static O ListFirstThrough<T, O>(IReadOnlyList<T> ls, Func<T, O> f)
    {
        return f(Listed.Get(ls, 0));
    }

    /// <param name="keep"><c>bool Predicate&lt;int&gt;(int item)</c></param>
    internal static IReadOnlyList<int> Kept(IReadOnlyList<int> xs, Func<int, bool> keep)
    {
        return Listed.Filter(xs, keep);
    }

    /// <param name="order"><c>int Comparator&lt;int&gt;(int left, int right)</c></param>
    internal static IReadOnlyList<int> Ordered(IReadOnlyList<int> xs, Comparison<int> order)
    {
        return Listed.Sorted(xs, order);
    }

    /// <param name="add"><c>int Accumulator&lt;int, int&gt;(int accumulated, int item)</c></param>
    internal static int Summed(IReadOnlyList<int> xs, Func<int, int, int> add)
    {
        return Listed.ReduceFrom(xs, 0, add);
    }

    /// <param name="show"><c>string EntryMapper&lt;string, int, string&gt;(string key, int value)</c></param>
    internal static IReadOnlyList<string> Shown(IReadOnlyDictionary<string, int> m, Func<string, int, string> show)
    {
        return Mapped.ToListWith(m, show);
    }

    /// <param name="see"><c>void EntryConsumer&lt;string, int&gt;(string key, int value)</c></param>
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

    /// <param name="m"><c>int? MaybeInt(int n)</c></param>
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

    /// <param name="f"><c>double Mapper&lt;double, double&gt;(double item)</c></param>
    internal static IReadOnlyList<double> ScaleAll(IReadOnlyList<double> xs, Func<double, double> f)
    {
        return Listed.Map(xs, f);
    }

    /// <param name="f"><c>int Mapper&lt;string, int&gt;(string item)</c></param>
    internal static IReadOnlyList<int> SizeAll(IReadOnlyList<string> xs, Func<string, int> f)
    {
        return Listed.Map(xs, f);
    }

    /// <param name="f"><c>string Mapper&lt;int, string&gt;(int item)</c></param>
    internal static IReadOnlyList<string> NameAll(IReadOnlyList<int> xs, Func<int, string> f)
    {
        return Listed.Map(xs, f);
    }

    /// <param name="f"><c>double Mapper&lt;int, double&gt;(int item)</c></param>
    internal static IReadOnlyList<double> HalveAll(IReadOnlyList<int> xs, Func<int, double> f)
    {
        return Listed.Map(xs, f);
    }

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    internal static T MapTwice<T>(Func<T, T> f, T x)
    {
        return f(f(x));
    }

    /// <returns><c>double Mapper&lt;double, double&gt;(double item)</c></returns>
    internal static Func<double, double> Scaler(double k)
    {
        return (double x) => x * k;
    }

    /// <param name="f"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    internal static int BumpWith(int n, Func<int, int>? f = null)
    {
        Func<int, int> f2 = f ?? AddOne;
        return f2(n);
    }

    /// <param name="maybe"><c>bool Predicate&lt;double&gt;(double item)</c></param>
    /// <returns><c>bool Predicate&lt;double&gt;(double item)</c></returns>
    internal static Func<double, bool> OrNever(Func<double, bool>? maybe)
    {
        {
            if (maybe == null)
            {
                return (double x) => false;
            }
            else
            {
                return maybe;
            }
        }
    }

    internal static void PrimitiveRoles()
    {
        Func<int, int> incr = AddOne;
        Func<double, double> doubleIt = Scaler(2.0);
        Func<long, long> wide = (long n) => n * 3L;
        Func<double, bool> tiny = (double x) => Float64.Compare(x, 1.0) < 0;
        Func<int> three = () => 3;
        Func<double> half = () => 0.5;
        Func<bool> yes = () => true;
        int tally = 0;
        void count(int n2)
        {
            tally = tally + n2;
        }
        Func<double, double, double> times = (double a, double x2) => a * x2;
        Func<string, int, int> keyed = (string k, int v) => v * 10;
        string notes = "";
        void note(string k2, int v2)
        {
            notes = notes + k2 + v2.ToString(CultureInfo.InvariantCulture);
        }
        IReadOnlyList<double> floats = Listed.CreateReadOnlyList<double>(0.5, 1.5, 2.0);
        {
            int length = ns.Count;
            int i = 0;
            while (i < length)
            {
                int item = Listed.Get(ns, i);
                i = i + 1;
                count(item);
            }
        }
        Mapped.ForEach(named, note);
        IReadOnlyList<double> scaled = ScaleAll(floats, doubleIt);
        int fn10(string s)
        {
            if (s == "c")
            {
                return 1;
            }
            else
            {
                return 2;
            }
        }
        IReadOnlyList<int> sizes = SizeAll(Listed.CreateReadOnlyList<string>("ab", "c"), fn10);
        IReadOnlyList<string> names = NameAll(Listed.CreateReadOnlyList<int>(1, 2), (int n3) => "n" + n3.ToString(CultureInfo.InvariantCulture));
        IReadOnlyList<double> halves = HalveAll(Listed.CreateReadOnlyList<int>(1, 3), (int n4) => (double)n4 * 0.5);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"primitive {FormatFloat64(Listed.Get(scaled, 2))} {Listed.Get(sizes, 0)} {Listed.Get(names, 1)} {FormatFloat64(Listed.Get(halves, 1))} {MapTwice(incr, 3)} {FormatFloat64(MapTwice(doubleIt, 1.5))} {ApplyTo(incr, 1)} {wide(2L)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"primitive {Listed.Filter(floats, tiny).Count} {three()} {FormatFloat64(half())} {(yes() ? "true" : "false")} {tally} {FormatFloat64(Listed.ReduceFrom(floats, 1.0, times))} {Listed.Get(Mapped.ToListWith(named, keyed), 1)} {notes}"));
        IReadOnlyList<Func<double, double>> scalers = Listed.CreateReadOnlyList<Func<double, double>>(doubleIt, Scaler(3.0));
        Func<double, bool>? maybeTiny = tiny;
        Func<double, bool> tinyAgain = OrNever(maybeTiny);
        IReadOnlyList<double> kept = Listed.Filter(floats, maybeTiny == null ? ((double x3) => true) : maybeTiny);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"held {FormatFloat64(Listed.Get(scalers, 1)(2.0))} {FormatFloat64(Listed.Get(ScaleAll(floats, Listed.Get(scalers, 0)), 1))} {BumpWith(1)} {BumpWith(2, incr)} {(tinyAgain(0.5) ? "true" : "false")} {Listed.Filter(floats, tinyAgain).Count} {(OrNever(null)(0.5) ? "true" : "false")} {kept.Count}"));
        IReadOnlyList<Func<double, bool>> checks = Listed.CreateReadOnlyList<Func<double, bool>>(maybeTiny == null ? ((double x4) => true) : maybeTiny, tiny);
        IReadOnlyList<Func<int, int>> bumps = Listed.CreateReadOnlyList<Func<int, int>>((int x5) => x5 + 1);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"listed {(Listed.Get(checks, 0)(0.5) ? "true" : "false")} {Listed.Filter(floats, Listed.Get(checks, 1)).Count} {Listed.Get(bumps, 0)(2)}"));
    }

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    internal static T Applied<T>(Func<T, T> f, T x)
    {
        return f(x);
    }

    /// <param name="p"><c>bool Predicate&lt;double&gt;(double item)</c></param>
    internal static bool TinyOrNot(Func<double, bool>? p)
    {
        if (p != null)
        {
            return p(0.5);
        }
        else
        {
            return false;
        }
    }

    internal static void Retally()
    {
        tallyNow = new Tally(2);
    }

    internal static Tally NextTally()
    {
        lock (moduleLock)
        {
            tallies = tallies + 1;
        }
        return new Tally(tallies * 10);
    }

    internal static string BoundLocal()
    {
        Tally t = new Tally(3);
        Counter g;
        Tally receiver = t;
        g = () => receiver.Get();
        t = new Tally(4);
        return string.Create(CultureInfo.InvariantCulture, $"{g()} {t.Get()}");
    }

    internal static int FactorialOf(int n)
    {
        if (n <= 1)
        {
            return 1;
        }
        else
        {
            return n * FactorialOf(n - 1);
        }
    }

    public static int HalfOf(int x)
    {
        return Core.DivSafe(x, 2);
    }

    internal static int UntypedLocal()
    {
        Func<int, int> thrice = (int x) => x * 3;
        int countDown(int n)
        {
            if (n <= 0)
            {
                return 0;
            }
            else
            {
                return countDown(n - 1) + 2;
            }
        }
        return thrice(2) + ApplyTo(thrice, 3) + countDown(2);
    }

    internal static int SolvedLocal()
    {
        IReadOnlyList<int> doubled = Listed.Map(Listed.CreateReadOnlyList<int>(1, 2, 3), (int n) => n * 2);
        return Listed.Get(doubled, 2);
    }

    internal static string SelfReferring()
    {
        int step = 2;
        bool evenly(int n)
        {
            return n == 0 || (n > 0 && evenly(n - step));
        }
        string sizes(int n2)
        {
            if (n2 <= 0)
            {
                return ".";
            }
            else
            {
                return n2.ToString(CultureInfo.InvariantCulture) + sizes(n2 - 1);
            }
        }
        int passed(int x)
        {
            if (x <= 1)
            {
                return x;
            }
            else
            {
                return ApplyTo(passed, x - 2);
            }
        }
        return (evenly(6) ? "true" : "false") + " " + (evenly(3) ? "true" : "false") + " " + sizes(3) + " " + passed(7).ToString(CultureInfo.InvariantCulture);
    }

    /// <param name="maybe"><c>bool Predicate&lt;int&gt;(int item)</c></param>
    /// <returns><c>bool IntCheck(int n)</c></returns>
    internal static IntCheck CheckOf(Func<int, bool>? maybe)
    {
        return maybe == null ? ((int n) => n > 5) : maybe;
    }

    internal static T Same<T>(T x)
    {
        return x;
    }

    internal static bool PickedHere(bool c)
    {
        IntCheck held = c ? ((int n) => n < 0) : ((int n2) => n2 > 0);
        return held(-1);
    }

    internal static int BumpedBy(int n)
    {
        lock (moduleLock)
        {
            voided = voided + n;
        }
        return n;
    }

    /// <param name="f"><c>int Flip&lt;int, string&gt;(string b)</c></param>
    internal static int Flipped(Func<string, int> f)
    {
        return f("abc");
    }

    /// <param name="t"><c>int Tagged&lt;T&gt;(int x)</c></param>
    internal static int Tagged<T>(Func<int, int> t)
    {
        return t(1);
    }

    /// <param name="n"><c>string Namer&lt;T&gt;(T x)</c></param>
    internal static string NameWith<T>(Func<T, string> n, T x)
        where T : class, INamed
    {
        return n(x) + "/" + ((INamed)x).Name;
    }

    internal static void Specialized()
    {
        IReadOnlyList<long> longs = Listed.CreateReadOnlyList<long>(1L, 2L, 3L);
        IReadOnlyList<double> halves = Listed.CreateReadOnlyList<double>(0.5, 1.5);
        IReadOnlyList<int> counts = Listed.CreateReadOnlyList<int>(3, 1, 2);
        IReadOnlyDictionary<string, double> byFloat = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, double>>(new KeyValuePair<string, double>("a", 1.5), new KeyValuePair<string, double>("b", 2.5)));
        IReadOnlyDictionary<string, long> byLong = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, long>>(new KeyValuePair<string, long>("a", 1L)));
        IReadOnlyDictionary<int, int> byInt = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<int, int>>(new KeyValuePair<int, int>(1, 2)));
        Func<double, double, double> addD = (double a, double x) => a + x;
        Func<int, int, int> addI = (int a2, int x2) => a2 + x2;
        Func<long, long, long> addL = (long a3, long x3) => a3 + x3;
        int downL(long a4, long b)
        {
            if (a4 < b)
            {
                return 1;
            }
            else if (a4 > b)
            {
                return -1;
            }
            else
            {
                return 0;
            }
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"accumulated {FormatFloat64(Listed.ReduceFrom(halves, 1.0, addD))} {Listed.ReduceFrom(counts, 0, addI)} {Listed.Reduce(longs, addL)} {FormatFloat64(addD(1.0, 2.0))} {addI(1, 2)} {addL(1L, 2L)} {Listed.Get(Listed.Sorted(longs, downL), 0)} {downL(1L, 2L)}"));
        string sunk = "";
        void sinkD(double x4)
        {
            sunk = sunk + " d" + FormatFloat64(x4);
        }
        void sinkI(int x5)
        {
            sunk = sunk + " i" + x5.ToString(CultureInfo.InvariantCulture);
        }
        void sinkL(long x6)
        {
            sunk = sunk + " l" + x6.ToString(CultureInfo.InvariantCulture);
        }
        void seeD(string k, double v)
        {
            sunk = sunk + " " + k + FormatFloat64(v);
        }
        void seeI(int k2, int v2)
        {
            sunk = string.Create(CultureInfo.InvariantCulture, $"{sunk} {k2}:{v2}");
        }
        void seeL(string k3, long v3)
        {
            sunk = sunk + " " + k3 + v3.ToString(CultureInfo.InvariantCulture);
        }
        {
            int length = halves.Count;
            int i = 0;
            while (i < length)
            {
                double item = Listed.Get(halves, i);
                i = i + 1;
                sinkD(item);
            }
        }
        {
            int length = counts.Count;
            int i = 0;
            while (i < length)
            {
                int item = Listed.Get(counts, i);
                i = i + 1;
                sinkI(item);
            }
        }
        {
            int length = longs.Count;
            int i = 0;
            while (i < length)
            {
                long item = Listed.Get(longs, i);
                i = i + 1;
                sinkL(item);
            }
        }
        Mapped.ForEach(byFloat, seeD);
        Mapped.ForEach(byInt, seeI);
        Mapped.ForEach(byLong, seeL);
        sinkD(9.5);
        sinkI(9);
        sinkL(9L);
        seeD("z", 0.5);
        seeI(7, 8);
        seeL("y", 4L);
        console.Log("consumed" + sunk);
        Func<double, double, double> mixD = (double k4, double v4) => k4 * v4;
        Func<int, int, int> mixI = (int k5, int v5) => k5 + v5;
        Func<long, long, long> mixL = (long k6, long v6) => k6 - v6;
        Func<string, double, double> toD = (string k7, double v7) => v7 * 2.0;
        Func<string, long, int> toI = (string k8, long v8) => 7;
        Func<string, long, long> toL = (string k9, long v9) => v9 + 1L;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"entries {FormatFloat64(mixD(2.0, 1.5))} {mixI(1, 2)} {mixL(5L, 2L)} {Listed.Get(Mapped.ToListWith(byInt, mixI), 0)} {FormatFloat64(Listed.Get(Mapped.ToListWith(byFloat, toD), 1))} {Listed.Get(Mapped.ToListWith(byLong, toI), 0)} {Listed.Get(Mapped.ToListWith(byLong, toL), 0)} {FormatFloat64(toD("k", 1.0))} {toI("k", 1L)} {toL("k", 1L)}"));
        Func<double, double> mDD = (double x7) => x7 * 2.0;
        int mDI(double x8)
        {
            if (Float64.Compare(x8, 1.0) > 0)
            {
                return 1;
            }
            else
            {
                return 0;
            }
        }
        Func<double, long> mDL = (double x9) => 2L;
        Func<int, double> mID = (int x10) => (double)x10 * 0.25;
        Func<int, int> mII = (int x11) => x11 * 10;
        Func<int, long> mIL = (int x12) => (long)x12;
        Func<long, double> mLD = (long x13) => 0.25;
        Func<long, int> mLI = (long x14) => 4;
        Func<long, long> mLL = (long x15) => x15 * 3L;
        Func<double, string> mDO = (double x16) => "d" + FormatFloat64(x16);
        Func<int, string> mIO = (int x17) => "i" + x17.ToString(CultureInfo.InvariantCulture);
        Func<long, string> mLO = (long x18) => "l" + x18.ToString(CultureInfo.InvariantCulture);
        Func<string, double> mOD = (string s) => 1.0;
        Func<string, int> mOI = (string s2) => 5;
        Func<string, long> mOL = (string s3) => 9L;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"mapped {FormatFloat64(Listed.Get(Listed.Map(halves, mDD), 1))} {Listed.Get(Listed.Map(halves, mDI), 1)} {Listed.Get(Listed.Map(halves, mDL), 0)} {FormatFloat64(Listed.Get(Listed.Map(counts, mID), 0))} {Listed.Get(Listed.Map(counts, mII), 1)} {Listed.Get(Listed.Map(counts, mIL), 2)} {FormatFloat64(Listed.Get(Listed.Map(longs, mLD), 0))} {Listed.Get(Listed.Map(longs, mLI), 0)} {Listed.Get(Listed.Map(longs, mLL), 2)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"mapped {Listed.Get(Listed.Map(halves, mDO), 0)} {Listed.Get(Listed.Map(counts, mIO), 0)} {Listed.Get(Listed.Map(longs, mLO), 0)} {FormatFloat64(Listed.Get(Listed.Map(Listed.CreateReadOnlyList<string>("s"), mOD), 0))} {Listed.Get(Listed.Map(Listed.CreateReadOnlyList<string>("s"), mOI), 0)} {Listed.Get(Listed.Map(Listed.CreateReadOnlyList<string>("s"), mOL), 0)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"mapped {FormatFloat64(mDD(1.0))} {mDI(0.5)} {mDL(0.5)} {FormatFloat64(mID(2))} {mII(2)} {mIL(2)} {FormatFloat64(mLD(1L))} {mLI(1L)} {mLL(2L)} {mDO(1.5)} {mIO(2)} {mLO(3L)} {FormatFloat64(mOD("s"))} {mOI("s")} {mOL("s")}"));
        Func<double, bool> pD = (double x19) => Float64.Compare(x19, 1.0) < 0;
        Func<int, bool> pI = (int x20) => x20 > 1;
        Func<long, bool> pL = (long n) => n > 1L;
        Func<bool> sB = () => true;
        Func<double> sD = () => 0.5;
        Func<int> sI = () => 3;
        Func<long> sL = () => 7L;
        Func<long, bool>? maybeL = pL;
        Func<long, bool>? noL = null;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"tested {Listed.Filter(halves, pD).Count} {Listed.Filter(counts, pI).Count} {Listed.Filter(longs, pL).Count} {(pD(0.5) ? "true" : "false")} {(pI(1) ? "true" : "false")} {(pL(2L) ? "true" : "false")} {(sB() ? "true" : "false")} {FormatFloat64(sD())} {sI()} {sL()} {Listed.Filter(longs, maybeL == null ? ((long n2) => true) : maybeL).Count} {Listed.Filter(longs, noL == null ? ((long n3) => true) : noL).Count}"));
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
        console.Log(string.Create(CultureInfo.InvariantCulture, $"triple {(ApplyTo(global::Functions.Scaler.Triple, 4))} {(Twice(global::Functions.Scaler.Triple)(2))}"));
        ns = Listed.CreateReadOnlyList<int>(5, 2, 8, 1, 4);
        IReadOnlyList<int> doubled = Listed.Map(ns, (int n) => n * 2);
        IReadOnlyList<int> big = Listed.Filter(doubled, (int n) => n > 4);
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
        IntOp even = Parity(10);
        Counter esc = Escaping(4);
        esc();
        Counter step = new Countdown(9).Stepper();
        step();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"escaped {even(4)} {even(3)} {esc()} {step()}"));
        Gate gate = new Gate();
        console.Log("gate " + (gate.Allows(0) ? "true" : "false") + " " + gate.Passed(4).ToString(CultureInfo.InvariantCulture));
        gate.Check = (int x) => x - 1;
        console.Log("gate " + (gate.Allows(1) ? "true" : "false") + " " + (gate.Allows(2) ? "true" : "false") + " " + gate.Passed(4).ToString(CultureInfo.InvariantCulture));
        int? none = gate.Allows(0) ? (int?)3 : null;
        console.Log((StringIsPalindrome("step on no pets") ? "true" : "false") + " " + (StringIsPalindrome("steps") ? "true" : "false"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{IntOrZero(none)} {ListFirstOr(Listed.CreateReadOnlyList<int>(4, 5), 0)} {ListFirstOr(Listed.CreateReadOnlyList<string>("x"), "-")}"));
        console.Log(StringPadded("ab", 2) + " " + StringPadded("ab", 1, "*"));
        console.Log(gate.Passed(4).ToString(CultureInfo.InvariantCulture) + " " + GatePassed(gate, "gate"));
        IReadOnlyList<string> tags = Listed.Map(ns, (int n) => "<" + n.ToString(CultureInfo.InvariantCulture) + ">");
        string digits = Listed.ReduceFrom(ns, "", (string s, int n) => s + n.ToString(CultureInfo.InvariantCulture));
        named = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, int>>(new KeyValuePair<string, int>("a", 1), new KeyValuePair<string, int>("b", 2)));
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
        PrimitiveRoles();
        Pred positive = (int x) => x > 0;
        IntOp doubler = (int x) => x * 2;
        consumed = 0;
        void fn28(int n)
        {
            lock (moduleLock)
            {
                consumed = consumed + n;
            }
        }
        Action<int> consume = fn28;
        IntOp? maybeDouble = positive(1) ? doubler : null;
        if (maybeDouble != null)
        {
            console.Log(string.Create(CultureInfo.InvariantCulture, $"module {(positive(2) ? "true" : "false")} {doubler(3)} {maybeDouble(4)} {maybeDouble(5)}"));
        }
        consume(1);
        consume(2);
        Func<int, string> shownAs = (int n) => "n" + n.ToString(CultureInfo.InvariantCulture);
        Func<int, int> plusOne = AddOne;
        Comparison<int> cmp = (int a, int b) => a - b;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"applied {(positive(-1) ? "true" : "false")} {doubler(6)} {consumed} {shownAs(7)} {Applied(plusOne, 8)} {plusOne(9)} {cmp(1, 2)} {(TinyOrNot((double x) => Float64.Compare(x, 1.0) < 0) ? "true" : "false")}"));
        tallyNow = new Tally(1);
        Counter boundEarly;
        Tally receiver = tallyNow;
        boundEarly = () => receiver.Get();
        tallies = 0;
        Counter fromNext;
        Tally receiver2 = NextTally();
        fromNext = () => receiver2.Get();
        Retally();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"bound {boundEarly()} {tallyNow.Get()} {BoundLocal()} {tallies} {fromNext()} {fromNext()} {tallies}"));
        int earlyFactorial = FactorialOf(5);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"declared {earlyFactorial} {HalfOf(9)} {ApplyTo(HalfOf, 7)} {Twice(FactorialOf)(3)} {UntypedLocal()}"));
        IReadOnlyList<string> solvedShown = Listed.Map(Listed.CreateReadOnlyList<int>(1, 22), (int n) => n.ToString(CultureInfo.InvariantCulture));
        IReadOnlyList<string> marked = Listed.Map(Listed.CreateReadOnlyList<int>(3, 4), (int x) => x.ToString(CultureInfo.InvariantCulture) + "!");
        console.Log("solved " + Listed.Get(solvedShown, 1) + " " + SolvedLocal().ToString(CultureInfo.InvariantCulture) + " " + Listed.Get(marked, 0));
        selfCalled = (int n) => n <= 0 || !selfCalled!(n - 1);
        oddAtTop = (int n) => n != 0 && evenAtTop!(n - 1);
        evenAtTop = (int n) => n == 0 || oddAtTop(n - 1);
        console.Log("itself " + (selfCalled(4) ? "true" : "false") + " " + (selfCalled(3) ? "true" : "false") + " " + (evenAtTop(4) ? "true" : "false") + " " + (oddAtTop(3) ? "true" : "false") + " " + SelfReferring());
        IntCheck picked = CheckOf(null)(6) ? ((int n) => n < 0) : ((int n) => n > 0);
        IntOp sameLiteral = Same((int x) => x + 2);
        IntOp sameRef = Same((IntOp)AddOne);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"branches {(CheckOf(null)(6) ? "true" : "false")} {(CheckOf(selfCalled)(3) ? "true" : "false")} {(picked(-1) ? "true" : "false")} {sameLiteral(1)} {sameRef(1)} {(PickedHere(false) ? "true" : "false")}"));
        Climber climber = new Climber(3);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"this {climber.Evens()} {climber.Odds(1)} {climber.Ping(3)}"));
        voided = 0;
        void fn42(int n)
        {
            lock (moduleLock)
            {
                voided = voided + n;
            }
        }
        Action<int> pureLast = fn42;
        void fn43(string s)
        {
        }
        Action<string> compared = fn43;
        void fn44(string k, int v)
        {
        }
        Action<string, int> emptyKey = fn44;
        Action<int> calledLast = (int n) => BumpedBy(n);
        void fn46(int n)
        {
            if (n > 0)
            {
                BumpedBy(n);
            }
        }
        Action<int> shortCut = fn46;
        void fn47(int n)
        {
            if (n > 0)
            {
                BumpedBy(n);
            }
        }
        Action<int> branchedLast = fn47;
        pureLast(1);
        compared("x");
        emptyKey("", 1);
        calledLast(10);
        shortCut(-1);
        shortCut(100);
        branchedLast(1000);
        {
            IReadOnlyList<int> list = Listed.CreateReadOnlyList<int>(1, 2);
            int length2 = list.Count;
            int i3 = 0;
            while (i3 < length2)
            {
                int n2 = Listed.Get(list, i3);
                i3 = i3 + 1;
            }
        }
        {
            IReadOnlyList<int> list2 = Listed.CreateReadOnlyList<int>(20000, 0);
            int length3 = list2.Count;
            int i4 = 0;
            while (i4 < length3)
            {
                int n3 = Listed.Get(list2, i4);
                i4 = i4 + 1;
                BumpedBy(n3);
            }
        }
        console.Log("voided " + voided.ToString(CultureInfo.InvariantCulture));
        object anyPositive = positive;
        IReadOnlyList<object> mixed = Listed.CreateReadOnlyList<object>(positive, 1, "two", doubler);
        IReadOnlyDictionary<string, object> anyMap = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, object>>(new KeyValuePair<string, object>("p", anyPositive)));
        object? maybeAny = maybeDouble;
        int? maybeInt = positive(2) ? (int?)3 : null;
        object? maybeAnyInt = maybeInt;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"any {mixed.Count} {anyMap.Count} {(maybeAny != null ? "true" : "false")} {(maybeAnyInt != null ? "true" : "false")}"));
        int fn48(string s)
        {
            if (s == "abc")
            {
                return 3;
            }
            else
            {
                return 0;
            }
        }
        Func<string, int> flip = fn48;
        Func<int, int> tag = (int x) => x + 1;
        Func<Dog, string> namer = (Dog d) => "<" + d.Name + ">";
        Func<int, string> shownInt = (int i) => i.ToString(CultureInfo.InvariantCulture);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"shapes {Flipped(flip)} {Tagged<bool>(tag)} {Tagged<string>((int x) => x * 5)} {new TagBox().Run<bool>(tag)} {NameWith(namer, new Dog("rex"))} {shownInt(5)}"));
        Specialized();
    }
}
