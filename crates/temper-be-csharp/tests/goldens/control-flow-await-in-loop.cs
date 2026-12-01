using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AwaitInLoop;

public static class AwaitInLoopGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly TaskCompletionSource<string> once;
    internal static readonly TaskCompletionSource<string> later;

    static AwaitInLoopGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AwaitInLoop");
        once = new TaskCompletionSource<string>();
        global::TemperLang.Core.Async.CompletePromise(once, "same");
        later = new TaskCompletionSource<string>();
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            {
                int i = 0;
                while (i < 2)
                {
                    Task<string> promise1 = once.Task;
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                    string s = global::TemperLang.Core.Async.GetPromiseResult(promise1);
                    console.Log(s + " " + i.ToString(CultureInfo.InvariantCulture));
                    i = i + 1;
                }
            }
            int j = 0;
            while (j < 2)
            {
                Task<string> promise2 = later.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                string s = global::TemperLang.Core.Async.GetPromiseResult(promise2);
                console.Log(s + " " + j.ToString(CultureInfo.InvariantCulture));
                j = j + 1;
            }
            Task<string> promise3 = once.Task;
            yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
            string t = global::TemperLang.Core.Async.GetPromiseResult(promise3);
            console.Log(t + " after the loops");
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        global::TemperLang.Core.Async.CompletePromise(later, "later");
    }
}
