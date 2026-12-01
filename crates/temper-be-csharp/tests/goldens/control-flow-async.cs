using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using TemperLang.Core;

namespace Async;

public static class AsyncGlobal
{
    internal static readonly ILoggingConsole console;

    static AsyncGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Async");
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            {
                TaskCompletionSource<string> b = new TaskCompletionSource<string>();
                global::TemperLang.Core.Async.CompletePromise(b, "Completed synchronously");
                Task<string> promise1 = b.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                console.Log(global::TemperLang.Core.Async.GetPromiseResult(promise1));
            }
            {
                TaskCompletionSource<string> b = new TaskCompletionSource<string>();
                IEnumerable<Tuple<object?>> fn2Steps1()
                {
                    global::TemperLang.Core.Async.CompletePromise(b, "Completed asynchronously");
                    yield break;
                }
                IGenerator<Tuple<object?>> fn2()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn2Steps1);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                Task<string> promise2 = b.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                console.Log(global::TemperLang.Core.Async.GetPromiseResult(promise2));
            }
            {
                TaskCompletionSource<string> b = new TaskCompletionSource<string>();
                global::TemperLang.Core.Async.CompletePromise(b, "Worth doing twice");
                Task<string> promise3 = b.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
                console.Log(global::TemperLang.Core.Async.GetPromiseResult(promise3));
                Task<string> promise4 = b.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise4);
                console.Log(global::TemperLang.Core.Async.GetPromiseResult(promise4));
            }
            {
                TaskCompletionSource<Tuple<object?>> a = new TaskCompletionSource<Tuple<object?>>();
                TaskCompletionSource<Tuple<object?>> b = new TaskCompletionSource<Tuple<object?>>();
                IEnumerable<Tuple<object?>> fn2Steps2()
                {
                    Task<Tuple<object?>> promise5 = b.Task;
                    yield return global::TemperLang.Core.Async.AwakeUpon(promise5);
                    _ = global::TemperLang.Core.Async.GetPromiseResult(promise5);
                    console.Log("After");
                    global::TemperLang.Core.Async.CompletePromise(a, Core.Empty());
                }
                IGenerator<Tuple<object?>> fn2()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn2Steps2);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                IEnumerable<Tuple<object?>> fn3Steps1()
                {
                    console.Log("Before");
                    global::TemperLang.Core.Async.CompletePromise(b, Core.Empty());
                    yield break;
                }
                IGenerator<Tuple<object?>> fn3()
                {
                    return Core.AdaptGenerator<Tuple<object?>>(fn3Steps1);
                }
                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn3);
                Task<Tuple<object?>> promise6 = a.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise6);
                _ = global::TemperLang.Core.Async.GetPromiseResult(promise6);
            }
            {
                console.Log("What is your favourite colour?");
                TaskCompletionSource<string> b = new TaskCompletionSource<string>();
                global::TemperLang.Core.Async.CompletePromise(b, "Blue");
                global::TemperLang.Core.Async.CompletePromise(b, "No, yell...");
                Task<string> promise7 = b.Task;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise7);
                console.Log(global::TemperLang.Core.Async.GetPromiseResult(promise7));
            }
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
