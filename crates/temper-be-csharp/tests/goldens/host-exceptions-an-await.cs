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
            Exception? subject2 = e.InnerException;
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
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            Task<int>? p = null;
            int first = 0;
            int again = 0;
            TaskCompletionSource<int>? ours = null;
            int o = 0;
            int m = 0;
            BrokenPromise? e = null;
            Task<int>? awaited = null;
            BrokenPromise? e2 = null;
            Task<int>? awaited2 = null;
            BrokenPromise? e3 = null;
            Task<int>? awaited3 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            p = HostBroken();
                            caseIndex = 3;
                            break;
                        case 1:
                            console.Log("first caused by " + Caused(e!));
                            first = -1;
                            caseIndex = 2;
                            break;
                        case 2:
                            awaited2 = p!;
                            caseIndex = 7;
                            global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 3:
                            awaited = p!;
                            caseIndex = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            try
                            {
                                first = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise failure)
                            {
                                e = failure;
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                            break;
                        case 5:
                            console.Log("again caused by " + Caused(e2!));
                            again = -2;
                            caseIndex = 6;
                            break;
                        case 6:
                            console.Log(string.Create(CultureInfo.InvariantCulture, $"after {first} {again}"));
                            ours = new TaskCompletionSource<int>();
                            global::TemperLang.Core.Async.BreakPromise(ours!);
                            caseIndex = 10;
                            break;
                        case 7:
                            try
                            {
                                again = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                            }
                            catch (BrokenPromise failure)
                            {
                                e2 = failure;
                                caseIndex = 5;
                                continue;
                            }
                            caseIndex = 6;
                            break;
                        case 8:
                            console.Log("ours caused by " + Caused(e3!));
                            o = -3;
                            caseIndex = 9;
                            break;
                        case 9:
                            console.Log("after " + o.ToString(CultureInfo.InvariantCulture));
                            try
                            {
                                m = HostFails(1);
                            }
                            catch (Oops)
                            {
                                m = -4;
                            }
                            console.Log("after " + m.ToString(CultureInfo.InvariantCulture));
                            return Core.Done<Tuple<object?>>();
                        case 10:
                            awaited3 = ours!.Task;
                            caseIndex = 11;
                            global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 11:
                            try
                            {
                                o = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                            }
                            catch (BrokenPromise failure)
                            {
                                e3 = failure;
                                caseIndex = 8;
                                continue;
                            }
                            caseIndex = 9;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
