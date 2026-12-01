using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncWaiters;

public static class AsyncWaitersGlobal
{
    internal static readonly ILoggingConsole console;

    static AsyncWaitersGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("AsyncWaiters");
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            {
                TaskCompletionSource<int> b = new TaskCompletionSource<int>();
                TaskCompletionSource<int> firstDone = new TaskCompletionSource<int>();
                TaskCompletionSource<int> secondDone = new TaskCompletionSource<int>();
                IEnumerable<Tuple<object?>> fn2Steps1()
                {
                    Task<int> promise1 = b.Task;
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                    int v = global::TemperLang.Core.Async.GetPromiseResult(promise1);
                    global::TemperLang.Core.Async.CompletePromise(firstDone, v);
                }
                IGenerator<Tuple<object?>> fn2()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn2Steps1);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                IEnumerable<Tuple<object?>> fn3Steps1()
                {
                    Task<int> promise2 = b.Task;
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                    int v = global::TemperLang.Core.Async.GetPromiseResult(promise2);
                    global::TemperLang.Core.Async.CompletePromise(secondDone, v);
                }
                IGenerator<Tuple<object?>> fn3()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn3Steps1);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn3);
                IEnumerable<Tuple<object?>> fn4Steps1()
                {
                    global::TemperLang.Core.Async.CompletePromise(b, 7);
                    yield break;
                }
                IGenerator<Tuple<object?>> fn4()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn4Steps1);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn4);
                Task<int> promise3 = firstDone.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
                int first = global::TemperLang.Core.Async.GetPromiseResult(promise3);
                Task<int> promise4 = secondDone.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise4);
                int second = global::TemperLang.Core.Async.GetPromiseResult(promise4);
                console.Log(string.Create(CultureInfo.InvariantCulture, $"after complete: first got {first}, second got {second}"));
            }
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
