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
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex2 = 0;
            TaskCompletionSource<int>? b = null;
            TaskCompletionSource<int>? firstDone = null;
            TaskCompletionSource<int>? secondDone = null;
            int first = 0;
            int second = 0;
            TaskCompletionSource<int>? b2 = null;
            TaskCompletionSource<int>? firstDone2 = null;
            TaskCompletionSource<int>? secondDone2 = null;
            int first2 = 0;
            int second2 = 0;
            Task<int>? awaited2 = null;
            Task<int>? awaited3 = null;
            Task<int>? awaited4 = null;
            Task<int>? awaited5 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine2(IEnumerable<Tuple<object?>> generator2)
            {
                while (true)
                {
                    int caseIndexLocal2 = caseIndex2;
                    caseIndex2 = -1;
                    switch (caseIndexLocal2)
                    {
                        case 0:
                            {
                                b = new TaskCompletionSource<int>();
                                firstDone = new TaskCompletionSource<int>();
                                secondDone = new TaskCompletionSource<int>();
                                IEnumerable<Tuple<object?>> fn2()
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
                                            switch (caseIndexLocal)
                                            {
                                                case 0:
                                                    awaited = b!.Task;
                                                    caseIndex = 3;
                                                    global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                                                    return new ValueResult<Tuple<object?>>(Core.Empty());
                                                case 1:
                                                    v = -1;
                                                    caseIndex = 2;
                                                    break;
                                                case 2:
                                                    global::TemperLang.Core.Async.CompletePromise(firstDone!, v);
                                                    return Core.Done<Tuple<object?>>();
                                                case 3:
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
                                    int v = 0;
                                    Task<int>? awaited = null;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        while (true)
                                        {
                                            int caseIndexLocal = caseIndex;
                                            caseIndex = -1;
                                            switch (caseIndexLocal)
                                            {
                                                case 0:
                                                    awaited = b!.Task;
                                                    caseIndex = 3;
                                                    global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                                                    return new ValueResult<Tuple<object?>>(Core.Empty());
                                                case 1:
                                                    v = -1;
                                                    caseIndex = 2;
                                                    break;
                                                case 2:
                                                    global::TemperLang.Core.Async.CompletePromise(secondDone!, v);
                                                    return Core.Done<Tuple<object?>>();
                                                case 3:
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
                                                    break;
                                                default:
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
                                        switch (caseIndexLocal)
                                        {
                                            case 0:
                                                global::TemperLang.Core.Async.CompletePromise(b!, 7);
                                                return Core.Done<Tuple<object?>>();
                                            default:
                                                return Core.Done<Tuple<object?>>();
                                        }
                                    }
                                    return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
                                }
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn4);
                                awaited2 = firstDone!.Task;
                                caseIndex2 = 3;
                                global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator2);
                                return new ValueResult<Tuple<object?>>(Core.Empty());
                            }
                        case 1:
                            throw Core.Panic("panic");
                        case 2:
                            {
                                b2 = new TaskCompletionSource<int>();
                                firstDone2 = new TaskCompletionSource<int>();
                                secondDone2 = new TaskCompletionSource<int>();
                                IEnumerable<Tuple<object?>> fn2()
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
                                            switch (caseIndexLocal)
                                            {
                                                case 0:
                                                    awaited = b2!.Task;
                                                    caseIndex = 3;
                                                    global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                                                    return new ValueResult<Tuple<object?>>(Core.Empty());
                                                case 1:
                                                    v = -1;
                                                    caseIndex = 2;
                                                    break;
                                                case 2:
                                                    global::TemperLang.Core.Async.CompletePromise(firstDone2!, v);
                                                    return Core.Done<Tuple<object?>>();
                                                case 3:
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
                                    int v = 0;
                                    Task<int>? awaited = null;
                                    IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                                    {
                                        while (true)
                                        {
                                            int caseIndexLocal = caseIndex;
                                            caseIndex = -1;
                                            switch (caseIndexLocal)
                                            {
                                                case 0:
                                                    awaited = b2!.Task;
                                                    caseIndex = 3;
                                                    global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                                                    return new ValueResult<Tuple<object?>>(Core.Empty());
                                                case 1:
                                                    v = -1;
                                                    caseIndex = 2;
                                                    break;
                                                case 2:
                                                    global::TemperLang.Core.Async.CompletePromise(secondDone2!, v);
                                                    return Core.Done<Tuple<object?>>();
                                                case 3:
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
                                                    break;
                                                default:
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
                                        switch (caseIndexLocal)
                                        {
                                            case 0:
                                                global::TemperLang.Core.Async.BreakPromise(b2!);
                                                return Core.Done<Tuple<object?>>();
                                            default:
                                                return Core.Done<Tuple<object?>>();
                                        }
                                    }
                                    return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
                                }
                                global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn4);
                                awaited4 = firstDone2!.Task;
                                caseIndex2 = 6;
                                global::TemperLang.Core.Async.AwakeUpon(awaited4!, generator2);
                                return new ValueResult<Tuple<object?>>(Core.Empty());
                            }
                        case 3:
                            try
                            {
                                first = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                                awaited3 = secondDone!.Task;
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 1;
                                continue;
                            }
                            caseIndex2 = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            try
                            {
                                second = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                                console.Log(string.Create(CultureInfo.InvariantCulture, $"after complete: first got {first}, second got {second}"));
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 1;
                                continue;
                            }
                            caseIndex2 = 2;
                            break;
                        case 5:
                            throw Core.Panic("panic");
                        case 6:
                            try
                            {
                                first2 = global::TemperLang.Core.Async.GetPromiseResult(awaited4!);
                                awaited5 = secondDone2!.Task;
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 5;
                                continue;
                            }
                            caseIndex2 = 7;
                            global::TemperLang.Core.Async.AwakeUpon(awaited5!, generator2);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 7:
                            try
                            {
                                second2 = global::TemperLang.Core.Async.GetPromiseResult(awaited5!);
                                console.Log(string.Create(CultureInfo.InvariantCulture, $"after breakPromise: first got {first2}, second got {second2}"));
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex2 = 5;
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
