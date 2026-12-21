using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using Filtering = System.Func<System.Collections.Generic.IReadOnlyList<int>, System.Func<int, bool>, System.Collections.Generic.IReadOnlyList<int>>;
using Risky = System.Func<int, int>;
using Tick = System.Action<int>;

namespace AsyncTurns;

public static class AsyncTurnsGlobal
{
    internal static readonly ILoggingConsole console;
    public static readonly Wide WideSum;
    internal static int total;
    internal static readonly Counter c;
    internal static readonly TaskCompletionSource<int> gateA;
    internal static readonly TaskCompletionSource<int> gateB;
    private static readonly object moduleLock = new();

    public static Task<int> Later(int n)
    {
        TaskCompletionSource<int> pb = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                int caseIndexLocal = caseIndex;
                caseIndex = -1;
                switch (caseIndexLocal)
                {
                    case 0:
                        global::TemperLang.Core.Async.CompletePromise(pb, n * 2);
                        return Core.Done<Tuple<object?>>();
                    default:
                        return Core.Done<Tuple<object?>>();
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        return pb.Task;
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Supplier&lt;IEnumerable&lt;T&gt;&gt;()</c></param>
    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    /// <param name="each"><c>void Tick(int i)</c></param>
    public static IEnumerable<Tuple<object?>> Ticks(int n, Tick each)
    {
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            int i = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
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
                            if (i < n)
                            {
                                caseIndex = 2;
                            }
                            else
                            {
                                caseIndex = -1;
                            }
                            break;
                        case 2:
                            each(i);
                            caseIndex = 3;
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 3:
                            i = i + 1;
                            caseIndex = 1;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    /// <param name="test"><c>bool Predicate&lt;int&gt;(int item)</c></param>
    public static IReadOnlyList<int> Passing(IReadOnlyList<int> items, Func<int, bool> test)
    {
        return Listed.Filter(items, test);
    }

    /// <param name="test"><c>bool Predicate&lt;int&gt;(int item)</c></param>
    public static IReadOnlyList<int> KeptOr(IReadOnlyList<int> items, Func<int, bool>? test)
    {
        if (test != null)
        {
            return Listed.Filter(items, test);
        }
        else
        {
            return items;
        }
    }

    /// <param name="order"><c>int Comparator&lt;int&gt;(int left, int right)</c></param>
    public static IReadOnlyList<int> OrderedBy(IReadOnlyList<int> items, Comparison<int> order)
    {
        return Listed.Sorted(items, order);
    }

    /// <param name="f"><c>TOut Mapper&lt;TIn, TOut&gt;(TIn item)</c></param>
    public static IReadOnlyList<TOut> MappedAll<TIn, TOut>(IReadOnlyList<TIn> items, Func<TIn, TOut> f)
    {
        return Listed.Map(items, f);
    }

    /// <returns><c>bool Predicate&lt;int&gt;(int item)</c></returns>
    public static Func<int, bool> Above(int n)
    {
        return (int i) => i > n;
    }

    /// <param name="f"><c>int Risky(int n)</c></param>
    public static int Guarded(Risky f, int n)
    {
        try
        {
            return f(n);
        }
        catch (Odd)
        {
            return -1;
        }
    }

    /// <param name="f"><c>int Wide(int a1, int a2, int a3, int a4, int a5, int a6, int a7, int a8, int a9, int a10, int a11, int a12, int a13, int a14, int a15, int a16, int a17)</c></param>
    public static int WideApplied(Wide f)
    {
        return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17);
    }

    /// <param name="f"><c>void Consumer&lt;int&gt;(int item)</c></param>
    public static void EachOf(IReadOnlyList<int> items, Action<int> f)
    {
        {
            int length = items.Count;
            int i = 0;
            while (i < length)
            {
                int item = Listed.Get(items, i);
                i = i + 1;
                f(item);
            }
        }
    }

    /// <param name="f"><c>IReadOnlyList&lt;int&gt; Filtering(IReadOnlyList&lt;int&gt; items, Func&lt;int, bool&gt; test)</c></param>
    /// <param name="test"><c>bool Predicate&lt;int&gt;(int item)</c></param>
    internal static IReadOnlyList<int> FilteredBy(Filtering f, Func<int, bool> test)
    {
        return f(Listed.CreateReadOnlyList<int>(1, 2, 3), test);
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Mapper&lt;int, IEnumerable&lt;T&gt;&gt;(int item)</c></param>
    internal static IEnumerable<T> StartedAt<T>(int start, Func<int, IEnumerable<T>> make)
    {
        return make(start);
    }

    public static IEnumerable<int> Fibonacci()
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int a = 0;
            int b = 0;
            int next = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            a = 0;
                            b = 1;
                            caseIndex = 1;
                            break;
                        case 1:
                            caseIndex = 2;
                            return new ValueResult<int>(a);
                        case 2:
                            next = a + b;
                            a = b;
                            b = next;
                            caseIndex = 1;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    public static IEnumerable<int> Collatz(int start)
    {
        IEnumerable<int> fn(int first)
        {
            int caseIndex = 0;
            int n = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            n = first;
                            caseIndex = 1;
                            break;
                        case 1:
                            caseIndex = 2;
                            return new ValueResult<int>(n);
                        case 2:
                            if (n == 1)
                            {
                                {
                                    caseIndex = -1;
                                    continue;
                                }
                            }
                            if (Core.ModSafe(n, 2) == 0)
                            {
                                n = Core.DivSafe(n, 2);
                            }
                            else
                            {
                                n = 3 * n + 1;
                            }
                            caseIndex = 1;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return StartedAt(start, (Func<int, IEnumerable<int>>)fn);
    }

    internal static IReadOnlyList<int> Take(IEnumerable<int> g, int n)
    {
        IList<int> taken = new List<int>();
        while (taken.Count < n)
        {
            IGeneratorResult<int> r = Core.GeneratorNext(g);
            if (r is ValueResult<int>)
            {
                taken.Add(((ValueResult<int>)r).Value);
            }
            else
            {
                break;
            }
        }
        return Listed.ToReadOnlyList(taken);
    }

    internal static string Shown(IReadOnlyList<int> ints)
    {
        return Listed.Join(ints, " ", (int i) => i.ToString(CultureInfo.InvariantCulture));
    }

    /// <exception cref="Odd">Where it fails with Odd.</exception>
    public static int Halve(int n)
    {
        if (Core.ModSafe(n, 2) != 0)
        {
            throw new Odd(n);
        }
        return Core.DivSafe(n, 2);
    }

    static AsyncTurnsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AsyncTurns");
        IEnumerable<Tuple<object?>> t = Ticks(2, (int i) => console.Log("tick " + i.ToString(CultureInfo.InvariantCulture)));
        Core.GeneratorNext(t);
        Core.GeneratorNext(t);
        Core.GeneratorNext(t);
        IReadOnlyList<int> passed = Passing(Listed.CreateReadOnlyList<int>(1, 2, 3), (int i) => i != 2);
        console.Log("passing " + passed.Count.ToString(CultureInfo.InvariantCulture));
        WideSum = (int a1, int a2, int a3, int a4, int a5, int a6, int a7, int a8, int a9, int a10, int a11, int a12, int a13, int a14, int a15, int a16, int a17) => a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9 + a10 + a11 + a12 + a13 + a14 + a15 + a16 + a17;
        int fn4(int n)
        {
            if (n > 0)
            {
                return n * 2;
            }
            else
            {
                throw new Odd(n);
            }
        }
        Risky risky = fn4;
        IReadOnlyList<int> down = OrderedBy(Listed.CreateReadOnlyList<int>(2, 3, 1), (int a, int b) => b - a);
        IReadOnlyList<string> tagged = MappedAll(Listed.CreateReadOnlyList<int>(1, 2), (int i) => "#" + i.ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"shapes {KeptOr(Listed.CreateReadOnlyList<int>(1, 2, 3), null).Count} {KeptOr(Listed.CreateReadOnlyList<int>(1, 2, 3), Above(1)).Count} {Listed.Get(down, 0)} {Listed.Get(tagged, 1)} {Guarded(risky, 0)} {Guarded(risky, 4)} {WideApplied(WideSum)}"));
        Func<int, bool> big = Above(1);
        total = 0;
        void fn7(int i)
        {
            lock (moduleLock)
            {
                total = total + i;
            }
        }
        EachOf(FilteredBy(Passing, big), fn7);
        Scaled scaled = new Scaled(3, (int n) => n + 1);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"plain {scaled.Applied((int n) => n * 2)} {total}"));
        console.Log("fibonacci " + Shown(Take(Fibonacci(), 10)));
        console.Log("collatz " + Shown(Take(Collatz(6), 100)));
        IEnumerable<int> fib = Fibonacci();
        Take(fib, 5);
        console.Log("then " + Shown(Take(fib, 3)));
        c = new Counter();
        gateA = new TaskCompletionSource<int>();
        gateB = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn10()
        {
            int caseIndex = 0;
            int k = 0;
            Task<int>? awaited = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            c.Bump("A", 10000);
                            caseIndex = 3;
                            break;
                        case 1:
                            k = -1;
                            caseIndex = 2;
                            break;
                        case 2:
                            c.Bump("A" + k.ToString(CultureInfo.InvariantCulture), 10000);
                            return Core.Done<Tuple<object?>>();
                        case 3:
                            awaited = gateA.Task;
                            caseIndex = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            try
                            {
                                k = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn10);
        IEnumerable<Tuple<object?>> fn11()
        {
            int caseIndex = 0;
            int k = 0;
            Task<int>? awaited = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            c.Bump("B", 10000);
                            caseIndex = 3;
                            break;
                        case 1:
                            k = -1;
                            caseIndex = 2;
                            break;
                        case 2:
                            c.Bump("B" + k.ToString(CultureInfo.InvariantCulture), 10000);
                            return Core.Done<Tuple<object?>>();
                        case 3:
                            awaited = gateB.Task;
                            caseIndex = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            try
                            {
                                k = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn11);
        IEnumerable<Tuple<object?>> fn12()
        {
            int caseIndex = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                int caseIndexLocal = caseIndex;
                caseIndex = -1;
                switch (caseIndexLocal)
                {
                    case 0:
                        console.Log("opener: calling complete");
                        global::TemperLang.Core.Async.CompletePromise(gateA, 1);
                        global::TemperLang.Core.Async.CompletePromise(gateB, 2);
                        console.Log("opener: complete returned");
                        return Core.Done<Tuple<object?>>();
                    default:
                        return Core.Done<Tuple<object?>>();
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn12);
    }
}
