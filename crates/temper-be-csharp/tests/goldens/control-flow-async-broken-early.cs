using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncBrokenEarly;

public static class AsyncBrokenEarlyGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly TaskCompletionSource<int> b;

    static AsyncBrokenEarlyGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AsyncBrokenEarly");
        b = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            int v = 0;
            Task<int>? awaited = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        awaited = b.Task;
                        caseIndex = 3;
                        global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 1)
                    {
                        v = -1;
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 2)
                    {
                        console.Log("got " + v.ToString(CultureInfo.InvariantCulture));
                        return Core.Done<Tuple<object?>>();
                    }
                    else if (caseIndexLocal == 3)
                    {
                        try
                        {
                            v = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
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
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        global::TemperLang.Core.Async.BreakPromise(b);
    }
}
