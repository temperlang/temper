using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAnAwait;

public static class HostExceptionsAnAwaitGlobal
{
    internal static readonly ILoggingConsole console;

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAnAwaitConnected.HostFails(n);
    }

    public static int Specific(Func<int> f)
    {
        try
        {
            return f();
        }
        catch (Oops)
        {
            return -1;
        }
    }

    public static Task<int> HostBroken()
    {
        return HostExceptionsAnAwaitConnected.HostBroken();
    }

    internal static string Caused(Exception e)
    {
        {
            string? subject;
            Exception? subject2 = Core.Cause(e);
            subject = subject2 == null ? null : subject2.Message;
            if (subject == null)
            {
                return "nothing";
            }
            else
            {
                return subject;
            }
        }
    }

    static HostExceptionsAnAwaitGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAnAwait");
        console.Log("before");
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            Task<int> p = HostBroken();
            int first;
            {
                BrokenPromise e;
                Task<int> promise1;
                try
                {
                    promise1 = p;
                }
                catch (BrokenPromise failure1)
                {
                    e = failure1;
                    goto CATCH1;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                try
                {
                    first = global::TemperLang.Core.Async.GetPromiseResult(promise1);
                }
                catch (BrokenPromise failure1)
                {
                    e = failure1;
                    goto CATCH1;
                }
                goto OK1;
                CATCH1: ;
                {
                    console.Log("first caused by " + Caused(e));
                    first = -1;
                }
                OK1: ;
            }
            int again;
            {
                BrokenPromise e2;
                Task<int> promise2;
                try
                {
                    promise2 = p;
                }
                catch (BrokenPromise failure2)
                {
                    e2 = failure2;
                    goto CATCH2;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                try
                {
                    again = global::TemperLang.Core.Async.GetPromiseResult(promise2);
                }
                catch (BrokenPromise failure2)
                {
                    e2 = failure2;
                    goto CATCH2;
                }
                goto OK2;
                CATCH2: ;
                {
                    console.Log("again caused by " + Caused(e2));
                    again = -2;
                }
                OK2: ;
            }
            console.Log(string.Create(CultureInfo.InvariantCulture, $"after {first} {again}"));
            TaskCompletionSource<int> ours = new TaskCompletionSource<int>();
            global::TemperLang.Core.Async.BreakPromise(ours);
            int o;
            {
                BrokenPromise e3;
                Task<int> promise3;
                try
                {
                    promise3 = ours.Task;
                }
                catch (BrokenPromise failure3)
                {
                    e3 = failure3;
                    goto CATCH3;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
                try
                {
                    o = global::TemperLang.Core.Async.GetPromiseResult(promise3);
                }
                catch (BrokenPromise failure3)
                {
                    e3 = failure3;
                    goto CATCH3;
                }
                goto OK3;
                CATCH3: ;
                {
                    console.Log("ours caused by " + Caused(e3));
                    o = -3;
                }
                OK3: ;
            }
            console.Log("after " + o.ToString(CultureInfo.InvariantCulture));
            int m;
            try
            {
                m = HostFails(1);
            }
            catch (Oops)
            {
                m = -4;
            }
            console.Log("after " + m.ToString(CultureInfo.InvariantCulture));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
