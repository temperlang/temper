using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncTurns;

public static class AsyncTurnsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly Counter c;
    internal static readonly TaskCompletionSource<int> gateA;
    internal static readonly TaskCompletionSource<int> gateB;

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
                if (caseIndexLocal == 0)
                {
                    global::TemperLang.Core.Async.CompletePromise(pb, n * 2);
                    return Core.Done<Tuple<object?>>();
                }
                else
                {
                    return Core.Done<Tuple<object?>>();
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        return pb.Task;
    }

    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    public static IEnumerable<Tuple<object?>> Ticks(int n, Action<int> each)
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
                    if (caseIndexLocal == 0)
                    {
                        i = 0;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        if (i < n)
                        {
                            caseIndex = 2;
                        }
                        else
                        {
                            caseIndex = -1;
                        }
                    }
                    else if (caseIndexLocal == 2)
                    {
                        each(i);
                        caseIndex = 3;
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 3)
                    {
                        i = i + 1;
                        caseIndex = 1;
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<Tuple<object?>>>)fn);
    }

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
                    if (caseIndexLocal == 0)
                    {
                        a = 0;
                        b = 1;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        caseIndex = 2;
                        return new ValueResult<int>(a);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        next = a + b;
                        a = b;
                        b = next;
                        caseIndex = 1;
                    }
                    else
                    {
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
                    if (caseIndexLocal == 0)
                    {
                        n = first;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        caseIndex = 2;
                        return new ValueResult<int>(n);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        if (n == 1)
                        {
                            {
                                caseIndex = -1;
                                continue;
                            }
                        }
                        if (Core.Mod(n, 2) == 0)
                        {
                            n = Core.Div(n, 2);
                        }
                        else
                        {
                            n = 3 * n + 1;
                        }
                        caseIndex = 1;
                    }
                    else
                    {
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
        if (Core.Mod(n, 2) != 0)
        {
            throw new Odd(n);
        }
        return Core.Div(n, 2);
    }

    static AsyncTurnsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AsyncTurns");
        IEnumerable<Tuple<object?>> t = Ticks(2, (int i) => console.Log("tick " + i.ToString(CultureInfo.InvariantCulture)));
        Core.GeneratorNext(t);
        Core.GeneratorNext(t);
        Core.GeneratorNext(t);
        console.Log("fibonacci " + Shown(Take(Fibonacci(), 10)));
        console.Log("collatz " + Shown(Take(Collatz(6), 100)));
        IEnumerable<int> fib = Fibonacci();
        Take(fib, 5);
        console.Log("then " + Shown(Take(fib, 3)));
        c = new Counter();
        gateA = new TaskCompletionSource<int>();
        gateB = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn2()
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
                    if (caseIndexLocal == 0)
                    {
                        c.Bump("A", 10000);
                        caseIndex = 3;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        k = -1;
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 2)
                    {
                        c.Bump("A" + k.ToString(CultureInfo.InvariantCulture), 10000);
                        return Core.Done<Tuple<object?>>();
                    }
                    else if (caseIndexLocal == 3)
                    {
                        awaited = gateA.Task;
                        caseIndex = 4;
                        global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 4)
                    {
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
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
        IEnumerable<Tuple<object?>> fn3()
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
                    if (caseIndexLocal == 0)
                    {
                        c.Bump("B", 10000);
                        caseIndex = 3;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        k = -1;
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 2)
                    {
                        c.Bump("B" + k.ToString(CultureInfo.InvariantCulture), 10000);
                        return Core.Done<Tuple<object?>>();
                    }
                    else if (caseIndexLocal == 3)
                    {
                        awaited = gateB.Task;
                        caseIndex = 4;
                        global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 4)
                    {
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
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn3);
        IEnumerable<Tuple<object?>> fn4()
        {
            int caseIndex = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                int caseIndexLocal = caseIndex;
                caseIndex = -1;
                if (caseIndexLocal == 0)
                {
                    console.Log("opener: calling complete");
                    global::TemperLang.Core.Async.CompletePromise(gateA, 1);
                    global::TemperLang.Core.Async.CompletePromise(gateB, 2);
                    console.Log("opener: complete returned");
                    return Core.Done<Tuple<object?>>();
                }
                else
                {
                    return Core.Done<Tuple<object?>>();
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn4);
    }
}
