using System;
using System.Collections.Generic;
using TemperLang.Core;

namespace PanicCausesPanicInAnAsyncBlock;

public static class PanicCausesPanicInAnAsyncBlockGlobal
{
    internal static readonly ILoggingConsole console;

    internal static int Third(IReadOnlyList<int> ls)
    {
        return Listed.Get(ls, 2);
    }

    static PanicCausesPanicInAnAsyncBlockGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("PanicCausesPanicInAnAsyncBlock");
        console.Log("before");
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                int caseIndexLocal = caseIndex;
                caseIndex = -1;
                switch (caseIndexLocal)
                {
                    case 0:
                        console.Log("in async");
                        Third(Listed.CreateReadOnlyList<int>(1, 2));
                        return Core.Done<Tuple<object?>>();
                    default:
                        return Core.Done<Tuple<object?>>();
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
