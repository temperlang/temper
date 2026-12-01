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
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            int i = 0;
            string s = "";
            int j = 0;
            string s2 = "";
            string t = "";
            Task<string>? awaited = null;
            Task<string>? awaited2 = null;
            Task<string>? awaited3 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 0;
                            caseIndex = 1;
                            break;
                        case 1:
                            if (i < 2)
                            {
                                caseIndex = 2;
                            }
                            else
                            {
                                caseIndex = 3;
                            }
                            break;
                        case 2:
                            awaited = once.Task;
                            caseIndex = 6;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 3:
                            j = 0;
                            caseIndex = 7;
                            break;
                        case 4:
                            s = "?";
                            caseIndex = 5;
                            break;
                        case 5:
                            console.Log(s + " " + i.ToString(CultureInfo.InvariantCulture));
                            i = i + 1;
                            caseIndex = 1;
                            break;
                        case 6:
                            try
                            {
                                s = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 4;
                                continue;
                            }
                            caseIndex = 5;
                            break;
                        case 7:
                            if (j < 2)
                            {
                                caseIndex = 8;
                            }
                            else
                            {
                                caseIndex = 9;
                            }
                            break;
                        case 8:
                            awaited2 = later.Task;
                            caseIndex = 12;
                            global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 9:
                            awaited3 = once.Task;
                            caseIndex = 15;
                            global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 10:
                            s2 = "?";
                            caseIndex = 11;
                            break;
                        case 11:
                            console.Log(s2 + " " + j.ToString(CultureInfo.InvariantCulture));
                            j = j + 1;
                            caseIndex = 7;
                            break;
                        case 12:
                            try
                            {
                                s2 = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 10;
                                continue;
                            }
                            caseIndex = 11;
                            break;
                        case 13:
                            t = "?";
                            caseIndex = 14;
                            break;
                        case 14:
                            console.Log(t + " after the loops");
                            return Core.Done<Tuple<object?>>();
                        case 15:
                            try
                            {
                                t = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 13;
                                continue;
                            }
                            caseIndex = 14;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
        global::TemperLang.Core.Async.CompletePromise(later, "later");
    }
}
