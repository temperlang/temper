using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncTurns;

using Risky = Func<int, int>;
using Tick = Action<int>;

public static class AsyncTurnsGlobal
{
    internal static readonly ILoggingConsole console;
    public static readonly Wide WideSum;
    internal static readonly Counter c;
    internal static readonly TaskCompletionSource<int> gateA;
    internal static readonly TaskCompletionSource<int> gateB;
    internal static readonly TaskCompletionSource<Optional<string>> maybeWord;

    public static Task<int> Later(int n)
    {
        TaskCompletionSource<int> pb = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            global::TemperLang.Core.Async.CompletePromise(pb, n * 2);
            yield break;
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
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
        IEnumerable<Tuple<object?>> fnSteps2()
        {
            {
                int i = 0;
                while (i < n)
                {
                    each(i);
                    yield return default!;
                    i = i + 1;
                }
            }
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps2);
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
        catch
        {
            return -1;
        }
    }

    /// <param name="f"><c>int Wide(int a1, int a2, int a3, int a4, int a5, int a6, int a7, int a8, int a9, int a10, int a11, int a12, int a13, int a14, int a15, int a16, int a17)</c></param>
    public static int WideApplied(Wide f)
    {
        return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17);
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Mapper&lt;int, IEnumerable&lt;T&gt;&gt;(int item)</c></param>
    internal static IEnumerable<T> StartedAt<T>(int start, Func<int, IEnumerable<T>> make)
    {
        return make(start);
    }

    public static IEnumerable<int> Fibonacci()
    {
        IEnumerable<int> fnSteps3()
        {
            int a = 0;
            int b = 1;
            while (true)
            {
                yield return a;
                int next = a + b;
                a = b;
                b = next;
            }
        }
        IGenerator<int> fn()
        {
            return Core.AdaptGenerator<int>(fnSteps3);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    public static IEnumerable<int> Collatz(int start)
    {
        IEnumerable<int> fnSteps4(int first)
        {
            int n = first;
            while (true)
            {
                yield return n;
                if (n == 1)
                {
                    break;
                }
                if (Core.ModSafe(n, 2) == 0)
                {
                    n = Core.DivSafe(n, 2);
                }
                else
                {
                    n = 3 * n + 1;
                }
            }
        }
        IGenerator<int> fn(int first)
        {
            return Core.AdaptGenerator<int>(() => fnSteps4(first));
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
                return Core.Bubble<int>();
            }
        }
        Risky risky = fn4;
        IReadOnlyList<int> down = OrderedBy(Listed.CreateReadOnlyList<int>(2, 3, 1), (int a, int b) => b - a);
        IReadOnlyList<string> tagged = MappedAll(Listed.CreateReadOnlyList<int>(1, 2), (int i) => "#" + i.ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"shapes {KeptOr(Listed.CreateReadOnlyList<int>(1, 2, 3), null).Count} {KeptOr(Listed.CreateReadOnlyList<int>(1, 2, 3), Above(1)).Count} {Listed.Get(down, 0)} {Listed.Get(tagged, 1)} {Guarded(risky, 0)} {Guarded(risky, 4)} {WideApplied(WideSum)}"));
        console.Log("fibonacci " + Shown(Take(Fibonacci(), 10)));
        console.Log("collatz " + Shown(Take(Collatz(6), 100)));
        IEnumerable<int> fib = Fibonacci();
        Take(fib, 5);
        console.Log("then " + Shown(Take(fib, 3)));
        c = new Counter();
        gateA = new TaskCompletionSource<int>();
        gateB = new TaskCompletionSource<int>();
        maybeWord = new TaskCompletionSource<Optional<string>>();
        IEnumerable<Tuple<object?>> fn7Steps1()
        {
            c.Bump("A", 10000);
            int k;
            {
                Task<int> promise1;
                try
                {
                    promise1 = gateA.Task;
                }
                catch
                {
                    goto CATCH1;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                try
                {
                    k = promise1.Result;
                }
                catch
                {
                    goto CATCH1;
                }
                goto OK1;
                CATCH1: ;
                {
                    k = -1;
                }
                OK1: ;
            }
            c.Bump("A" + k.ToString(CultureInfo.InvariantCulture), 10000);
        }
        IGenerator<Tuple<object?>> fn7()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn7Steps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn7);
        IEnumerable<Tuple<object?>> fn8Steps1()
        {
            c.Bump("B", 10000);
            int k;
            {
                Task<int> promise2;
                try
                {
                    promise2 = gateB.Task;
                }
                catch
                {
                    goto CATCH2;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                try
                {
                    k = promise2.Result;
                }
                catch
                {
                    goto CATCH2;
                }
                goto OK2;
                CATCH2: ;
                {
                    k = -1;
                }
                OK2: ;
            }
            c.Bump("B" + k.ToString(CultureInfo.InvariantCulture), 10000);
            global::TemperLang.Core.Async.CompletePromise(maybeWord, Optional<string>.None);
        }
        IGenerator<Tuple<object?>> fn8()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn8Steps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn8);
        IEnumerable<Tuple<object?>> fn9Steps1()
        {
            console.Log("opener: calling complete");
            global::TemperLang.Core.Async.CompletePromise(gateA, 1);
            global::TemperLang.Core.Async.CompletePromise(gateB, 2);
            console.Log("opener: complete returned");
            yield break;
        }
        IGenerator<Tuple<object?>> fn9()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn9Steps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn9);
        IEnumerable<Tuple<object?>> fn10Steps1()
        {
            string? got;
            {
                Task<Optional<string>> promise3;
                try
                {
                    promise3 = maybeWord.Task;
                }
                catch
                {
                    goto CATCH3;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
                try
                {
                    got = Optional.OrNull<string>(promise3.Result);
                }
                catch
                {
                    goto CATCH3;
                }
                goto OK3;
                CATCH3: ;
                {
                    got = "failed";
                }
                OK3: ;
            }
            console.Log("awaited " + (got == null ? "null" : got));
        }
        IGenerator<Tuple<object?>> fn10()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn10Steps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn10);
    }
}
