using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using Step = System.Action;

namespace AsyncJumps;

public static class AsyncJumpsGlobal
{
    internal static readonly ILoggingConsole console;

    internal static Task<int> Soon(int n)
    {
        TaskCompletionSource<int> pb = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            if (n < 0)
            {
                global::TemperLang.Core.Async.BreakPromise(pb);
            }
            else
            {
                global::TemperLang.Core.Async.CompletePromise(pb, n * 2);
            }
            yield break;
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        return pb.Task;
    }

    internal static void Returning(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps2()
        {
            int got;
            int? held = null;
            {
                Task<int> promise1;
                try
                {
                    promise1 = Soon(n);
                }
                catch
                {
                    goto CATCH1;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                try
                {
                    held = promise1.Result;
                }
                catch
                {
                    goto CATCH1;
                }
                goto OK1;
                CATCH1: ;
                {
                }
                OK1: ;
            }
            if (held == null)
            {
                console.Log("returning " + n.ToString(CultureInfo.InvariantCulture) + ": broken");
                yield break;
            }
            else
            {
                got = held.Value;
            }
            console.Log(string.Create(CultureInfo.InvariantCulture, $"returning {n}: got {got}"));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps2);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    internal static void Branching(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps3()
        {
            int first;
            {
                Task<int> promise2;
                try
                {
                    promise2 = Soon(1);
                }
                catch
                {
                    goto CATCH2;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                try
                {
                    first = promise2.Result;
                }
                catch
                {
                    goto CATCH2;
                }
                goto OK2;
                CATCH2: ;
                {
                    first = -1;
                }
                OK2: ;
            }
            string size;
            if (n > first)
            {
                console.Log("branching " + n.ToString(CultureInfo.InvariantCulture) + ": big");
                yield break;
            }
            else
            {
                size = "small";
            }
            console.Log("branching " + n.ToString(CultureInfo.InvariantCulture) + ": " + size);
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps3);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    internal static void Bubbling(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps4()
        {
            {
                int got;
                {
                    Task<int> promise3;
                    try
                    {
                        try
                        {
                            promise3 = Soon(n);
                        }
                        catch
                        {
                            goto CATCH3;
                        }
                    }
                    catch
                    {
                        goto CATCH4;
                    }
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
                    try
                    {
                        try
                        {
                            got = promise3.Result;
                        }
                        catch
                        {
                            goto CATCH3;
                        }
                        goto OK3;
                    }
                    catch
                    {
                        goto CATCH4;
                    }
                    CATCH3: ;
                    try
                    {
                        {
                            console.Log("bubbling " + n.ToString(CultureInfo.InvariantCulture) + ": broken");
                            got = Core.Bubble<int>();
                        }
                    }
                    catch
                    {
                        goto CATCH4;
                    }
                    OK3: ;
                }
                try
                {
                    console.Log(string.Create(CultureInfo.InvariantCulture, $"bubbling {n}: got {got}"));
                }
                catch
                {
                    goto CATCH4;
                }
                goto OK4;
                CATCH4: ;
                {
                    console.Log("bubbling " + n.ToString(CultureInfo.InvariantCulture) + ": caught");
                }
                OK4: ;
            }
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps4);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    internal static string Shown(int? n)
    {
        if (n == null)
        {
            return "none";
        }
        else
        {
            return n.Value.ToString(CultureInfo.InvariantCulture);
        }
    }

    internal static void Panicking(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps5()
        {
            int t1;
            {
                Task<int> promise4;
                try
                {
                    promise4 = Soon(n);
                }
                catch
                {
                    goto CATCH5;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise4);
                try
                {
                    t1 = promise4.Result;
                }
                catch
                {
                    goto CATCH5;
                }
                goto OK5;
                CATCH5: ;
                {
                    console.Log("unreached");
                    Environment.FailFast("panic");
                    throw new InvalidOperationException();
                }
                OK5: ;
            }
            int? got = t1;
            console.Log("panicking " + n.ToString(CultureInfo.InvariantCulture) + ": got " + Shown(got));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps5);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    internal static void Summing(int last)
    {
        IEnumerable<Tuple<object?>> fnSteps6()
        {
            int sum = 0;
            {
                int i;
                try
                {
                    i = 3;
                }
                catch
                {
                    goto CATCH6;
                }
                while (true)
                {
                    Task<int> promise5;
                    int got;
                    try
                    {
                        if (!(i >= last))
                        {
                            break;
                        }
                        promise5 = Soon(i);
                    }
                    catch
                    {
                        goto CATCH6;
                    }
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise5);
                    try
                    {
                        got = promise5.Result;
                        sum = sum + got;
                        i = i - 1;
                    }
                    catch
                    {
                        goto CATCH6;
                    }
                }
                try
                {
                    if (!(sum > 11))
                    {
                        goto ELSE1;
                    }
                }
                catch
                {
                    goto CATCH6;
                }
                {
                    Task<int> promise6;
                    int got;
                    try
                    {
                        promise6 = Soon(50);
                    }
                    catch
                    {
                        goto CATCH6;
                    }
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise6);
                    try
                    {
                        got = promise6.Result;
                        sum = sum + got;
                    }
                    catch
                    {
                        goto CATCH6;
                    }
                }
                goto END1;
                ELSE1: ;
                {
                }
                END1: ;
                goto OK6;
                CATCH6: ;
                {
                    sum = -sum;
                }
                OK6: ;
            }
            console.Log(string.Create(CultureInfo.InvariantCulture, $"summing to {last}: {sum}"));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps6);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }

    internal static Task<int> Pause()
    {
        return Soon(1);
    }

    static AsyncJumpsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AsyncJumps");
        IEnumerable<Tuple<object?>> fnSteps9()
        {
            IReadOnlyList<Step> steps = Listed.CreateReadOnlyList<Step>(() => Returning(1), () => Returning(-1), () => Branching(1), () => Branching(3), () => Bubbling(1), () => Bubbling(-1), () => Panicking(1), () => Summing(1), () => Summing(-1), () => new Meter("meter").Add(4), () => new Gauge(0).Fill(6));
            int turns = 0;
            int i = 0;
            while (i < steps.Count)
            {
                Listed.Get(steps, i)();
                int j = 0;
                while (j < 12)
                {
                    int more;
                    {
                        Task<int> promise9;
                        try
                        {
                            promise9 = Pause();
                        }
                        catch
                        {
                            goto CATCH9;
                        }
                        yield return global::TemperLang.Core.Async.AwakeUpon(promise9);
                        try
                        {
                            more = promise9.Result;
                        }
                        catch
                        {
                            goto CATCH9;
                        }
                        goto OK9;
                        CATCH9: ;
                        {
                            more = 0;
                        }
                        OK9: ;
                    }
                    turns = turns + more;
                    j = j + 1;
                }
                i = i + 1;
            }
            console.Log("after " + turns.ToString(CultureInfo.InvariantCulture) + " turns");
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps9);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
