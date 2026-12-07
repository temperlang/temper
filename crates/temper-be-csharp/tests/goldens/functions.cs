using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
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
    public static readonly Wide WideSum;
    internal static readonly Func<int, bool> selfCalled;
    internal static readonly Func<int, bool> oddAtTop;
    internal static readonly Func<int, bool> evenAtTop;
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

    /// <param name="f"><c>int IntOp(int x)</c></param>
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
        return Listed.ToReadOnlyList(Enumerable.Where(xs, keep));
    }

    /// <param name="order"><c>int Comparator&lt;int&gt;(int left, int right)</c></param>
    internal static IReadOnlyList<int> Ordered(IReadOnlyList<int> xs, Comparison<int> order)
    {
        return Listed.Sorted(xs, order);
    }

    /// <param name="add"><c>int Accumulator&lt;int, int&gt;(int accumulated, int item)</c></param>
    internal static int Summed(IReadOnlyList<int> xs, Func<int, int, int> add)
    {
        return Enumerable.Aggregate(xs, 0, add);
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
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>int Mapper&lt;string, int&gt;(string item)</c></param>
    internal static IReadOnlyList<int> SizeAll(IReadOnlyList<string> xs, Func<string, int> f)
    {
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>string Mapper&lt;int, string&gt;(int item)</c></param>
    internal static IReadOnlyList<string> NameAll(IReadOnlyList<int> xs, Func<int, string> f)
    {
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>double Mapper&lt;int, double&gt;(int item)</c></param>
    internal static IReadOnlyList<double> HalveAll(IReadOnlyList<int> xs, Func<int, double> f)
    {
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    internal static T MapTwice<T>(Func<T, T> f, T x)
    {
        return f(f(x));
    }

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
        console.Log(string.Create(CultureInfo.InvariantCulture, $"primitive {Listed.ToReadOnlyList(Enumerable.Where(floats, tiny)).Count} {three()} {FormatFloat64(half())} {(yes() ? "true" : "false")} {tally} {FormatFloat64(Enumerable.Aggregate(floats, 1.0, times))} {Listed.Get(Mapped.ToListWith(named, keyed), 1)} {notes}"));
        IReadOnlyList<Func<double, double>> scalers = Listed.CreateReadOnlyList<Func<double, double>>(doubleIt, Scaler(3.0));
        Func<double, bool>? maybeTiny = tiny;
        Func<double, bool> tinyAgain = OrNever(maybeTiny);
        IReadOnlyList<double> kept = Listed.ToReadOnlyList(Enumerable.Where(floats, maybeTiny == null ? ((double x3) => true) : maybeTiny));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"held {FormatFloat64(Listed.Get(scalers, 1)(2.0))} {FormatFloat64(Listed.Get(ScaleAll(floats, Listed.Get(scalers, 0)), 1))} {BumpWith(1)} {BumpWith(2, incr)} {(tinyAgain(0.5) ? "true" : "false")} {Listed.ToReadOnlyList(Enumerable.Where(floats, tinyAgain)).Count} {(OrNever(null)(0.5) ? "true" : "false")} {kept.Count}"));
        IReadOnlyList<Func<double, bool>> checks = Listed.CreateReadOnlyList<Func<double, bool>>(maybeTiny == null ? ((double x4) => true) : maybeTiny, tiny);
        IReadOnlyList<Func<int, int>> bumps = Listed.CreateReadOnlyList<Func<int, int>>((int x5) => x5 + 1);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"listed {(Listed.Get(checks, 0)(0.5) ? "true" : "false")} {Listed.ToReadOnlyList(Enumerable.Where(floats, Listed.Get(checks, 1))).Count} {Listed.Get(bumps, 0)(2)}"));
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
        IReadOnlyList<int> doubled = Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<int>(1, 2, 3), (int n) => n * 2));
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
        IReadOnlyList<string> solvedShown = Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<int>(1, 22), (int n) => n.ToString(CultureInfo.InvariantCulture)));
        IReadOnlyList<string> marked = Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<int>(3, 4), (int x) => x.ToString(CultureInfo.InvariantCulture) + "!"));
        WideSum = (int a1, int a2, int a3, int a4, int a5, int a6, int a7, int a8, int a9, int a10, int a11, int a12, int a13, int a14, int a15, int a16, int a17) => a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9 + a10 + a11 + a12 + a13 + a14 + a15 + a16 + a17;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"solved {Listed.Get(solvedShown, 1)} {SolvedLocal()} {Listed.Get(marked, 0)} {WideSum(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17)}"));
        selfCalled = (int n) => n <= 0 || !selfCalled!(n - 1);
        oddAtTop = (int n) => n != 0 && evenAtTop!(n - 1);
        evenAtTop = (int n) => n == 0 || oddAtTop(n - 1);
        console.Log("itself " + (selfCalled(4) ? "true" : "false") + " " + (selfCalled(3) ? "true" : "false") + " " + (evenAtTop(4) ? "true" : "false") + " " + (oddAtTop(3) ? "true" : "false") + " " + SelfReferring());
        IntCheck picked = CheckOf(null)(6) ? ((int n) => n < 0) : ((int n) => n > 0);
        IntOp sameLiteral = Same((int x) => x + 2);
        IntOp sameRef = Same((IntOp)AddOne);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"branches {(CheckOf(null)(6) ? "true" : "false")} {(CheckOf(selfCalled)(3) ? "true" : "false")} {(picked(-1) ? "true" : "false")} {sameLiteral(1)} {sameRef(1)} {(PickedHere(false) ? "true" : "false")}"));
    }
}
