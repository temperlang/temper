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
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex2 = 0;
            TaskCompletionSource<string>? b = null;
            TaskCompletionSource<string>? b2 = null;
            TaskCompletionSource<string>? b3 = null;
            TaskCompletionSource<string>? b4 = null;
            TaskCompletionSource<string>? b5 = null;
            TaskCompletionSource<string>? b6 = null;
            TaskCompletionSource<Tuple<object?>>? a = null;
            TaskCompletionSource<Tuple<object?>>? b7 = null;
            TaskCompletionSource<string>? b8 = null;
            string t = "";
            Task<string>? awaited2 = null;
            string t2 = "";
            Task<string>? awaited3 = null;
            string t3 = "";
            BrokenPromise? e = null;
            Task<string>? awaited4 = null;
            string t4 = "";
            BrokenPromise? e2 = null;
            Task<string>? awaited5 = null;
            string t5 = "";
            Task<string>? awaited6 = null;
            string t6 = "";
            Task<string>? awaited7 = null;
            string t7 = "";
            Task<string>? awaited8 = null;
            Task<Tuple<object?>>? awaited9 = null;
            string t8 = "";
            Task<string>? awaited10 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine2(IEnumerable<Tuple<object?>> generator2)
            {
                while (true)
                {
                    int caseIndexLocal2 = caseIndex2;
                    caseIndex2 = -1;
                    switch (caseIndexLocal2)
                    {
                        case 0:
                            b = new TaskCompletionSource<string>();
                            global::TemperLang.Core.Async.CompletePromise(b!, "Completed synchronously");
                            awaited2 = b!.Task;
                            caseIndex2 = 3;
                            global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 1:
                            throw Core.Panic("panic");
                        case 2:
                            b2 = new TaskCompletionSource<string>();
                            global::TemperLang.Core.Async.BreakPromise(b2!);
                            caseIndex2 = 6;
                            break;
                        case 3:
                            try
                            {
                                t = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                                console.Log(t);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 1;
                                continue;
                            }
                            caseIndex2 = 2;
                            break;
                        case 4:
                            t2 = "Broken synchronously";
                            caseIndex2 = 5;
                            break;
                        case 5:
                            console.Log(t2);
                            b3 = new TaskCompletionSource<string>();
                            global::TemperLang.Core.Async.BreakPromise(b3!);
                            caseIndex2 = 10;
                            break;
                        case 6:
                            awaited3 = b2!.Task;
                            caseIndex2 = 7;
                            global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 7:
                            try
                            {
                                t2 = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 4;
                                continue;
                            }
                            caseIndex2 = 5;
                            break;
                        case 8:
                            t3 = "Caught " + e!.Message;
                            caseIndex2 = 9;
                            break;
                        case 9:
                            {
                                console.Log(t3);
                                b4 = new TaskCompletionSource<string>();
                                IEnumerable<Tuple<object?>> fn2()
                                {
                                    int caseIndex = 0;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        int caseIndexLocal = caseIndex;
                                        caseIndex = -1;
                                        switch (caseIndexLocal)
                                        {
                                            case 0:
                                                global::TemperLang.Core.Async.BreakPromise(b4!);
                                                return Core.Done<Tuple<object?>>();
                                            default:
                                                return Core.Done<Tuple<object?>>();
                                        }
                                    }
                                    return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
                                }
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                                caseIndex2 = 14;
                                break;
                            }
                        case 10:
                            awaited4 = b3!.Task;
                            caseIndex2 = 11;
                            global::TemperLang.Core.Async.AwakeUpon(awaited4!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 11:
                            try
                            {
                                t3 = global::TemperLang.Core.Async.GetPromiseResult(awaited4!);
                            }
                            catch (BrokenPromise failure)
                            {
                                e = failure;
                                caseIndex2 = 8;
                                continue;
                            }
                            caseIndex2 = 9;
                            break;
                        case 12:
                            t4 = "Caught " + e2!.Message + " later";
                            caseIndex2 = 13;
                            break;
                        case 13:
                            console.Log(t4);
                            caseIndex2 = 18;
                            break;
                        case 14:
                            awaited5 = b4!.Task;
                            caseIndex2 = 15;
                            global::TemperLang.Core.Async.AwakeUpon(awaited5!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 15:
                            try
                            {
                                t4 = global::TemperLang.Core.Async.GetPromiseResult(awaited5!);
                            }
                            catch (BrokenPromise failure)
                            {
                                e2 = failure;
                                caseIndex2 = 12;
                                continue;
                            }
                            caseIndex2 = 13;
                            break;
                        case 16:
                            throw Core.Panic("panic");
                        case 17:
                            b6 = new TaskCompletionSource<string>();
                            global::TemperLang.Core.Async.CompletePromise(b6!, "Worth doing twice");
                            awaited7 = b6!.Task;
                            caseIndex2 = 22;
                            global::TemperLang.Core.Async.AwakeUpon(awaited7!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 18:
                            {
                                b5 = new TaskCompletionSource<string>();
                                IEnumerable<Tuple<object?>> fn2()
                                {
                                    int caseIndex = 0;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        int caseIndexLocal = caseIndex;
                                        caseIndex = -1;
                                        switch (caseIndexLocal)
                                        {
                                            case 0:
                                                global::TemperLang.Core.Async.CompletePromise(b5!, "Completed asynchronously");
                                                return Core.Done<Tuple<object?>>();
                                            default:
                                                return Core.Done<Tuple<object?>>();
                                        }
                                    }
                                    return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
                                }
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                                awaited6 = b5!.Task;
                                caseIndex2 = 19;
                                global::TemperLang.Core.Async.AwakeUpon(awaited6!, generator2);
                                return new ValueResult<Tuple<object?>>(Core.Empty());
                            }
                        case 19:
                            try
                            {
                                t5 = global::TemperLang.Core.Async.GetPromiseResult(awaited6!);
                                console.Log(t5);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 16;
                                continue;
                            }
                            caseIndex2 = 17;
                            break;
                        case 20:
                            throw Core.Panic("panic");
                        case 21:
                            {
                                a = new TaskCompletionSource<Tuple<object?>>();
                                b7 = new TaskCompletionSource<Tuple<object?>>();
                                IEnumerable<Tuple<object?>> fn2()
                                {
                                    int caseIndex = 0;
                                    Task<Tuple<object?>>? awaited = null;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        while (true)
                                        {
                                            int caseIndexLocal = caseIndex;
                                            caseIndex = -1;
                                            switch (caseIndexLocal)
                                            {
                                                case 0:
                                                    awaited = b7!.Task;
                                                    caseIndex = 3;
                                                    global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                                                    return new ValueResult<Tuple<object?>>(Core.Empty());
                                                case 1:
                                                    throw Core.Panic("panic");
                                                case 2:
                                                    console.Log("After");
                                                    global::TemperLang.Core.Async.CompletePromise(a!, Core.Empty());
                                                    return Core.Done<Tuple<object?>>();
                                                case 3:
                                                    try
                                                    {
                                                        global::TemperLang.Core.Async.GetPromiseResult(awaited!);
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
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
                                IEnumerable<Tuple<object?>> fn3()
                                {
                                    int caseIndex = 0;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        int caseIndexLocal = caseIndex;
                                        caseIndex = -1;
                                        switch (caseIndexLocal)
                                        {
                                            case 0:
                                                console.Log("Before");
                                                global::TemperLang.Core.Async.CompletePromise(b7!, Core.Empty());
                                                return Core.Done<Tuple<object?>>();
                                            default:
                                                return Core.Done<Tuple<object?>>();
                                        }
                                    }
                                    return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
                                }
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn3);
                                awaited9 = a!.Task;
                                caseIndex2 = 26;
                                global::TemperLang.Core.Async.AwakeUpon(awaited9!, generator2);
                                return new ValueResult<Tuple<object?>>(Core.Empty());
                            }
                        case 22:
                            try
                            {
                                t6 = global::TemperLang.Core.Async.GetPromiseResult(awaited7!);
                                console.Log(t6);
                                awaited8 = b6!.Task;
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 20;
                                continue;
                            }
                            caseIndex2 = 23;
                            global::TemperLang.Core.Async.AwakeUpon(awaited8!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 23:
                            try
                            {
                                t7 = global::TemperLang.Core.Async.GetPromiseResult(awaited8!);
                                console.Log(t7);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 20;
                                continue;
                            }
                            caseIndex2 = 21;
                            break;
                        case 24:
                            throw Core.Panic("panic");
                        case 25:
                            console.Log("What is your favourite colour?");
                            b8 = new TaskCompletionSource<string>();
                            global::TemperLang.Core.Async.CompletePromise(b8!, "Blue");
                            global::TemperLang.Core.Async.CompletePromise(b8!, "No, yell...");
                            awaited10 = b8!.Task;
                            caseIndex2 = 27;
                            global::TemperLang.Core.Async.AwakeUpon(awaited10!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 26:
                            try
                            {
                                global::TemperLang.Core.Async.GetPromiseResult(awaited9!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 24;
                                continue;
                            }
                            caseIndex2 = 25;
                            break;
                        case 27:
                            try
                            {
                                t8 = global::TemperLang.Core.Async.GetPromiseResult(awaited10!);
                                console.Log(t8);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = -1;
                                continue;
                            }
                            caseIndex2 = -1;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine2);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
